use super::{
    Shell,
    forge::{fetch_image, immutable},
};
use crate::markdown::{self, Block, Kind};
use gpui::{RenderImage, prelude::*};
use std::{
    collections::VecDeque,
    ffi::OsStr,
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

const LIMIT: u64 = 8 * 1024 * 1024;
// Existing eager readers retain a bounded preload; this is not a PR evidence limit.
pub(crate) const PRELOAD: usize = 16;

// Derive the card state from the reader's pictures, never a second load queue.
docket_fsm::machine! {
    states { Idle, Loading, Ready, Failed }
    events { Click, Loaded, Unavailable }
    effects { Fetch, Show }
    refusals { Busy, Stale }
    transitions {
        Idle | Failed + Click => Loading / [Fetch];
        Ready + Click => Ready / [Show];
        Loading + Loaded => Ready / [Show];
        Loading + Unavailable => Failed / [];
    }
    refuse {
        Loading + Click => Busy;
        Idle | Ready | Failed + Loaded => Stale;
        Idle | Ready | Failed + Unavailable => Stale;
    }
}

#[derive(Clone, Debug)]
pub(super) enum Failure {
    Replace(&'static str, String),
    LocalMissing(String),
    Setup(&'static str),
    Download(&'static str),
}

impl Failure {
    fn viewer_message(self) -> &'static str {
        match self {
            Self::Replace(message, _) | Self::Setup(message) | Self::Download(message) => message,
            Self::LocalMissing(_) => "Missing on this machine",
        }
    }
    fn replace(message: &'static str, reason: &str) -> Self {
        Self::Replace(
            message,
            format!("{reason} The coordinator must replace it."),
        )
    }
    fn fetch(message: &'static str) -> Self {
        match message {
            "Not a GitHub image" => Self::replace(message, "Not a GitHub picture."),
            "gh response too large" => Self::replace(
                message,
                "File too large. Must be under 8 MiB (8,388,608 bytes).",
            ),
            "GitHub timed out" | "GitHub unavailable or offline" => Self::Download(message),
            _ => Self::Setup(message),
        }
    }
}

fn grouped(n: u32) -> String {
    let digits = n.to_string();
    let mut result = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i != 0 && digits.len().saturating_sub(i).is_multiple_of(3) {
            result.push(',');
        }
        result.push(ch);
    }
    result
}

const EDGE_LIMIT: u32 = 8192;
const AREA_LIMIT: u32 = 9_000_000;

fn size_reason(label: &str, value: u32, limit: u32) -> String {
    format!(
        "{label}: {} pixels. Limit: {}.",
        grouped(value),
        grouped(limit)
    )
}

pub(super) fn saved_size_reason(side: &str, recorded: &str) -> Option<String> {
    let line = recorded
        .strip_suffix(" The coordinator must replace it.")
        .unwrap_or(recorded);
    [
        ("Too wide", EDGE_LIMIT, Some("wide")),
        ("Too tall", EDGE_LIMIT, Some("tall")),
        ("Too large", AREA_LIMIT, None),
    ]
    .into_iter()
    .find_map(|(label, limit, adjective)| {
        let (number, _) = line
            .strip_prefix(label)?
            .strip_prefix(": ")?
            .split_once(" pixels. Limit: ")?;
        let Ok(value) = number.parse::<u32>() else {
            return None;
        };
        // Only recognize the exact sentence emitted by the picture validator.
        if value <= limit || line != size_reason(label, value, limit).replace(',', "") {
            return None;
        }
        let value = grouped(value);
        let limit = grouped(limit);
        Some(if let Some(adjective) = adjective {
            format!("{side} picture is {value} px {adjective}. Limit: {limit} px.")
        } else {
            format!("{side} picture has {value} pixels. Limit: {limit} pixels.")
        })
    })
}

fn dimensions(w: u32, h: u32) -> Result<(), Failure> {
    let pixels = w.saturating_mul(h);
    let reason = if w > EDGE_LIMIT {
        size_reason("Too wide", w, EDGE_LIMIT)
    } else if h > EDGE_LIMIT {
        size_reason("Too tall", h, EDGE_LIMIT)
    } else if pixels > AREA_LIMIT {
        size_reason("Too large", pixels, AREA_LIMIT)
    } else if pixels == 0 {
        "Empty picture.".into()
    } else {
        return Ok(());
    };
    Err(Failure::replace("Image too large", &reason))
}

pub(crate) fn decode(bytes: &[u8]) -> Result<Arc<RenderImage>, &'static str> {
    decode_picture(bytes).map_err(Failure::viewer_message)
}

fn decode_picture(bytes: &[u8]) -> Result<Arc<RenderImage>, Failure> {
    use image::ImageDecoder;
    let format = image::guess_format(bytes)
        .map_err(|_error| Failure::replace("Unknown image", "Unrecognized picture."))?;
    if !matches!(
        format,
        image::ImageFormat::Png
            | image::ImageFormat::Jpeg
            | image::ImageFormat::WebP
            | image::ImageFormat::Gif
    ) {
        return Err(Failure::replace(
            "Unsupported format",
            "Unsupported format. Use PNG, JPEG, WebP or GIF.",
        ));
    }
    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(EDGE_LIMIT);
    limits.max_image_height = Some(EDGE_LIMIT);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits.clone());
    let invalid = |message, error| {
        if matches!(error, image::ImageError::Limits(_)) {
            Failure::replace(message, "Needs too much memory. Limit: 64 MiB.")
        } else {
            Failure::replace(message, "Cannot decode picture.")
        }
    };
    let decoder = reader.into_decoder().map_err(|error| {
        // A dimension limit can fail before we get the decoder. Read only the
        // header again, still under the allocation cap, to name the dimension.
        if matches!(error, image::ImageError::Limits(_)) {
            let mut header = image::ImageReader::with_format(Cursor::new(bytes), format);
            limits.max_image_width = None;
            limits.max_image_height = None;
            header.limits(limits);
            if let Ok((w, h)) = header.into_dimensions()
                && let Err(failure) = dimensions(w, h)
            {
                return failure;
            }
        }
        invalid("Invalid image", error)
    })?;
    let (w, h) = decoder.dimensions();
    dimensions(w, h)?;
    let mut data = image::DynamicImage::from_decoder(decoder)
        .map_err(|e| invalid("Could not decode image", e))?
        .into_rgba8();
    // GPUI stores BGRA, not RGBA. Keep just the first frame.
    for pixel in data.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Ok(Arc::new(RenderImage::new([image::Frame::new(data)])))
}

