/// The main-thread Dock badge setter, if the platform supports it. Zero clears the badge.
pub const DOCK_BADGE: Option<fn(usize)> = {
    #[cfg(target_os = "macos")]
    {
        Some(set_dock_badge)
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
};

#[cfg(any(target_os = "macos", test))]
fn label(count: usize) -> Option<String> {
    match count {
        0 => None,
        1..=99 => Some(count.to_string()),
        _ => Some("99+".into()),
    }
}

#[cfg(target_os = "macos")]
fn set_dock_badge(count: usize) {
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;
    use objc2_foundation::NSString;

    let Some(main) = MainThreadMarker::new() else {
        return;
    };
    let badge = label(count).as_deref().map(NSString::from_str);
    let tile = NSApplication::sharedApplication(main).dockTile();
    tile.setBadgeLabel(badge.as_deref());
    tile.display();
}

#[cfg(test)]
mod tests {
    use super::label;

    #[test]
    fn dock_badge_clears_at_zero_and_caps_at_99_plus() {
        assert_eq!(label(0), None);
        assert_eq!(label(1).as_deref(), Some("1"));
        assert_eq!(label(99).as_deref(), Some("99"));
        assert_eq!(label(100).as_deref(), Some("99+"));
        assert_eq!(label(usize::MAX).as_deref(), Some("99+"));
    }
}
