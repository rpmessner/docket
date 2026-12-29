//! Native Mermaid layout and rasterization. Never pass authored URLs to a resolver.
use std::{
    sync::{Arc, LazyLock},
    time::Duration,
};

use gpui::RenderImage;
use merman::{
    DiagramFamilyId, MermaidEngine, OperationControl, PrepareSourceRequest, RenderError,
    RenderOutput, RenderTarget, Renderer, SourcePresentationConfig, SvgOutput,
    TerminalDiagnosticClass,
    model::resources::{InputResourceLimitId, InputResourcePolicy},
    render::SvgOutputProfile,
    svg::{LineTextMeasurer, LineTextMetrics, TextStyle},
    theme::{Appearance, BuiltinPreset, Color, ThemeSelection},
};
use resvg::{tiny_skia, usvg};

use super::{Drawing, SOURCE_BYTES};

const MAX_SVG_BYTES: usize = 1024 * 1024;
const MAX_DIMENSION: u32 = 2048;
const MAX_PIXELS: u32 = 1_500_000;
// The product stops a slow drawing after 2 s. A test build on a loaded machine
// can pass that without anything being wrong, so tests wait far longer.
const DEADLINE: Duration = Duration::from_secs(if cfg!(test) { 60 } else { 2 });

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Palette {
    pub dark: bool,
    pub well: u32,
}

pub(super) fn draw(source: &str, palette: Palette, control: OperationControl) -> Drawing {
    let control = control.with_deadline(DEADLINE);
    match svg(source, palette, &control).and_then(|svg| rasterize(svg.svg(), &control)) {
        Ok(image) => Drawing::Ready(image),
        Err(fallback) => fallback,
    }
}

fn svg(source: &str, palette: Palette, control: &OperationControl) -> Result<SvgOutput, Drawing> {
    let policy = InputResourcePolicy::default()
        .with_limit(InputResourceLimitId::MaxSourceBytes, SOURCE_BYTES)
        .and_then(|p| p.with_limit(InputResourceLimitId::MaxModelItems, 800))
        .and_then(|p| p.with_limit(InputResourceLimitId::MaxModelTextBytes, SOURCE_BYTES))
        .and_then(|p| p.with_limit(InputResourceLimitId::MaxModelNestingDepth, 32))
        .map_err(|_limit| Drawing::Stopped)?;
    let [_, r, g, b] = palette.well.to_be_bytes();
    let theme = ThemeSelection::preset(
        BuiltinPreset::Prism,
        Some(if palette.dark {
            Appearance::Dark
        } else {
            Appearance::Light
        }),
    )
    .with_background(Color::rgb(r, g, b));
    let config = serde_json::from_str(
        r#"{
        "look": "classic", "htmlLabels": false,
        "flowchart": {"htmlLabels": false, "curve": "linear"}
    }"#,
    )
    .map(SourcePresentationConfig::from_value)
    .map_err(|_config| Drawing::Stopped)?;
    let renderer = Renderer::new()
        .with_presentation_engine(MermaidEngine::new().with_site_config(config))
        .with_resource_policy(policy);
    let prepared = renderer
        .prepare_source(PrepareSourceRequest::new(source, control.clone()))
        .map_err(|error| classify(error, source))?
        .ok_or_else(|| Drawing::ParseError("No Mermaid diagram found.".into()))?;
    let request = renderer
        .default_svg_request()
        .with_prefer_shoal_layout(true)
        .with_native_theme(theme);
    let render =
        |request| renderer.render_prepared(&prepared, RenderTarget::Svg(request), control.clone());
    let compact = request
        .clone()
        .with_output_profile(SvgOutputProfile::NativeCompact);
    let output = match render(compact) {
        Err(RenderError::Svg(merman::svg::RenderError::UnsupportedSvgOutputProfile { .. }))
            if prepared.family_id() == Some(DiagramFamilyId::SEQUENCE) =>
        {
            let environment = request
                .environment
                .clone()
                .with_line_text_measurer(ResvgText);
            render(
                request
                    .with_environment(environment)
                    .with_output_profile(SvgOutputProfile::MermaidV12Parity),
            )
        }
        result => result,
    }
    .map_err(|error| classify(error, source))?;
    let RenderOutput::Svg(svg) = output else {
        return Err(Drawing::Stopped);
    };
    let svg = svg.ok_or_else(|| Drawing::ParseError("No Mermaid diagram found.".into()))?;
    if svg.svg().len() > MAX_SVG_BYTES {
        return Err(Drawing::TooLarge);
    }
    Ok(svg)
}

fn classify(error: RenderError, source: &str) -> Drawing {
    if matches!(error, RenderError::ResourceLimitExceeded(_)) {
        return Drawing::TooLarge;
    }
    if matches!(error, RenderError::NoDiagram) {
        return Drawing::ParseError("No Mermaid diagram found.".into());
    }
    let RenderError::Parse(diagnostic) = error else {
        return Drawing::Stopped;
    };
    if diagnostic.is_resource_limit() {
        return Drawing::TooLarge;
    }
    if diagnostic.class() != TerminalDiagnosticClass::Parse {
        return Drawing::Stopped;
    }
    let detail = diagnostic.terminal_diagnostic_details();
    let text = diagnostic.terminal_safe_message();
    let Some(prefix) = detail.span.and_then(|span| source.get(..span.start)) else {
        return Drawing::ParseError(text);
    };
    let line = prefix.split('\n').count();
    Drawing::ParseError(format!("Line {line}: {text}"))
}

fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

struct ResvgText;

impl LineTextMeasurer for ResvgText {
    fn measure_line(&self, text: &str, style: &TextStyle) -> Option<LineTextMetrics> {
        let size = style.font_size;
        if text.len() > 4096 || !size.is_finite() || size <= 0. {
            return None;
        }
        let family = escape_xml(style.font_family.as_deref().unwrap_or("sans-serif"));
        let weight = escape_xml(style.font_weight.as_deref().unwrap_or("normal"));
        let style = escape_xml(style.font_style.as_deref().unwrap_or("normal"));
        let text = escape_xml(text);
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="10000" height="1000"><text xml:space="preserve" font-family="{family}" font-size="{size}" font-weight="{weight}" font-style="{style}">{text}</text></svg>"#
        );
        let Ok(tree) = usvg::Tree::from_str(&svg, &svg_options()) else {
            return None;
        };
        let bounds = tree.root().bounding_box();
        (bounds.width() > 0.).then_some(LineTextMetrics::new(
            f64::from(bounds.width()),
            f64::from(bounds.top().min(0.).abs()),
            f64::from(bounds.bottom().max(0.)),
        ))
    }
}

fn svg_options() -> usvg::Options<'static> {
    static FONTS: LazyLock<Arc<usvg::fontdb::Database>> = LazyLock::new(|| {
        let mut fonts = usvg::fontdb::Database::new();
        fonts.load_system_fonts();
        // The reader's bundled font makes the generic SVG fallback available on every host.
        fonts.load_font_data(include_bytes!("../assets/Geist.ttf").to_vec());
        fonts.set_serif_family("Geist");
        fonts.set_sans_serif_family("Geist");
        Arc::new(fonts)
    });
    usvg::Options {
        fontdb: Arc::clone(&FONTS),
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _| None),
            resolve_string: Box::new(|_, _| None),
        },
        ..usvg::Options::default()
    }
}