pub(super) fn read_local_picture(root: &Path, relative: &str) -> Result<Arc<RenderImage>, Failure> {
    let file = docket_core::evidence::open_local(root, relative)
        .map_err(|_unreadable| Failure::LocalMissing(relative.to_owned()))?;
    decode_local_file(file, relative)
}

fn decode_local_file(file: fs::File, relative: &str) -> Result<Arc<RenderImage>, Failure> {
    let missing = |_error: std::io::Error| Failure::LocalMissing(relative.to_owned());
    let meta = file.metadata().map_err(missing)?;
    if !meta.is_file() {
        return Err(Failure::LocalMissing(relative.to_owned()));
    }
    if meta.len() > LIMIT {
        return Err(Failure::Replace(
            "Image too large",
            "File too large. Must be under 8 MiB (8,388,608 bytes).".into(),
        ));
    }
    let mut bytes = Vec::new();
    file.take(LIMIT.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(missing)?;
    if u64::try_from(bytes.len()).is_ok_and(|len| len > LIMIT) {
        return Err(Failure::Replace(
            "Image too large",
            "File too large. Must be under 8 MiB (8,388,608 bytes).".into(),
        ));
    }
    decode_picture(&bytes)
}

pub(crate) fn load(
    dir: &Path,
    url: &str,
    path: Option<&OsStr>,
) -> Result<Arc<RenderImage>, &'static str> {
    read_image(dir, url, path, &[])
}

fn read_image(
    dir: &Path,
    url: &str,
    path: Option<&OsStr>,
    roots: &[(String, PathBuf)],
) -> Result<Arc<RenderImage>, &'static str> {
    read_picture(dir, url, path, roots).map_err(Failure::viewer_message)
}

