//! PROBE, throwaway. Question: can a standalone GPUI window draw docket's graph with pan and zoom?
//! Data: mod/graph.py over real tickets (stand-in for the Rust core). Run: cargo run [epic-id]
use gpui::{
    App, Bounds, Context, Hsla, MouseButton, MouseMoveEvent, PathBuilder, Pixels, Point,
    ScrollEvent, Window, WindowBounds, WindowOptions, canvas, div, point, prelude::*, px, rgb,
    size,
};
use gpui_platform::application;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize, Clone)]
struct Node { id: String, title: String, state: String, layer: usize, row: usize }
#[derive(Deserialize, Clone)]
struct Epic { id: String, title: String, nodes: Vec<Node>, edges: Vec<(String, String, Vec<usize>)> }
#[derive(Deserialize)]
struct Data { epics: Vec<Epic> }

const NW: f32 = 210.0; const NH: f32 = 46.0; const GY: f32 = 22.0; const PAD: f32 = 24.0;
const TRACK: f32 = 9.0; const HEAD: f32 = 7.0;

struct Graph { epic: Epic, pan: Point<Pixels>, zoom: f32, last: Option<Point<Pixels>>, selected: Option<String> }

/// One edge as a right-angle polyline in graph coordinates.
fn routes(epic: &Epic) -> (Vec<(String, String, Vec<(f32, f32)>)>, f32) {
    let by: BTreeMap<&str, &Node> = epic.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let layers = epic.nodes.iter().map(|n| n.layer).max().unwrap_or(0) + 1;
    let mut gutters: Vec<BTreeMap<usize, Vec<usize>>> = vec![BTreeMap::new(); layers];
    let plans: Vec<_> = epic.edges.iter().filter_map(|(a, b, via)| {
        let (na, nb) = (by.get(a.as_str())?, by.get(b.as_str())?);
        let mut stops = vec![na.row]; stops.extend(via); stops.push(nb.row);
        for i in 1..stops.len() { if stops[i] != stops[i - 1] { gutters[na.layer + i - 1].entry(stops[i]).or_default().push(stops[i - 1]); } }
        Some((a.clone(), b.clone(), na.layer, nb.layer, stops))
    }).collect();
    let track: Vec<BTreeMap<usize, usize>> = gutters.iter().map(|m| {
        let mut info: Vec<(usize, bool)> = m.iter().map(|(d, s)| (*d, (s.iter().sum::<usize>() as f32 / s.len() as f32) < *d as f32)).collect();
        info.sort_by(|x, y| y.1.cmp(&x.1).then(if x.1 { y.0.cmp(&x.0) } else { x.0.cmp(&y.0) }));
        info.into_iter().enumerate().map(|(i, (d, _))| (d, i)).collect()
    }).collect();
    let gx = (16.0 + HEAD + 14.0 + gutters.iter().map(|m| m.len()).max().unwrap_or(0) as f32 * TRACK).max(64.0);
    let cy = |row: usize| PAD + row as f32 * (NH + GY) + NH / 2.0;
    let out = plans.into_iter().map(|(a, b, la, lb, stops)| {
        let mut pts = vec![(PAD + la as f32 * (NW + gx) + NW, cy(stops[0]))];
        for i in 1..stops.len() { if stops[i] != stops[i - 1] {
            let g = la + i - 1; let x = PAD + g as f32 * (NW + gx) + NW + 14.0 + track[g][&stops[i]] as f32 * TRACK;
            pts.push((x, cy(stops[i - 1]))); pts.push((x, cy(stops[i])));
        } }
        pts.push((PAD + lb as f32 * (NW + gx) - HEAD, cy(*stops.last().unwrap())));
        (a, b, pts)
    }).collect();
    (out, gx)
}

fn state_color(state: &str) -> Hsla {
    match state { "building" => rgb(0xf9e2af), "ready" => rgb(0xa6e3a1), "blocked" => rgb(0xf38ba8), _ => rgb(0x6c7086) }.into()
}

