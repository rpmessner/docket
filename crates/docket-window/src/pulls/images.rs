use super::{
    Shell,
    forge::{endpoint, fetch_image},
};
use crate::markdown::{self, Block, Kind};
use gpui::{RenderImage, prelude::*};
use std::{
    ffi::OsStr,
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::{Cursor, Read, Write},
    path::Path,
    sync::Arc,
    time::Duration,
};

const LIMIT: u64 = 8 * 1024 * 1024;
const COUNT: usize = 16;

fn decode(bytes: &[u8]) -> Result<Arc<RenderImage>, &'static str> {
    use image::ImageDecoder;
    let format = image::guess_format(bytes).map_err(|_error| "Unknown image")?;
    if !matches!(
        format,
        image::ImageFormat::Png
            | image::ImageFormat::Jpeg
            | image::ImageFormat::WebP
            | image::ImageFormat::Gif
    ) {
        return Err("Unsupported format");
    }
    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let decoder = reader.into_decoder().map_err(|_error| "Invalid image")?;
    let (w, h) = decoder.dimensions();
    if !(1..=9_000_000).contains(&w.saturating_mul(h)) {
        return Err("Image too large");
    }
    let mut data = image::DynamicImage::from_decoder(decoder)
        .map_err(|_error| "Could not decode image")?
        .into_rgba8();
    // GPUI stores BGRA, not RGBA. Keep just the first frame.
    for pixel in data.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Ok(Arc::new(RenderImage::new([image::Frame::new(data)])))
}

fn load(dir: &Path, url: &str, path: Option<&OsStr>) -> Result<Arc<RenderImage>, &'static str> {
    let mut hash = DefaultHasher::new();
    url.hash(&mut hash);
    let key = format!("{:016x}", hash.finish());
    let prefix = format!("{url}\n");
    // Verify the full key too. A collision must never substitute another screenshot.
    if let Ok(file) = docket_platform::open_beneath(dir, Path::new(&key))
        && file.metadata().is_ok_and(|m| {
            m.is_file()
                && m.modified()
                    .is_ok_and(|t| t.elapsed().is_ok_and(|age| age < Duration::from_secs(3600)))
        })
    {
        let mut buf = Vec::new();
        if file
            .take(LIMIT.saturating_add(4097))
            .read_to_end(&mut buf)
            .is_ok()
            && let Some(data) = buf.strip_prefix(prefix.as_bytes())
            && let Ok(image) = decode(data)
        {
            return Ok(image);
        }
    }
    fs::create_dir_all(dir).map_err(|_error| "Cache unavailable")?;
    let bytes = fetch_image(dir, path, url, LIMIT)?;
    let image = decode(&bytes)?;
    if let Ok(mut file) = tempfile::NamedTempFile::new_in(dir)
        && file
            .write_all(prefix.as_bytes())
            .and_then(|()| file.write_all(&bytes))
            .is_ok()
    {
        drop(file.persist(dir.join(key)));
    }
    Ok(image)
}

#[derive(Default, Clone)]
pub(super) struct Description {
    source: Arc<str>,
    pub(super) blocks: Arc<[Block]>,
    pictures: Vec<(String, Option<Arc<RenderImage>>)>,
    completed: usize,
    // Only a resting-card request should open the viewer on completion.
    card: Option<(String, String)>,
}

fn screenshot_urls(blocks: &[Block]) -> Vec<String> {
    let mut urls = Vec::new();
    for block in blocks {
        let mut collect = |span: &markdown::Span| {
            if urls.len() < COUNT
                && span.image
                && let Some(url) = &span.style.link
                && endpoint(url).is_some()
                && !urls.contains(url)
            {
                urls.push(url.clone());
            }
        };
        block.spans.iter().for_each(&mut collect);
        if let Kind::Table(rows) = &block.kind {
            rows.iter().flatten().flatten().for_each(collect);
        }
    }
    urls
}

pub(super) fn screenshot_count(source: &str) -> usize {
    screenshot_urls(&markdown::parse(source)).len()
}

impl Description {
    fn matches_card(&self, p: &super::Pull) -> bool {
        self.card.as_ref().is_some_and(|(url, head)| {
            url == &p.url && head == &p.head_ref_oid && self.source == p.body
        })
    }

    fn first_loaded(&self) -> Option<String> {
        self.pictures
            .iter()
            .find(|(_, image)| image.is_some())
            .map(|(url, _)| url.clone())
    }