pub(super) fn read_picture(
    dir: &Path,
    url: &str,
    path: Option<&OsStr>,
    roots: &[(String, PathBuf)],
) -> Result<Arc<RenderImage>, Failure> {
    let mut hash = DefaultHasher::new();
    url.hash(&mut hash);
    let key = format!("{:016x}", hash.finish());
    let prefix = format!("{url}\n");
    // Verify the full key too. A collision must never substitute another screenshot.
    if let Ok(file) = docket_platform::open_beneath(dir, Path::new(&key))
        && file.metadata().is_ok_and(|m| {
            m.is_file()
                && (immutable(url)
                    || m.modified().is_ok_and(|t| {
                        t.elapsed().is_ok_and(|age| age < Duration::from_secs(3600))
                    }))
        })
    {
        let mut buf = Vec::new();
        if file
            .take(LIMIT.saturating_add(4097))
            .read_to_end(&mut buf)
            .is_ok()
            && let Some(data) = buf.strip_prefix(prefix.as_bytes())
            && data.len() < 8 * 1024 * 1024
            && let Ok(image) = decode(data)
        {
            return Ok(image);
        }
    }
    fs::create_dir_all(dir).map_err(|_error| Failure::Setup("Cache unavailable"))?;
    let bytes = fetch_image(dir, path, url, LIMIT, roots).map_err(Failure::fetch)?;
    let image = decode_picture(&bytes)?;
    if let Ok(mut file) = tempfile::NamedTempFile::new_in(dir)
        && file
            .write_all(prefix.as_bytes())
            .and_then(|()| file.write_all(&bytes))
            .is_ok()
    {
        static WRITER: Mutex<()> = Mutex::new(());
        let _writer = WRITER
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if file.persist(dir.join(key)).is_ok() {
            prune(dir, 500_000_000);
        }
    }
    Ok(image)
}

fn prune(dir: &Path, budget: u64) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut total = 0_u64;
    let mut files = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        if name.len() == 16
            && name.as_encoded_bytes().iter().all(u8::is_ascii_hexdigit)
            && let Ok(meta) = entry.metadata()
            && meta.is_file()
            && let Ok(time) = meta.modified()
        {
            total = total.saturating_add(meta.len());
            files.push((time, entry.path(), meta.len()));
        }
    }
    if total > budget {
        files.sort_unstable();
        for (_, path, size) in files {
            if fs::remove_file(path).is_ok() {
                total = total.saturating_sub(size);
            }
            if total <= budget {
                break;
            }
        }
    }
}

pub(in crate::pulls) mod browser;
mod queue;
pub(crate) use queue::{Visibility, prioritize};

#[derive(Default, Clone)]
pub(crate) struct Description {
    source: Arc<str>,
    local_root: Option<PathBuf>,
    pub(super) blocks: Arc<[Block]>,
    pictures: Vec<(String, Option<Arc<RenderImage>>)>,
    pending: std::collections::BTreeMap<usize, Visibility>,
    tasks: Vec<Arc<gpui::Task<()>>>,
    // Only a resting-card request should open the viewer on completion.
    card: Option<Card>,
}

#[derive(Clone)]
struct Card {
    root: PathBuf,
    url: String,
    head: String,
}

impl Card {
    fn new(root: &Path, pull: &super::Pull) -> Self {
        let (url, head) = pull.key();
        Self {
            root: root.to_owned(),
            url,
            head,
        }
    }
}

impl Description {
    pub(crate) fn remote(urls: &[String], gallery: &crate::machines::Gallery) -> Self {
        let mut description = Self::default();
        for (i, url) in urls.iter().enumerate() {
            let picture = gallery.loaded.get(url);
            if picture.is_none() {
                description.pending.insert(i, Visibility::default());
            }
            description.pictures.push((
                url.clone(),
                match picture {
                    Some(Ok(image)) => Some(Arc::clone(image)),
                    _ => None,
                },
            ));
        }
        description
    }
}

pub(crate) fn screenshot_urls(blocks: &[Block]) -> Vec<String> {
    screenshot_urls_for(blocks, docket_core::evidence::Source::PrAssets)
        .into_iter()
        .take(PRELOAD)
        .collect()
}

fn push_links<'a>(spans: impl Iterator<Item = &'a markdown::Span>, links: &mut Vec<&'a str>) {
    for span in spans {
        if span.image
            && let Some(url) = &span.style.link
        {
            links.push(url.as_str());
        }
    }
}

pub(crate) fn screenshot_urls_for(
    blocks: &[Block],
    source: docket_core::evidence::Source,
) -> Vec<String> {
    let mut links = Vec::new();
    for block in blocks {
        push_links(block.spans.iter(), &mut links);
        if let Kind::Table(rows) = &block.kind {
            push_links(rows.iter().flatten().flatten(), &mut links);
        }
    }
    docket_core::evidence::picture_order(links, source)
}

pub(crate) fn pr_blocks(body: &str) -> Vec<Block> {
    if body.len() <= docket_core::design_review::PULL_BODY_LIMIT {
        markdown::parse(body)
    } else {
        Vec::new()
    }
}

