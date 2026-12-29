use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, PartialEq, Eq)]
enum Route {
    Markdown,
    Folder,
    Image,
    Desktop,
    Browser,
}

fn format(path: &Path) -> Option<gpui::ImageFormat> {
    use gpui::ImageFormat;
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "png" => Some(ImageFormat::Png),
        "jpg" | "jpeg" => Some(ImageFormat::Jpeg),
        "gif" => Some(ImageFormat::Gif),
        "webp" => Some(ImageFormat::Webp),
        "svg" => Some(ImageFormat::Svg),
        _ => None,
    }
}
fn resolve(root: &Path, name: &str) -> Result<(Route, PathBuf), String> {
    if let Some(rest) = name
        .strip_prefix("https://")
        .or_else(|| name.strip_prefix("http://"))
        && !rest.is_empty()
        && !rest.starts_with('/')
        && !rest.contains(char::is_whitespace)
    {
        return Ok((Route::Browser, name.into()));
    }
    if name.is_empty() || name.contains("://") || name.contains(char::is_control) {
        return Err("Unsupported link.".into());
    }
    let unreadable = |_: std::io::Error| format!("Missing or unreadable: {name}");
    let root = root.canonicalize().map_err(unreadable)?;
    let path = root.join(name).canonicalize().map_err(unreadable)?;
    let relative = path
        .strip_prefix(&root)
        .map_err(|_e| format!("Outside this repo: {name}"))?;
    let relative = if relative.as_os_str().is_empty() {
        Path::new(".")
    } else {
        relative
    };
    let meta = docket_platform::metadata_beneath(&root, relative).map_err(unreadable)?;
    let kind = if meta.is_dir() {
        Route::Folder
    } else if !meta.is_file() {
        return Err("Not a regular file.".into());
    } else if format(&path).is_some() {
        Route::Image
    } else if path
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("md") || s.eq_ignore_ascii_case("markdown"))
    {
        Route::Markdown
    } else {
        Route::Desktop
    };
    Ok((kind, path))
}

use crate::{
    Event, Shell,
    markdown::{self, Block, Span, Style},
    theme::Theme,
};
use gpui::{Div, div, prelude::*, rgb};
use std::{io::Read, sync::Arc};

pub(super) fn link(
    id: impl Into<gpui::ElementId>,
    label: impl IntoElement,
    t: Theme,
    cx: &Context<Shell>,
    active: bool,
    open: impl Fn(&mut Shell, &mut Context<Shell>) + 'static,
) -> gpui::Stateful<Div> {
    div().id(id).min_w_0().child(label).when(active, |item| {
        item.cursor_pointer()
            .text_color(rgb(t.accent))
            .hover(Styled::underline)
            .on_click(cx.listener(move |s, event, _, cx| {
                if s.selection.is_click(event) {
                    open(s, cx);
                }
            }))
    })
}

fn relative(root: &Path, path: &Path) -> Result<String, String> {
    path.strip_prefix(root)
        .map_err(|e| e.to_string())?
        .to_str()
        .map(|s| if s.is_empty() { "." } else { s }.to_owned())
        .ok_or_else(|| "Invalid repo path.".into())
}
pub(super) fn desktop_image(root: &Path, name: &str) -> Result<PathBuf, String> {
    let (route, path) = resolve(root, name)?;
    if route != Route::Image {
        return Err("Not an image.".into());
    }
    Ok(path)
}
pub(super) fn image(root: &Path, name: &str) -> Result<Arc<gpui::Image>, String> {
    let path = desktop_image(root, name)?;
    let mut bytes = Vec::new();
    docket_platform::open_beneath(root, Path::new(&relative(root, &path)?))
        .and_then(|mut f| f.read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    let kind = format(&path).ok_or("Unsupported image.")?;
    // GPUI's default SVG resolver can read arbitrary href paths. Only pass
    // self-contained, uncompressed XML to it, never a second resource.
    if matches!(kind, gpui::ImageFormat::Svg)
        && !std::str::from_utf8(&bytes).is_ok_and(|xml| !xml.contains("href"))
    {
        return Err("Cannot preview compressed SVGs or SVGs with references.".into());
    }
    Ok(Arc::new(gpui::Image::from_bytes(kind, bytes)))
}

#[derive(Clone, Default)]
pub(super) struct Evidence {
    page: Option<Page>,
    pub(super) error: Option<String>,
    pending: Option<PathBuf>,
    pub(super) recorded: Option<String>,
}
#[derive(Clone)]
struct Page {
    name: String,
    source: String,
    blocks: Arc<[Block]>,
    picture: Option<Arc<gpui::Image>>,
}
impl Evidence {
    pub(super) fn name(&self) -> Option<&str> {
        Some(&self.page.as_ref()?.name)
    }
    pub(super) fn is_open(&self) -> bool {
        self.page.is_some() || self.error.is_some()
    }
    pub(super) fn clear(&mut self) {
        self.page = None;
        self.error = None;
    }
    pub(super) fn external(&mut self, path: PathBuf) {
        if cfg!(test) || std::env::var_os("DOCKET_NO_EXTERNAL_OPEN").is_some_and(|v| v == "1") {
            self.recorded = Some(path.display().to_string());
        } else {
            self.pending = Some(path);
        }
    }
    pub(super) fn launch(&mut self, cx: &mut gpui::App) {
        if let Some(path) = self.pending.take() {
            docket_platform::open_external(cx, &path);
        }
    }
}
fn folder(root: &Path, path: &Path) -> Result<Vec<Block>, String> {
    let mut files = Vec::new();
    for entry in fs::read_dir(path).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let target = relative(root, &entry.path())?;
        if matches!(
            resolve(root, &target),
            Ok((Route::Desktop | Route::Image | Route::Markdown, _))
        ) {
            files.push((name, target));
        }
    }
    files.sort_by(|a, b| (a.0 != "index.html", &a.0).cmp(&(b.0 != "index.html", &b.0)));
    if files.is_empty() {
        return Ok(markdown::parse("No readable files here."));
    }
    Ok(files
        .into_iter()
        .map(|(text, target)| Block {
            spans: vec![Span {
                image: false,
                text,
                style: Style {
                    link: Some(target),
                    ..Style::default()
                },
            }],
            ..Block::default()
        })
        .collect())
}

