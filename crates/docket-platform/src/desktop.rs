use gpui::{AppContext, HeadlessAppContext, Pixels, Render, Size};
use std::{
    env,
    fs::{File, Metadata, OpenOptions},
    io::{self, Cursor},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::Arc,
};

/// # Errors
/// Fails when no config directory is available.
pub fn window_config() -> io::Result<PathBuf> {
    Ok(env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::home_dir().map(|h| h.join(".config")))
        .ok_or_else(|| io::Error::other("no user config directory"))?
        .join("docket/config.toml"))
}

fn state_home() -> Option<PathBuf> {
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::home_dir().map(|h| h.join(".local/state")))
}

#[must_use]
pub fn theme_source() -> Option<PathBuf> {
    state_home().map(|p| p.join("omarchy/current/theme/colors.toml"))
}

/// # Errors
/// Fails when no state directory is available.
pub fn journal_dir() -> io::Result<PathBuf> {
    Ok(state_home()
        .ok_or_else(|| io::Error::other("no state directory"))?
        .join("docket"))
}

#[must_use]
pub fn journal_options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed());
    options
}

#[must_use]
pub fn journal_id(metadata: &Metadata) -> u64 {
    metadata.ino()
}

/// # Errors
/// Rejects symlink traversal, escapes and inaccessible evidence.
pub fn open_beneath(root: &Path, path: &Path) -> io::Result<File> {
    use rustix::fs::{Mode, OFlags, ResolveFlags, openat2};
    let root = File::open(root)?;
    let fd = openat2(
        &root,
        path,
        OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK,
        Mode::empty(),
        ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS,
    )?;
    Ok(File::from(fd))
}

#[must_use]
pub fn paste_item(cx: &gpui::App) -> Option<gpui::ClipboardItem> {
    cx.read_from_clipboard()
}

pub fn copy_text(cx: &gpui::App, text: &str) {
    cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.to_owned()));
}

pub fn open_external(cx: &gpui::App, path: &Path) {
    if path.is_absolute() {
        cx.open_with_system(path);
    } else if let Some(url) = path.to_str() {
        cx.open_url(url);
    }
}

#[must_use]
pub fn application() -> gpui::Application {
    gpui_platform::application()
}

/// Wayland lacks window readback. Draw the snapshot with GPUI's offscreen atlas.
/// Always return borrowed data via `restore`, even if readback fails.
/// # Errors
/// Returns the renderer or PNG encoding error.
pub fn capture<V: Render + 'static>(
    snapshot: V,
    size: Size<Pixels>,
    scale: f32,
    restore: impl FnOnce(&mut V),
) -> Result<Vec<u8>, String> {
    let mut app = HeadlessAppContext::with_platform(
        gpui_platform::current_platform(true).text_system(),
        Arc::new(()),
        gpui_platform::current_headless_renderer,
    );
    let root = app.new(|_| snapshot);
    let result = (|| {
        let handle = app
            .open_window(size, |_, _| root.clone())
            .map_err(|e| e.to_string())?
            .into();
        app.simulate_window_scale_factor_change(handle, scale);
        app.run_until_parked();
        app.update_window(handle, |_, window, cx| window.draw(cx).clear(cx))
            .map_err(|e| e.to_string())?;
        app.capture_screenshot(handle).map_err(|e| e.to_string())
    })();
    root.update(&mut app, |snapshot, _| restore(snapshot));
    let image = result?;
    let mut png = Cursor::new(Vec::new());
    image
        .write_to(&mut png, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(png.into_inner())
}