pub(super) fn screenshot_count(source: &str) -> usize {
    screenshot_count_for(source, docket_core::evidence::Source::PrAssets)
}

pub(super) fn screenshot_count_for(body: &str, source: docket_core::evidence::Source) -> usize {
    screenshot_urls_for(&pr_blocks(body), source).len()
}

impl Description {
    #[cfg(test)]
    pub(super) fn loading_fixture(&mut self, root: &Path, p: &super::Pull) {
        self.card = Some(Card::new(root, p));
        self.source = Arc::clone(&p.body);
        self.pending.insert(0, Visibility::default());
    }

    fn matches_card(&self, root: &Path, p: &super::Pull) -> bool {
        self.card.as_ref().is_some_and(|card| {
            card.root == root
                && card.url == p.url
                && card.head == p.head_ref_oid
                && self.source == p.body
                && self.local_root.is_some() == p.picture_source.is_local()
        })
    }

    fn first_loaded(&self) -> Option<String> {
        self.pictures
            .iter()
            .find(|(_, image)| image.is_some())
            .map(|(url, _)| url.clone())
    }

    fn card_state(&self, root: &Path, p: &super::Pull) -> State {
        if !self.matches_card(root, p) {
            State::Idle
        } else if !self.pending.is_empty() {
            State::Loading
        } else if self.pictures.iter().any(|(_, image)| image.is_some()) {
            State::Ready
        } else {
            State::Failed
        }
    }

    pub(super) fn card_label(&self, root: &Path, p: &super::Pull) -> (String, usize, bool) {
        let state = self.card_state(root, p);
        let loading = state == State::Loading;
        let failed = if matches!(state, State::Ready | State::Failed) {
            self.pictures
                .iter()
                .filter(|(_, image)| image.is_none())
                .count()
        } else {
            0
        };
        let missing_local = if p.review.source.is_local() && state == State::Idle {
            p.evidence.pictures().len()
        } else {
            0
        };
        let count = p.screenshots.saturating_sub(failed.max(missing_local));
        let noun = if count == 1 { "picture" } else { "pictures" };
        let label = if loading {
            format!("Loading {count} {noun}…")
        } else if state == State::Failed {
            if failed == 1 {
                "Retry picture"
            } else {
                "Retry pictures"
            }
            .into()
        } else {
            format!("View {count} {noun}")
        };
        (label, failed, loading)
    }
}

impl Shell {
    fn open_screenshots(&mut self, name: &str) {
        let loaded = self
            .pulls
            .description
            .pictures
            .iter()
            .filter_map(|(u, p)| Some((u.clone(), Arc::clone(p.as_ref()?))))
            .collect();
        let entries = crate::paired::entries(&self.pulls.description.source);
        match crate::viewer::Viewer::screenshots_with_root(
            loaded,
            name,
            entries,
            self.pulls.description.local_root.clone(),
        ) {
            Ok(viewer) => {
                self.desk.image_question = None;
                self.viewer = Some(viewer);
            }
            Err(error) => self.evidence.error = Some(error),
        }
    }

    pub(crate) fn screenshot(
        &self,
        id: String,
        url: &str,
        alt: &str,
        t: crate::theme::Theme,
        cx: &Context<Self>,
    ) -> gpui::Div {
        Self::picture_tile(&self.pulls.description, id, url, alt, t, cx, None)
    }