    pub(super) fn card_label(&self, p: &super::Pull) -> (String, usize, bool) {
        let current = self.matches_card(p);
        let loading = current && self.completed < self.pictures.len();
        let failed = if current && !loading {
            self.pictures
                .iter()
                .filter(|(_, image)| image.is_none())
                .count()
        } else {
            0
        };
        let count = p.screenshots.saturating_sub(failed);
        let noun = if count == 1 {
            "screenshot"
        } else {
            "screenshots"
        };
        let label = if loading {
            format!("Loading {count} {noun}…")
        } else if count == 0 {
            if failed == 1 {
                "Retry screenshot"
            } else {
                "Retry screenshots"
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
        match crate::viewer::Viewer::screenshots(loaded, name) {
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
        use gpui::{SharedString, div, img, rgb};
        let description = &self.pulls.description;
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
                    div()
                        .id(key)
                        .map(crate::hit!(alt.to_owned()))
                        .cursor_pointer()
                        .w_full()
                        .child(
                            img(Arc::clone(image))
                                .w_full()
                                .h_full()
                                .max_h(gpui::px(420.))
                                .object_fit(gpui::ObjectFit::Contain),
                        )
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.open_screenshots(&name);
                            cx.notify();
                        })),
                );
            }
            if i >= description.completed {
                return tile
                    .p_2()
                    .text_color(rgb(t.muted))
                    .child(format!("Loading image… {alt}"));
            }
        }
        let name = url.to_owned();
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
    fn resting_pull(&self, url: &str) -> Option<&super::Pull> {
        if self.desk.decision == crate::State::Pulls
            && self.decisions_visible()
            && !self.all_projects()
        {
            self.pull(url)
        } else {
            None
        }
    }

    pub(super) fn card_screenshots(&mut self, url: &str, cx: &mut Context<Self>) {
        let Some(p) = self.resting_pull(url) else {
            return;
        };
        let d = &self.pulls.description;
        if d.matches_card(p) {
            if d.completed < d.pictures.len() {
                return;
            }
            if let Some(name) = d.first_loaded() {
                self.open_screenshots(&name);
                cx.notify();
                return;
            }
        }
        self.load_description(
            Arc::clone(&p.body),
            Some((p.url.clone(), p.head_ref_oid.clone())),
            cx,
        );
        cx.notify();
    }

    fn current_card(&self) -> bool {
        let d = &self.pulls.description;
        d.card
            .as_ref()
            .and_then(|(url, _)| self.resting_pull(url))
            .is_some_and(|p| d.matches_card(p))
    }

    pub(super) fn prepare_description(&mut self, cx: &Context<Self>) {
        if self.current_card() {
            return;
        }
        let source = self
            .desk
            .pull
            .as_deref()
            .and_then(|url| self.pull(url))
            .map_or_else(Arc::default, |p| Arc::clone(&p.body));
        if self.pulls.description.source == source {
            self.pulls.description.card = None;
            return;
        }
        self.load_description(source, None, cx);
    }

    fn load_description(
        &mut self,
        source: Arc<str>,
        card: Option<(String, String)>,
        cx: &Context<Self>,
    ) {
        let blocks: Arc<[Block]> = markdown::parse(&source).into();
        let urls = screenshot_urls(&blocks);
        self.pulls.description = Description {
            source,
            blocks: Arc::clone(&blocks),
            pictures: urls.iter().map(|url| (url.clone(), None)).collect(),
            completed: 0,
            card,
        };
        if urls.is_empty() {
            return;
        }
        let path = self.pulls.path.clone();
        let dir = self.journal.as_ref().map(|j| j.0.join("pull-images"));
        cx.spawn(async move |this, cx| {
            for (i, url) in urls.into_iter().enumerate() {
                let dir = dir.clone();
                let path = path.clone();
                let image = cx
                    .background_spawn(async move {
                        load(
                            dir.as_deref().ok_or("No state directory")?,
                            &url,
                            path.as_deref(),
                        )
                    })
                    .await;
                if !this
                    .update(cx, |s, cx| {
                        let d = &mut s.pulls.description;
                        // A second click can start a new request for the same body.
                        if !Arc::ptr_eq(&d.blocks, &blocks) {
                            return false;
                        }
                        if let Some((_, slot)) = d.pictures.get_mut(i)
                            && let Ok(image) = image
                        {
                            *slot = Some(image);
                        }
                        d.completed = i.saturating_add(1);
                        if d.completed == d.pictures.len()
                            && d.card.is_some()
                            && let Some(name) = d.first_loaded()
                            && s.viewer.is_none()
                            && s.current_card()
                        {
                            s.open_screenshots(&name);
                        }
                        cx.notify();
                        true
                    })
                    .unwrap_or(false)
                {
                    break;
                }
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
                "test \"$1\" = api && test \"$4\" = 'repos/demo/app/contents/test.png?ref=main' && exec /usr/bin/dd if={} status=none",
                png.display()
            ),
        );
        assert!(load(&cache, url, path).is_ok());
        crate::pulls::tests::stub(dir, "exit 1");
        assert!(load(&cache, url, path).is_ok());
        assert!(load(&cache, &url.replace("main", "other"), path).is_err());
        assert_eq!(fs::read_dir(cache).expect("cache").count(), 1);
        assert!(decode(b"<svg></svg>").is_err());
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