impl Shell {
    pub(super) fn evidence_root(&self, decision: bool) -> Option<&Path> {
        if decision {
            self.model
                .as_ref()?
                .roots
                .get(self.decision_root()?)
                .map(PathBuf::as_path)
        } else {
            Some(&self.repo()?.root)
        }
    }
    fn page(&self, name: &str, decision: bool) -> Result<Page, String> {
        let index = if decision {
            self.model
                .as_ref()
                .and_then(|m| {
                    m.repos
                        .iter()
                        .position(|r| Some(r.root.as_path()) == self.decision_root())
                })
                .ok_or("No decision project")?
        } else {
            self.ticket_index().ok_or("No ticket project")?
        };
        self.page_at(index, name, decision)
    }
    fn page_at(&self, index: usize, name: &str, decision: bool) -> Result<Page, String> {
        let model = self.model.as_ref().ok_or("No repository.")?;
        let repo = model
            .repos
            .get(index)
            .and_then(|r| r.readable())
            .ok_or("No repository.")?;
        let root = if decision {
            model.roots.get(&repo.root).ok_or("No repository.")?
        } else {
            &repo.root
        };
        let canonical = root.canonicalize().map_err(|e| e.to_string())?;
        let root = canonical.as_path();
        let mut source = name.to_owned();
        let mut picture = None;
        let blocks = if let Some(ticket) = repo.get(name) {
            source = format!("tickets/{}.md", ticket.id);
            markdown::parse(&format!(
                "# {}\n\n{} · P{}\n\n{}",
                ticket.title,
                ticket.status().label(),
                ticket.priority,
                ticket.body
            ))
        } else {
            let (kind, path) = resolve(root, name)?;
            match kind {
                Route::Markdown => markdown::parse(
                    &crate::drawer::read_path(root, &relative(root, &path)?)
                        .map_err(|_e| format!("Could not read {name}."))?,
                ),
                Route::Folder => {
                    source.clear();
                    folder(root, &path)?
                }
                Route::Desktop => {
                    let text = crate::drawer::read_path(root, &relative(root, &path)?)
                        .map_err(|_e| format!("Could not read {name} as text."))?;
                    vec![Block {
                        kind: markdown::Kind::Code,
                        spans: vec![Span {
                            image: false,
                            text,
                            style: Style::default(),
                        }],
                        ..Block::default()
                    }]
                }
                Route::Image => {
                    picture = Some(image(root, name)?);
                    Vec::new()
                }
                Route::Browser => return Err("Only local documents open here.".into()),
            }
        };
        Ok(Page {
            name: name.to_owned(),
            source,
            blocks: blocks.into(),
            picture,
        })
    }
    pub(super) fn history_page(
        &self,
        index: usize,
        name: Option<&str>,
        decision: bool,
    ) -> Option<Evidence> {
        let Ok(page) = name
            .map(|name| self.page_at(index, name, decision))
            .transpose()
        else {
            return None;
        };
        Some(Evidence {
            page,
            ..Evidence::default()
        })
    }
    pub(super) fn open_step_link(&mut self, name: &str) {
        self.begin_visit();
        self.desk.step_preview.clear();
        match self.page(name, true) {
            Ok(page) => self.desk.step_preview.page = Some(page),
            Err(error) => self.desk.step_preview.error = Some(error),
        }
        self.scroll.preview = gpui::ScrollHandle::default();
    }
    pub(super) fn step_document(&self, t: Theme, cx: &Context<Self>) -> Div {
        let preview = &self.desk.step_preview;
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .p_3()
            .gap_2()
            .child(
                div().flex().child(
                    crate::kit::navigation_link(
                        t,
                        "step-back",
                        "Back to steps".into(),
                        crate::kit::LinkArrow::Back,
                        crate::kit::State::Rest,
                    )
                    .map(crate::hit!("Back to steps"))
                    .tab_stop(false)
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.begin_visit();
                        s.desk.step_preview.clear();
                        cx.notify();
                    })),
                ),
            )
            .child(crate::scroll_cue::wrap(
                div()
                    .id("step-document")
                    .track_scroll(&self.scroll.preview)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .when_some(preview.error.clone(), |d, error| {
                        d.child(div().text_color(rgb(t.colors[2])).child(error))
                    })
                    .children(self.render_page(preview, None, true, t, cx)),
                &self.scroll.preview,
                t.background,
                t,
            ))
    }
    pub(super) fn refresh_evidence(&mut self) {
        if let Some(name) = self.desk.step_preview.name() {
            match self.page(name, true) {
                Ok(page) => self.desk.step_preview.page = Some(page),
                Err(error) => {
                    self.desk.step_preview.clear();
                    self.desk.step_preview.error = Some(error);
                }
            }
        }
        if let Some(page) = &self.desk.preview.page {
            match self.page(&page.name, true) {
                Ok(updated) => self.desk.preview.page = Some(updated),
                Err(error) => {
                    self.desk.preview.clear();
                    self.desk.preview.error = Some(error);
                }
            }
        }
        if let Some(page) = &self.evidence.page {
            match self.page(&page.name, false) {
                Ok(page) => self.evidence.page = Some(page),
                Err(e) => {
                    self.evidence.clear();
                    self.evidence.error = Some(e);
                }
            }
        }
    }
    pub(super) fn evidence_view(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        self.render_page(&self.evidence, None, false, t, cx)
    }
    pub(super) fn preview_view(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        if let Some(error) = &self.desk.preview.error {
            return Some(div().text_color(rgb(t.colors[2])).child(error.clone()));
        }
        self.render_page(&self.desk.preview, self.desk.question.clone(), false, t, cx)
    }
    fn render_page(
        &self,
        data: &Evidence,
        question: Option<String>,
        step: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let page = data.page.as_ref()?;
        let prose = crate::prose::Prose::new(t, self, cx)
            .step_document(step)
            .question(question)
            .document(&page.source, &page.blocks);
        Some(
            div()
                .flex()
                .flex_col()
                .pb_4()
                .child(
                    div()
                        .text_color(rgb(t.foreground))
                        .when(step, crate::hit!(format!("Step document {}", page.name)))
                        .child(prose.plain(page.name.clone())),
                )
                .when_some(page.picture.clone(), |d, picture| {
                    d.child(
                        gpui::img(picture)
                            .w_full()
                            .object_fit(gpui::ObjectFit::Contain),
                    )
                })
                .children(
                    page.blocks
                        .iter()
                        .enumerate()
                        .map(|(i, b)| prose.block(i, b).map(crate::hit!("preview text"))),
                ),
        )
    }
    pub(super) fn open_target(
        &mut self,
        name: &str,
        question: Option<&str>,
        siblings: &[String],
    ) -> Result<(), String> {
        if question.is_some_and(|id| self.inbox.exiting(id)) {
            return Err("Wait for the receipt to finish before opening evidence.".into());
        }
        self.evidence.error = None;
        if let Some(id) = question
            && let crate::scope::Row::Question(project, selected) = self.combined_row()
            && selected == id
            && self
                .decision_checkout()
                .and_then(crate::model::Checkout::readable)
                .is_some_and(|r| r.get(name).is_some())
        {
            let project = project.clone();
            if !self.target_project(&project) {
                return Err("Ticket project unavailable.".into());
            }
            return self.open_decision_ticket(name);
        }
        let root = self
            .evidence_root(question.is_some())
            .ok_or("No repository.")?
            .canonicalize()
            .map_err(|e| e.to_string())?;
        let repo = if question.is_some() {
            self.decision_checkout()
                .and_then(crate::model::Checkout::readable)
        } else {
            self.repo()
        };
        let ticket = repo.is_some_and(|repo| repo.get(name).is_some());
        let name = if ticket {
            name.to_owned()
        } else {
            let (kind, path) = resolve(&root, name)?;
            match kind {
                Route::Desktop | Route::Browser => {
                    self.evidence.external(path);
                    return Ok(());
                }
                Route::Image => {
                    let selected = relative(&root, &path)?;
                    let mut paths = Vec::new();
                    for item in siblings {
                        if let Ok(path) = desktop_image(&root, item)
                            && let Ok(p) = relative(&root, &path)
                            && !paths.contains(&p)
                        {
                            paths.push(p);
                        }
                    }
                    let index = paths
                        .iter()
                        .position(|s| s == &selected)
                        .unwrap_or_else(|| {
                            paths.push(selected);
                            paths.len().saturating_sub(1)
                        });
                    self.viewer = Some(crate::viewer::Viewer::open(root, paths, index)?);
                    self.desk.image_question = question.map(str::to_owned);
                    if question.is_some() {
                        self.layout(crate::desk::Event::Decisions);
                        self.desk.question.clone_from(&self.desk.image_question);
                    }
                    return Ok(());
                }
                Route::Folder | Route::Markdown => relative(&root, &path)?,
            }
        };
        let page = self.page(&name, question.is_some())?;
        self.begin_visit();
        if let Some(id) = question {
            self.decision_transition(Event::Inspect, Some(id.to_owned()))?;
            self.scroll.preview = gpui::ScrollHandle::default();
            self.desk.preview.page = Some(page);
            return Ok(());
        } else if !self.screen.document() {
            self.transition(Event::OpenDocument, Some(name))?;
        }
        self.scroll.drawer = gpui::ScrollHandle::default();
        self.evidence.page = Some(page);
        Ok(())
    }
    pub(super) fn open_listed(&mut self, name: &str) -> Result<(), String> {
        let id = self.ticket_id().ok_or("No ticket.")?;
        let prefix = format!("builds/{id}/");
        let paths = self
            .drawer
            .documents
            .iter()
            .map(|s| format!("{prefix}{s}"))
            .collect::<Vec<_>>();
        let path = format!("{prefix}{name}");
        if matches!(
            resolve(self.evidence_root(false).ok_or("No repo.")?, &path),
            Ok((Route::Markdown, _))
        ) {
            return self.transition(Event::OpenDocument, Some(name.into()));
        }
        self.open_target(&path, None, &paths)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn folder_lists_direct_files_index_first_and_does_not_follow_escapes() {
        let dir = tempfile::tempdir().expect("fixture");
        let root = dir.path();
        let path = root.join("evidence");
        fs::create_dir_all(path.join("nested")).expect("folder");
        for file in ["a.png", "index.html", "nested/hidden.md"] {
            fs::File::create_new(path.join(file)).expect("file");
        }
        std::os::unix::fs::symlink("/etc/passwd", path.join("outside")).expect("link");
        let listing = folder(root, &path).expect("listing");
        let files = listing
            .iter()
            .flat_map(|block| &block.spans)
            .filter_map(|s| s.style.link.as_deref())
            .collect::<Vec<_>>();
        assert_eq!(files, ["evidence/index.html", "evidence/a.png"]);
    }
    #[test]
    fn svg_cannot_ask_the_decoder_to_load_another_file() {
        use std::io::Write;
        let dir = tempfile::tempdir().expect("fixture");
        let root = dir.path();
        fs::File::create_new(root.join("ref.svg"))
            .expect("svg")
            .write_all(br#"<svg><image href="../other.png"/></svg>"#)
            .expect("reference");
        assert!(image(root, "ref.svg").is_err());
    }
    #[test]
    fn routes_only_readable_repo_files_and_web_links() {
        let dir = tempfile::tempdir().expect("fixture");
        let root = dir.path().canonicalize().expect("temp root").join("repo");
        fs::create_dir(&root).expect("repo");
        for (name, kind) in [
            ("brief.md", Route::Markdown),
            ("x.PNG", Route::Image),
            ("x.jpg", Route::Image),
            ("x.jpeg", Route::Image),
            ("x.gif", Route::Image),
            ("x.webp", Route::Image),
            ("x.svg", Route::Image),
            ("index.html", Route::Desktop),
            ("file.pdf", Route::Desktop),
        ] {
            fs::File::create_new(root.join(name)).expect("file");
            assert_eq!(resolve(&root, name), Ok((kind, root.join(name))));
        }
        assert_eq!(resolve(&root, ".").expect("folder").0, Route::Folder);
        for url in ["https://example.org", "http://example.org"] {
            assert_eq!(resolve(&root, url).expect("url").0, Route::Browser);
        }
        fs::File::create_new(dir.path().join("outside")).expect("outside");
        std::os::unix::fs::symlink("../outside", root.join("escape")).expect("link");
        for name in [
            "escape",
            "../outside",
            "missing",
            "file:///etc/passwd",
            "/etc/passwd",
            "javascript:alert(1)",
        ] {
            assert!(resolve(&root, name).is_err(), "{name}");
        }
    }
}