    pub(crate) fn picture_tile(
        description: &Description,
        id: String,
        url: &str,
        alt: &str,
        t: crate::theme::Theme,
        cx: &Context<Self>,
        far: Option<crate::machines::Source>,
    ) -> gpui::Div {
        use gpui::{SharedString, div, img, rgb};
        let tile = div().w_full().min_w_0().py_1();
        let key = SharedString::from(id);
        if let Some((i, (_, picture))) = description
            .pictures
            .iter()
            .enumerate()
            .find(|(_, (name, _))| name == url)
        {
            if let Some(image) = picture {
                let name = url.to_owned();
                return tile.child(
                    crate::kit::preview(
                        t,
                        key,
                        format!("View image: {alt}"),
                        div()
                            .flex()
                            .flex_col()
                            .w_full()
                            .bg(rgb(t.well))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .h(gpui::px(32.))
                                    .px_2()
                                    .gap_2()
                                    .text_size(gpui::px(12.))
                                    .text_color(rgb(t.accent))
                                    .child(crate::theme::Icon::ZoomIn.draw(15., t.accent))
                                    .child(div().min_w_0().truncate().child(if alt.is_empty() {
                                        "View image".into()
                                    } else {
                                        alt.to_owned()
                                    })),
                            )
                            .child(
                                img(Arc::clone(image))
                                    .w_full()
                                    .h(gpui::px(112.))
                                    .object_fit(gpui::ObjectFit::Contain),
                            ),
                    )
                    .map(crate::hit!(alt.to_owned()))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if let Some(source) = &far {
                            s.open_far_image(source, Some(&name));
                        } else {
                            s.open_screenshots(&name);
                        }
                        cx.notify();
                    })),
                );
            }
            if let Some(flag) = description.pending.get(&i) {
                return tile
                    .relative()
                    .child(prioritize(Arc::clone(flag)))
                    .p_2()
                    .text_color(rgb(t.muted))
                    .child(format!("Loading image… {alt}"));
            }
        }
        let name = url.to_owned();
        if let Some(source) = far {
            return tile
                .p_2()
                .text_sm()
                .bg(rgb(t.background))
                .child(format!("Image unavailable · {alt}"))
                .child(t.button(key, "Retry".into(), false).on_click(cx.listener(
                    move |s, _, _, cx| {
                        s.machines.retry_images(&source, Some(&name));
                        cx.notify();
                    },
                )));
        }
        let link = div()
            .id(key)
            .map(crate::hit!("failed image"))
            .truncate()
            .child(name.clone())
            .when(
                url.starts_with("https://") && !url.contains(char::is_control),
                |d| {
                    d.cursor_pointer()
                        .text_color(rgb(t.accent))
                        .underline()
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.evidence.external(name.clone().into());
                            s.evidence.launch(cx);
                        }))
                },
            );
        tile.p_2()
            .text_sm()
            .bg(rgb(t.background))
            .child(format!("Image unavailable · {alt}"))
            .child(link)
    }
    fn resting_pull(&self, root: &Path, url: &str) -> Option<&super::Pull> {
        if self.desk.decision != crate::State::Pulls || !self.decisions_visible() {
            return None;
        }
        self.pull_action_checkout(root, url)?;
        self.pull_in(root, url)
    }

    pub(super) fn card_screenshots(
        &mut self,
        root: &Path,
        url: &str,
        w: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        if self.browse_pull_pictures(root, url, w, cx) {
            return;
        }
        let Some(p) = self.resting_pull(root, url) else {
            return;
        };
        let state = self.pulls.description.card_state(root, p);
        self.card_event(root, url, state, Event::Click, cx);
    }

    fn card_event(
        &mut self,
        root: &Path,
        url: &str,
        state: State,
        event: Event,
        cx: &mut Context<Self>,
    ) {
        let Ok(next) = step(state, event) else { return };
        for effect in next.effects {
            match effect {
                Effect::Fetch => {
                    if let Some(p) = self.resting_pull(root, url) {
                        self.load_description(
                            Arc::clone(&p.body),
                            p.picture_source,
                            Some(Card::new(root, p)),
                            cx,
                        );
                    }
                }
                Effect::Show => {
                    if self.viewer.is_none()
                        && self.current_card()
                        && let Some(name) = self.pulls.description.first_loaded()
                    {
                        self.open_screenshots(&name);
                    }
                }
            }
        }
        cx.notify();
    }

    fn current_card(&self) -> bool {
        let d = &self.pulls.description;
        d.card.as_ref().is_some_and(|card| {
            self.resting_pull(&card.root, &card.url)
                .is_some_and(|p| d.matches_card(&card.root, p))
        })
    }

    pub(super) fn prepare_description(&mut self, cx: &Context<Self>) {
        if self.current_card() {
            return;
        }
        let (body, picture_source) = self
            .desk
            .pull
            .as_deref()
            .and_then(|url| self.pull(url))
            .map_or_else(Default::default, |p| {
                (Arc::clone(&p.body), p.picture_source)
            });
        let d = &self.pulls.description;
        if d.card.is_none()
            && d.source == body
            && d.local_root.is_some() == picture_source.is_local()
        {
            return;
        }
        self.load_description(body, picture_source, None, cx);
    }

    fn load_description(
        &mut self,
        source: Arc<str>,
        picture_source: docket_core::evidence::Source,
        card: Option<Card>,
        cx: &Context<Self>,
    ) {
        let blocks: Arc<[Block]> = pr_blocks(&source).into();
        let root = card
            .as_ref()
            .map(|c| &*c.root)
            .or_else(|| self.decision_root());
        let local_root = root
            .filter(|_| picture_source.is_local())
            .map(Path::to_owned);
        let mut urls = screenshot_urls_for(&blocks, picture_source);
        urls.truncate(PRELOAD);
        self.pulls.description = Description {
            source,
            local_root: local_root.clone(),
            blocks: Arc::clone(&blocks),
            pictures: urls.iter().map(|url| (url.clone(), None)).collect(),
            pending: std::collections::BTreeMap::new(),
            tasks: Vec::new(),
            card,
        };
        if urls.is_empty() {
            return;
        }
        let loader = self.picture_loader_for(local_root);
        let clicked = self.pulls.description.card.is_some();
        for (i, url) in urls.into_iter().enumerate() {
            let loader = Arc::clone(&loader);
            let blocks = Arc::clone(&blocks);
            let flag = Visibility::default();
            self.pulls.description.pending.insert(i, Arc::clone(&flag));
            let task = cx.spawn(async move |this, cx| {
                let image = loader
                    .picture(&url, flag, clicked, cx.background_executor().clone())
                    .await;
                drop(this.update(cx, |s, cx| {
                    let d = &mut s.pulls.description;
                    // A second click can start a new request for the same body.
                    if !Arc::ptr_eq(&d.blocks, &blocks) || d.pending.remove(&i).is_none() {
                        return;
                    }
                    if let Some((_, slot)) = d.pictures.get_mut(i)
                        && let Ok(image) = image
                    {
                        *slot = Some(image);
                    }
                    if d.pending.is_empty()
                        && let Some(card) = &d.card
                    {
                        let card = card.clone();
                        let event = if d.pictures.iter().any(|(_, image)| image.is_some()) {
                            Event::Loaded
                        } else {
                            Event::Unavailable
                        };
                        s.card_event(&card.root, &card.url, State::Loading, event, cx);
                    } else {
                        cx.notify();
                    }
                }));
            });
            self.pulls.description.tasks.push(Arc::new(task));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use docket_core::forge::endpoint;
    #[test]
    fn picture_limits_and_setup_are_not_download_failures() {
        for (width, height, reason) in [
            (8193, 1, "Too wide: 8,193 pixels. Limit: 8,192."),
            (1, 10000, "Too tall: 10,000 pixels. Limit: 8,192."),
        ] {
            let mut png = Cursor::new(Vec::new());
            image::GrayImage::new(width, height)
                .write_to(&mut png, image::ImageFormat::Png)
                .unwrap();
            assert!(
                matches!(decode_picture(png.get_ref()), Err(Failure::Replace(_, text)) if text.starts_with(reason))
            );
        }
        assert!(
            matches!(decode_picture(b"\x89PNG\r\n\x1a\n"), Err(Failure::Replace(_, text)) if text == "Cannot decode picture. The coordinator must replace it.")
        );
        assert!(
            matches!(Failure::fetch("gh response too large"), Failure::Replace(_, text) if text.contains("under 8 MiB (8,388,608 bytes)"))
        );
        for msg in [
            "gh not installed",
            "Could not start gh",
            "Sign in with gh auth login",
            "No GitHub remote",
        ] {
            assert!(matches!(Failure::fetch(msg), Failure::Setup(reason) if reason == msg));
        }
    }
    #[test]
    fn receipt_formats_only_recorded_size_diagnostics() {
        assert_eq!(
            saved_size_reason("Before", "Too tall: 9509 pixels. Limit: 8192.").as_deref(),
            Some("Before picture is 9,509 px tall. Limit: 8,192 px.")
        );
        assert_eq!(
            saved_size_reason(
                "After",
                "Too wide: 9000 pixels. Limit: 8192. The coordinator must replace it."
            )
            .as_deref(),
            Some("After picture is 9,000 px wide. Limit: 8,192 px.")
        );
        assert_eq!(
            saved_size_reason("Before", "Too large: 9392320 pixels. Limit: 9000000.").as_deref(),
            Some("Before picture has 9,392,320 pixels. Limit: 9,000,000 pixels.")
        );
        for changed in [
            "Too tall: 9509 pixels. Limit: 9000.",
            "Too tall: 9509 pixels. Limit: 8192. Check this note.",
            "Too tall: 1 pixels. Limit: 8192.",
        ] {
            assert_eq!(saved_size_reason("Before", changed), None);
        }
    }

    #[test]
    fn only_available_pictures_open_the_slideshow() {
        use super::{Effect, Event, State, TABLE, step};
        for row in TABLE {
            for &from in row.from {
                let result = step(from, row.event);
                assert_eq!(result, row.result);
                assert_eq!(
                    result.is_ok_and(|next| next.effects.contains(&Effect::Show)),
                    matches!(
                        (from, row.event),
                        (State::Ready, Event::Click) | (State::Loading, Event::Loaded)
                    )
                );
            }
        }
    }

    #[test]
    fn only_the_matching_commit_and_path_can_bypass_github() {
        let tmp = tempfile::tempdir().expect("scratch");
        let dir = tmp.path();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .current_dir(dir)
                .env("HOME", dir)
                .args(["-c", "user.name=Demo", "-c", "user.email=demo@example.com"])
                .args(args)
                .output()
                .expect("git");
            assert!(out.status.success(), "{out:?}");
            String::from_utf8(out.stdout)
                .expect("git output")
                .trim()
                .to_owned()
        };
        git(&["init", "-q"]);
        git(&["commit", "--allow-empty", "-m", "initial"]);
        git(&["worktree", "add", "--detach", "sibling"]);
        let file = dir.join("sibling/test image.png");
        image::RgbImage::new(20, 10).save(&file).expect("png");
        git(&["-C", "sibling", "add", "test image.png"]);
        git(&["-C", "sibling", "commit", "-m", "picture"]);
        let sha = git(&["-C", "sibling", "rev-parse", "HEAD"]);
        fs::File::create(&file).expect("truncate working file");
        let url = format!("https://github.com/demo/app/blob/{sha}/test%20image.png?raw=true");
        let cache = dir.join("cache");
        crate::pulls::tests::stub(dir, "echo network >> calls.txt; exit 1");
        let read = |url: &str| {
            read_image(
                &cache,
                url,
                Some(dir.as_os_str()),
                &[("demo/app".into(), dir.to_owned())],
            )
        };
        assert!(read(&url).is_ok());
        assert!(!cache.join("calls.txt").exists());
        for wrong in [
            url.replace("app/", "other/"),
            url.replace("test%20", "Test%20"),
            url.replace(&sha, &git(&["rev-parse", "HEAD"])),
            url.replace(&sha, "main"),
        ] {
            assert!(read(&wrong).is_err());
        }
        assert_eq!(
            fs::read_to_string(cache.join("calls.txt"))
                .expect("fallback")
                .lines()
                .count(),
            4
        );
    }

    #[test]
    fn prune_oldest_cache_entries_not_temporary_files() {
        let tmp = tempfile::tempdir().expect("scratch");
        let old = tmp.path().join("bbbbbbbbbbbbbbbb");
        let new = tmp.path().join("aaaaaaaaaaaaaaaa");
        let temporary = tmp.path().join(".partial");
        for path in [&old, &new, &temporary] {
            fs::File::create(path)
                .expect("file")
                .set_len(10)
                .expect("size");
        }
        fs::File::open(&old)
            .expect("old")
            .set_modified(std::time::SystemTime::UNIX_EPOCH)
            .expect("age");
        prune(tmp.path(), 10);
        assert!(!old.exists() && new.exists() && temporary.exists());
    }

    #[test]
    fn sixteen_pictures() {
        use std::{
            future::poll_fn,
            pin::pin,
            task::{Context, Poll, Waker},
        };

        let tmp = tempfile::tempdir().expect("scratch");
        let dir = tmp.path();
        let png = dir.join("image.png");
        image::RgbImage::new(20, 10).save(&png).expect("png");
        crate::pulls::tests::stub(
            dir,
            &format!(
                "echo fetch >> ../calls.txt; exec /bin/cat '{}'",
                png.display()
            ),
        );
        let calls = || {
            fs::read_to_string(dir.join("calls.txt"))
                .expect("calls")
                .lines()
                .count()
        };
        let mut shell = Shell::empty(Some(crate::journal::Journal(dir.to_owned())));
        shell.pulls.path = Some(dir.as_os_str().into());
        let loader = shell.picture_loader_for(None);
        let urls: Vec<_> = (0..PRELOAD)
            .map(|i| {
                format!(
                    "https://github.com/demo/app/blob/{}/ticket/a/{i}.png?raw=true",
                    "a".repeat(40)
                )
            })
            .collect();
        let dispatcher: Arc<dyn gpui::PlatformDispatcher> = Arc::new(gpui::TestDispatcher::new(0));
        let executor = gpui::BackgroundExecutor::new(Arc::clone(&dispatcher));
        let mut loading: Vec<_> = urls
            .iter()
            .map(|url| {
                Box::pin(Arc::clone(&loader).picture(
                    url,
                    Visibility::default(),
                    false,
                    executor.clone(),
                ))
            })
            .collect();
        let mut all = pin!(poll_fn(|cx| {
            loading.retain_mut(|picture| match picture.as_mut().poll(cx) {
                Poll::Pending => true,
                Poll::Ready(image) => {
                    image.expect("loaded picture");
                    false
                }
            });
            if loading.is_empty() {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        }));

        // GPUI only runs the enqueued downloads when we pump the test executor.
        assert!(
            all.as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
        executor.run_until_parked();
        let first_batch = calls();
        assert!(
            first_batch > 1,
            "serial loading: {first_batch} download in flight"
        );
        gpui::ForegroundExecutor::new(dispatcher).block_test(all);
        assert_eq!(calls(), 16);

        let cache = dir.join("pull-images");
        for entry in fs::read_dir(&cache).expect("entries") {
            fs::File::open(entry.expect("entry").path())
                .expect("file")
                .set_modified(std::time::SystemTime::UNIX_EPOCH)
                .expect("age");
        }
        for url in &urls {
            assert!(load(&cache, url, Some(dir.as_os_str())).is_ok());
        }
        assert_eq!(
            calls(),
            16,
            "aged pinned pictures should still come from disk"
        );
    }

    #[test]
    fn cache_uses_the_complete_url_and_does_not_store_errors() {
        let tmp = tempfile::tempdir().expect("scratch");
        let dir = tmp.path();
        let png = dir.join("image.png");
        image::RgbImage::new(20, 10).save(&png).expect("png");
        let url = "https://github.com/demo/app/blob/main/test.png?raw=true";
        let path = Some(dir.as_os_str());
        let cache = dir.join("cache");
        crate::pulls::tests::stub(
            dir,
            &format!(
                "test \"$1\" = api && test \"$4\" = 'repos/demo/app/contents/test.png?ref=main' && exec /bin/cat '{}'",
                png.display()
            ),
        );
        assert!(load(&cache, url, path).is_ok());
        crate::pulls::tests::stub(dir, "exit 1");
        assert!(load(&cache, url, path).is_ok());
        let entry = fs::read_dir(&cache)
            .expect("entries")
            .next()
            .expect("entry")
            .expect("file");
        fs::File::open(entry.path())
            .expect("file")
            .set_modified(std::time::SystemTime::UNIX_EPOCH)
            .expect("age");
        assert!(load(&cache, url, path).is_err());
        assert!(load(&cache, &url.replace("main", "other"), path).is_err());
        assert_eq!(fs::read_dir(cache).expect("cache").count(), 1);
        assert!(decode(b"<svg></svg>").is_err());
    }
    #[test]
    fn only_full_commit_paths_are_immutable() {
        let sha = "a".repeat(40);
        let raw = "https://raw.githubusercontent.com/demo/app";
        assert!(immutable(&format!("{raw}/{sha}/test.png?raw=true")));
        assert!(!immutable(&format!(
            "{raw}/main/test.png?ref=/{sha}/test.png"
        )));
        assert!(!immutable(&format!("{raw}?file=/{sha}/test.png")));
        assert!(!immutable(&format!("{raw}/abcdef1/test.png")));
        assert!(!immutable(&format!("{raw}/{}/test.png", "g".repeat(40))));
    }

    #[test]
    fn only_github_images() {
        assert_eq!(
            endpoint("https://github.com/demo/app/blob/main/screens/a.png?raw=true").as_deref(),
            Some("repos/demo/app/contents/screens/a.png?ref=main")
        );
        for url in [
            "https://github.com/user-attachments/assets/123",
            "https://user-images.githubusercontent.com/123/test.png",
        ] {
            assert_eq!(endpoint(url).as_deref(), Some(url));
        }
        for url in [
            "file:///etc/passwd",
            "https://github.com@outside.com/i",
            "https://evilgithubusercontent.com/i",
            "https://github.com/login?return_to=x",
            "https://github.com/a/b/blob/main/../c",
            "https://foo.github.com.evil/i",
            "http://github.com/user-attachments/assets/1",
        ] {
            assert!(endpoint(url).is_none(), "{url}");
        }
    }
}