fn rasterize(svg: &str, control: &OperationControl) -> Result<Arc<RenderImage>, Drawing> {
    control
        .checkpoint()
        .map_err(|_cancelled| Drawing::Stopped)?;
    let tree = usvg::Tree::from_str(svg, &svg_options()).map_err(|_svg| Drawing::Stopped)?;
    let dimensions = tree.size().to_int_size();
    let (width, height) = (dimensions.width(), dimensions.height());
    if width > MAX_DIMENSION || height > MAX_DIMENSION || width.saturating_mul(height) > MAX_PIXELS
    {
        return Err(Drawing::TooLarge);
    }
    control
        .checkpoint()
        .map_err(|_cancelled| Drawing::Stopped)?;
    let mut surface = tiny_skia::Pixmap::new(width, height).ok_or(Drawing::Stopped)?;
    resvg::render(
        &tree,
        tiny_skia::Transform::identity(),
        &mut surface.as_mut(),
    );
    control
        .checkpoint()
        .map_err(|_cancelled| Drawing::Stopped)?;
    let bgra = surface
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let rgba = pixel.demultiply();
            [rgba.blue(), rgba.green(), rgba.red(), rgba.alpha()]
        })
        .collect();
    let image = image::RgbaImage::from_raw(width, height, bgra).ok_or(Drawing::Stopped)?;
    Ok(Arc::new(RenderImage::new([image::Frame::new(image)])))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK: Palette = Palette {
        dark: true,
        well: 0x0010_1019,
    };

    #[test]
    fn sequence_preserves_default_actor_mirrors_and_message_labels() {
        let source = "sequenceDiagram\n  participant Depot\n  participant Courier\n  Depot->>Courier: Assign pickup\n  Courier-->>Depot: Confirm pickup\n  Note over Depot: Notify customer\n";
        let rendered = svg(source, DARK, &OperationControl::new()).expect("sequence output");
        assert_eq!(rendered.output_profile(), SvgOutputProfile::NativeCompact);
        let image = rendered.svg();
        assert_eq!(image.matches(">Depot<").count(), 2);
        assert_eq!(image.matches(">Courier<").count(), 2);
        for label in ["Assign pickup", "Confirm pickup", "Notify customer"] {
            assert!(image.contains(label), "missing {label}");
        }
    }

    #[test]
    fn sequence_with_an_actor_uses_the_compatible_svg_emitter() {
        let source =
            "sequenceDiagram\n  actor Reader\n  participant UI\n  Reader->>UI: Open document\n";
        let rendered = svg(source, DARK, &OperationControl::new()).expect("actor sequence output");
        assert_eq!(
            rendered.output_profile(),
            SvgOutputProfile::MermaidV12Parity
        );
        let image = rendered.svg();
        assert_eq!(image.matches(">Reader<").count(), 2);
        assert!(image.contains("Open document"));
        assert!(!image.contains("<foreignObject"));
        assert!(rasterize(image, &OperationControl::new()).is_ok());
    }

    fn label_widths(group: &usvg::Group, label: &str, widths: &mut Vec<u32>) {
        for node in group.children() {
            if let usvg::Node::Group(group) = node {
                label_widths(group, label, widths);
            }
            if let usvg::Node::Text(text) = node
                && text
                    .chunks()
                    .iter()
                    .map(usvg::TextChunk::text)
                    .collect::<String>()
                    == label
            {
                widths.push(u32::from(gpui::px(text.abs_bounding_box().width())));
            }
        }
    }

    #[test]
    fn actor_sequence_participant_labels_have_padding_in_resvg() {
        let pack = include_str!("../input_tests/mermaid_design_pack.fixture");
        let source = pack
            .split("```mermaid\n")
            .nth(3)
            .expect("actor sequence")
            .split("```")
            .next()
            .expect("fence source");
        let rendered = svg(source, DARK, &OperationControl::new()).expect("actor sequence SVG");
        let tree = usvg::Tree::from_str(rendered.svg(), &svg_options()).expect("resvg tree");
        for (actor, label) in [
            ("UI", "Document reader"),
            ("Worker", "Bounded render worker"),
        ] {
            let mut text_widths = Vec::new();
            label_widths(tree.root(), label, &mut text_widths);
            assert_eq!(text_widths.len(), 2, "{actor} should have mirrored text");
            let widest = text_widths.into_iter().max().expect("measured text");
            let panels: Vec<_> = rendered
                .svg()
                .split("<rect ")
                .skip(1)
                .filter_map(|rect| rect.split('>').next())
                .filter(|rect| rect.contains(&format!(" name=\"{actor}\"")))
                .filter_map(|rect| {
                    let width = rect.split_once(" width=\"")?.1.split('"').next()?;
                    Some(width.parse::<f32>().expect("numeric actor box width"))
                })
                .map(|width| u32::from(gpui::px(width)))
                .collect();
            assert_eq!(panels.len(), 2, "{actor} should have mirrored boxes");
            assert!(
                panels
                    .iter()
                    .all(|width| *width >= widest.saturating_add(16)),
                "{actor} text is {widest}px; boxes {panels:?} need 8px padding on each side"
            );
        }
    }

    fn message_ink_bottom(group: &usvg::Group, label: &str) -> Option<u32> {
        group.children().iter().find_map(|node| {
            if let usvg::Node::Group(group) = node {
                return message_ink_bottom(group, label);
            }
            let usvg::Node::Text(text) = node else {
                return None;
            };
            (text
                .chunks()
                .iter()
                .map(usvg::TextChunk::text)
                .collect::<String>()
                == label)
                .then(|| u32::from(gpui::px(text.flattened().abs_bounding_box().bottom())))
        })
    }

    #[test]
    fn compatible_sequence_arrows_leave_a_gap_below_the_glyphs() {
        for (arrow, class, label) in [
            (
                "->>",
                "messageLine0",
                "Open a document with a Mermaid fence",
            ),
            ("-->>", "messageLine1", "Too large, code is available"),
            ("-->>", "messageLine1", "Drawing ready"),
        ] {
            let source = format!(
                "sequenceDiagram\n  actor Reader\n  participant UI\n  Reader{arrow}UI: {label}\n"
            );
            let svg = svg(&source, DARK, &OperationControl::new()).expect("message SVG");
            let marked = svg.svg().replace(
                &format!("class=\"{class}\""),
                &format!("id=\"arrow-for-test\" class=\"{class}\""),
            );
            let tree = usvg::Tree::from_str(&marked, &svg_options()).expect("resvg tree");
            let line_top = tree
                .node_by_id("arrow-for-test")
                .expect("message line")
                .abs_stroke_bounding_box()
                .top();
            let line_top = u32::from(gpui::px(line_top));
            let label_bottom = message_ink_bottom(tree.root(), label).expect("painted text");
            assert!(
                label_bottom.saturating_add(2) <= line_top,
                "{label:?}: ink ends at {label_bottom}px, arrow starts at {line_top}px"
            );
        }
    }

    #[test]
    fn model_and_output_limits_fail_as_too_large() {
        let source = (0..800).fold(String::from("flowchart TD\n"), |mut source, node| {
            use std::fmt::Write as _;
            writeln!(source, "Depot --> N{node}").expect("string append");
            source
        });
        assert!(matches!(
            draw(&source, DARK, OperationControl::new()),
            Drawing::TooLarge
        ));
        let giant = r#"<svg xmlns="http://www.w3.org/2000/svg" width="99999" height="99999"/>"#;
        assert!(matches!(
            rasterize(giant, &OperationControl::new()),
            Err(Drawing::TooLarge)
        ));
    }

    #[test]
    fn cancelled_drawing_is_not_a_syntax_error() {
        let control = OperationControl::new();
        control.cancel();
        assert!(matches!(
            draw("flowchart LR\nA --> B", DARK, control),
            Drawing::Stopped
        ));
    }
}
