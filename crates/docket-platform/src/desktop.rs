use gpui::{AppContext, HeadlessAppContext, Pixels, Render, Size};
use std::{
    env,
    fs::{Metadata, OpenOptions},
    io::{self, Cursor},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::Arc,
};

mod dock_badge;
pub use dock_badge::DOCK_BADGE;
mod swipes;
pub use swipes::swipe_log;
mod gestures;
pub use gestures::{keep_horizontal_scroll, trace_gestures, track_history_swipe};
mod shortcuts;
pub use shortcuts::{KeyMap, Shortcut, remote_shortcut, shortcut, shortcut_hint};

fn state_home() -> Option<PathBuf> {
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::home_dir().map(|h| h.join(".local/state")))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThemeSource {
    File,
    System,
}

pub const THEME_SOURCE: ThemeSource = if cfg!(target_os = "macos") {
    ThemeSource::System
} else {
    ThemeSource::File
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Appearance {
    Light,
    Dark,
}

impl ThemeSource {
    #[must_use]
    pub fn appearance(self, current: gpui::WindowAppearance) -> Option<Appearance> {
        use gpui::WindowAppearance::{Dark, Light, VibrantDark, VibrantLight};
        match self {
            Self::File => None,
            Self::System => Some(match current {
                Light | VibrantLight => Appearance::Light,
                Dark | VibrantDark => Appearance::Dark,
            }),
        }
    }

    pub fn observe(self, window: &gpui::Window) {
        if self == Self::System {
            window
                .observe_window_appearance(|window, _| window.refresh())
                .detach();
        }
    }

    fn path(self) -> Option<PathBuf> {
        match self {
            Self::File => state_home().map(|p| p.join("omarchy/current/theme/colors.toml")),
            Self::System => None,
        }
    }
}

#[must_use]
pub fn theme_source() -> Option<PathBuf> {
    THEME_SOURCE.path()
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
#[cfg(target_os = "linux")]
pub fn open_beneath(root: &Path, path: &Path) -> io::Result<std::fs::File> {
    use rustix::fs::{Mode, OFlags, ResolveFlags, openat2};
    use std::fs::File;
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

#[cfg(target_os = "linux")]
pub fn select_text(cx: &gpui::App, text: &str) {
    if KeyMap::current(cx) == KeyMap::Control {
        cx.write_to_primary(gpui::ClipboardItem::new_string(text.to_owned()));
    }
}

#[must_use]
#[cfg(target_os = "linux")]
pub fn primary_text(cx: &gpui::App) -> Option<String> {
    cx.read_from_primary().and_then(|item| item.text())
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

/// GPUI asks `AppKit` to terminate the process instead of returning from `run`.
pub const QUIT_TERMINATES_PROCESS: bool = cfg!(target_os = "macos");

#[must_use]
pub fn application() -> gpui::Application {
    gpui_platform::application()
}

/// Install GPUI's foreground presentation delegate without asking for permission.
/// Its send API acknowledges queueing only, so delivery uses the native callbacks.
pub fn prepare_notifications(_cx: &gpui::App) {
    #[cfg(target_os = "macos")]
    {
        use std::io::Write;
        let message = if crate::notification::mac::installed() {
            _cx.on_system_notification_response(|_, _| {});
            "docket: primary selection is unavailable on macOS"
        } else {
            "docket: desktop notifications and primary selection are unavailable on macOS"
        };
        drop(writeln!(io::stderr(), "{message}"));
    }
}

/// Even headless, `MacPlatform` requires the main thread. Test workers need only text.
#[must_use]
pub fn headless_text_system() -> Arc<dyn gpui::PlatformTextSystem> {
    #[cfg(target_os = "macos")]
    {
        Arc::new(gpui_platform_apple::AppleTextSystem::new())
    }
    #[cfg(not(target_os = "macos"))]
    {
        // A whole headless platform starts dozens of dispatcher threads that outlive it, and
        // tests build one app each, so build it once for the process and share its text system.
        static TEXT_SYSTEM: std::sync::OnceLock<Arc<dyn gpui::PlatformTextSystem>> =
            std::sync::OnceLock::new();
        TEXT_SYSTEM
            .get_or_init(|| gpui_platform::current_platform(true).text_system())
            .clone()
    }
}

/// Draw the snapshot with GPUI's offscreen atlas, not the native window.
/// Always return borrowed data via `restore`, even if readback fails.
/// # Errors
/// Returns the renderer or PNG encoding error.
pub fn capture<V: Render + 'static>(
    snapshot: V,
    size: Size<Pixels>,
    scale: f32,
    restore: impl FnOnce(&mut V),
) -> Result<Vec<u8>, String> {
    capture_with_renderer(current_headless_renderer, snapshot, size, scale, restore)
}

pub use gpui_platform::current_headless_renderer;
pub type RendererFactory = fn() -> gpui::Result<Option<Box<dyn gpui::PlatformHeadlessRenderer>>>;

/// Read the current headless frame without losing pointer or keyboard focus.
///
/// # Errors
/// Returns the renderer's readback error if no frame is available.
pub fn headless_frame(
    app: &mut HeadlessAppContext,
    handle: gpui::AnyWindowHandle,
) -> Result<image::RgbaImage, String> {
    app.capture_screenshot(handle)
        .map_err(|e| format!("offscreen readback failed: {e:#}"))
}

/// # Errors
/// Returns the renderer or PNG encoding error after restoring the snapshot.
pub fn capture_with_renderer<V: Render + 'static>(
    renderer: RendererFactory,
    snapshot: V,
    size: Size<Pixels>,
    scale: f32,
    restore: impl FnOnce(&mut V),
) -> Result<Vec<u8>, String> {
    let mut app =
        HeadlessAppContext::with_platform(headless_text_system(), Arc::new(()), move || {
            match renderer()? {
                Some(device) => Ok(Some(device)),
                None => Err(io::Error::other("no headless renderer for this platform").into()),
            }
        });
    let root = app.new(|_| snapshot);
    let result = (|| {
        let handle = app
            .open_window(size, |_, _| root.clone())
            .map_err(|e| format!("offscreen renderer unavailable: {e:#}"))?
            .into();
        app.simulate_window_scale_factor_change(handle, scale);
        app.run_until_parked();
        app.update_window(handle, |_, window, cx| window.draw(cx).clear(cx))
            .map_err(|e| e.to_string())?;
        headless_frame(&mut app, handle)
    })();
    root.update(&mut app, |snapshot, _| restore(snapshot));
    let image = result?;
    let mut png = Cursor::new(Vec::new());
    image
        .write_to(&mut png, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(png.into_inner())
}

#[cfg(test)]
mod appearance_tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn mac_uses_system_appearance_without_a_theme_file() {
        assert_eq!(THEME_SOURCE, ThemeSource::System);
        assert_eq!(theme_source(), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_uses_the_theme_file() {
        assert_eq!(THEME_SOURCE, ThemeSource::File);
        assert_eq!(
            theme_source(),
            state_home().map(|p| p.join("omarchy/current/theme/colors.toml"))
        );
    }

    #[test]
    fn appearance_tracks_live_changes_only_for_system_themes() {
        use gpui::WindowAppearance::{Dark, Light, VibrantDark, VibrantLight};
        for (event, expected) in [
            (Light, Appearance::Light),
            (Dark, Appearance::Dark),
            (VibrantLight, Appearance::Light),
            (VibrantDark, Appearance::Dark),
        ] {
            assert_eq!(ThemeSource::System.appearance(event), Some(expected));
            assert_eq!(ThemeSource::File.appearance(event), None);
        }
    }

    #[test]
    fn system_appearance_has_no_file_to_read_or_watch() {
        assert_eq!(ThemeSource::System.path(), None);
    }
}