impl Render for Graph {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (edges, gx) = routes(&self.epic);
        let (pan, zoom, sel) = (self.pan, self.zoom, self.selected.clone());
        let nodes = self.epic.nodes.clone();
        let hot = |a: &str, b: &str| sel.as_deref().is_some_and(|s| s == a || s == b);
        let paint_edges: Vec<(Vec<(f32, f32)>, bool)> = edges.iter().map(|(a, b, p)| (p.clone(), hot(a, b))).collect();
        let any = sel.is_some();
        div().size_full().bg(rgb(0x1e1e2e)).text_color(rgb(0xcdd6f4)).flex().flex_col()
            .child(div().px_4().py_2().border_b_1().border_color(rgb(0x45475a)).flex().gap_4().items_center()
                .child(div().text_sm().font_weight(gpui::FontWeight::SEMIBOLD).child(self.epic.title.clone()))
                .child(div().text_xs().text_color(rgb(0x7f849c)).child(format!("{} · zoom {:.0}% · drag to pan, scroll to zoom, click a ticket", self.epic.id, zoom * 100.0))))
            .child(div().id("canvas").flex_1().relative().overflow_hidden()
                .on_mouse_down(MouseButton::Left, cx.listener(|this, ev: &gpui::MouseDownEvent, _, _| { this.last = Some(ev.position); }))
                .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, _| { this.last = None; }))
                .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                    if ev.pressed_button != Some(MouseButton::Left) { this.last = None; return; }
                    if let Some(last) = this.last { this.pan = this.pan + (ev.position - last); cx.notify(); }
                    this.last = Some(ev.position);
                }))
                .on_scroll(cx.listener(|this, ev: &ScrollEvent, _, cx| {
                    let dy = ev.delta.pixel_delta(px(20.0)).y.as_f32();
                    let next = (this.zoom * (1.0 + dy * 0.004)).clamp(0.25, 3.0);
                    // Keep the point under the cursor fixed (window space; close enough for a probe).
                    let k = next / this.zoom; let c = ev.position;
                    this.pan = point(c.x - (c.x - this.pan.x) * k, c.y - (c.y - this.pan.y) * k);
                    this.zoom = next; cx.notify();
                }))
                .child(canvas(move |_, _, _| {}, move |bounds: Bounds<Pixels>, _, window, _| {
                    let o = bounds.origin;
                    let at = |(x, y): (f32, f32)| point(o.x + pan.x + px(x * zoom), o.y + pan.y + px(y * zoom));
                    for (pts, hot) in &paint_edges {
                        let mut b = PathBuilder::stroke(px(if *hot { 2.5 } else { 1.5 } * zoom.max(0.6)));
                        b.move_to(at(pts[0]));
                        for i in 1..pts.len() - 1 {
                            let (p, c, n) = (pts[i - 1], pts[i], pts[i + 1]);
                            let d1 = ((c.0 - p.0).powi(2) + (c.1 - p.1).powi(2)).sqrt(); let d2 = ((n.0 - c.0).powi(2) + (n.1 - c.1).powi(2)).sqrt();
                            let k = 8f32.min(d1 / 2.0).min(d2 / 2.0);
                            if k < 1.0 { b.line_to(at(c)); continue; }
                            b.line_to(at((c.0 - (c.0 - p.0) / d1 * k, c.1 - (c.1 - p.1) / d1 * k)));
                            b.curve_to(at((c.0 + (n.0 - c.0) / d2 * k, c.1 + (n.1 - c.1) / d2 * k)), at(c));
                        }
                        let end = pts[pts.len() - 1]; b.line_to(at(end));
                        let color: Hsla = if *hot { rgb(0x89b4fa).into() } else { Hsla::from(rgb(0x7f849c)).opacity(if any { 0.25 } else { 1.0 }) };
                        if let Ok(path) = b.build() { window.paint_path(path, color); }
                        let mut h = PathBuilder::fill();
                        h.move_to(at((end.0 - 2.0, end.1 - 5.0))); h.line_to(at((end.0 + HEAD - 1.0, end.1))); h.line_to(at((end.0 - 2.0, end.1 + 5.0))); h.close();
                        if let Ok(path) = h.build() { window.paint_path(path, color); }
                    }
                }).absolute().size_full())
                .children(nodes.into_iter().map(|n| {
                    let x = PAD + n.layer as f32 * (NW + gx); let y = PAD + n.row as f32 * (NH + GY);
                    let on = sel.as_deref() == Some(n.id.as_str()); let id = n.id.clone();
                    div().id(gpui::SharedString::from(n.id.clone())).absolute()
                        .left(pan.x + px(x * zoom)).top(pan.y + px(y * zoom)).w(px(NW * zoom)).h(px(NH * zoom))
                        .px(px(8.0 * zoom)).py(px(4.0 * zoom)).rounded(px(6.0 * zoom)).overflow_hidden()
                        .bg(if on { rgb(0x45475a) } else { rgb(0x313244) }).border_1().border_color(if on { rgb(0x89b4fa).into() } else { state_color(&n.state) })
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| { this.selected = if this.selected.as_deref() == Some(id.as_str()) { None } else { Some(id.clone()) }; cx.notify(); }))
                        .child(div().text_size(px(11.0 * zoom)).text_color(rgb(0x7f849c)).child(n.id.clone()))
                        .child(div().text_size(px(12.0 * zoom)).truncate().child(n.title.clone()))
                })))
    }
}

fn main() {
    let home = std::env::var("HOME").expect("HOME");
    let out = std::process::Command::new("python3").args(["-I", &format!("{home}/dev/utils/docket/mod/graph.py"), &format!("{home}/dev/dotfiles"), &format!("{home}/dev/utils/skills")]).output().expect("graph.py");
    let data: Data = serde_json::from_slice(&out.stdout).expect("graph json");
    let want = std::env::args().nth(1);
    let epic = data.epics.iter().find(|e| Some(&e.id) == want.as_ref()).unwrap_or(&data.epics[0]).clone();
    application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1400.), px(900.)), cx);
        cx.open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| cx.new(|_| Graph { epic, pan: point(px(0.), px(0.)), zoom: 1.0, last: None, selected: None })).detach_and_log_err(cx);
        cx.activate(true);
    });
}
