use gpui::{
    DispatchPhase, MouseButton, MouseDownEvent, MouseUpEvent, PinchEvent, ScrollEvent, Window,
};
use std::{fmt, io::Write, time::Instant};

/// Install during paint, before input consumers. Observe GPUI delivery, not
/// inferred gestures: a Navigate down alone cannot identify a trackpad.
pub fn trace_gestures(window: &mut Window) {
    static START: std::sync::OnceLock<Option<Instant>> = std::sync::OnceLock::new();
    let Some(start) = *START.get_or_init(|| {
        if !cfg!(target_os = "macos")
            || std::env::var("DOCKET_TRACE_GESTURES").as_deref() != Ok("1")
        {
            return None;
        }
        let now = Instant::now();
        log(now, format_args!("enabled"));
        Some(now)
    }) else {
        return;
    };
    window.on_mouse_event(move |e: &MouseDownEvent, phase, _, _| {
        if phase == DispatchPhase::Capture
            && let MouseButton::Navigate(direction) = e.button
        {
            log(start, format_args!("down {direction:?} {:?}", e.position));
        }
    });
    window.on_mouse_event(move |e: &MouseUpEvent, phase, _, _| {
        if phase == DispatchPhase::Capture
            && let MouseButton::Navigate(direction) = e.button
        {
            log(start, format_args!("up {direction:?} {:?}", e.position));
        }
    });
    window.on_mouse_event(move |e: &ScrollEvent, phase, _, _| {
        if phase == DispatchPhase::Capture {
            log(
                start,
                format_args!("scroll {:?} {:?} {:?}", e.touch_phase, e.delta, e.position),
            );
        }
    });
    window.on_mouse_event(move |e: &PinchEvent, phase, _, _| {
        if phase == DispatchPhase::Capture {
            log(
                start,
                format_args!("pinch {:?} {} {:?}", e.phase, e.delta, e.position),
            );
        }
    });
}

fn log(start: Instant, event: fmt::Arguments<'_>) {
    let ms = start.elapsed().as_millis();
    drop(writeln!(
        std::io::stderr(),
        "docket gesture: {event} +{ms}ms"
    ));
}
