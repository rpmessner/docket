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
            #[cfg(target_os = "macos")]
            trace_native(start, e);
        } else {
            log(start, format_args!("bubble"));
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

// GPUI collapses MayBegin and Began, and omits momentumPhase. Probe whether
// the original scroll is still available during synchronous window dispatch.
#[cfg(target_os = "macos")]
fn trace_native(start: Instant, scroll: &ScrollEvent) {
    use gpui::{ScrollDelta, TouchPhase};
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSEvent, NSEventPhase, NSEventType};

    fn phase(value: NSEventPhase) -> char {
        match value {
            NSEventPhase::None => '-',
            NSEventPhase::MayBegin => 'P',
            NSEventPhase::Began => 'B',
            NSEventPhase::Stationary => 'S',
            NSEventPhase::Changed => 'C',
            NSEventPhase::Ended => 'E',
            NSEventPhase::Cancelled => 'X',
            _ => '?',
        }
    }

    let event = MainThreadMarker::new()
        .and_then(|mtm| NSApplication::sharedApplication(mtm).currentEvent());
    let (direct, momentum, inverted) = event
        .filter(|e| e.r#type() == NSEventType::ScrollWheel)
        .map_or(('?', '?', '?'), |event| {
            (
                phase(event.phase()),
                phase(event.momentumPhase()),
                if event.isDirectionInvertedFromDevice() {
                    '1'
                } else {
                    '0'
                },
            )
        });
    let ScrollDelta::Pixels(delta) = scroll.delta else {
        log(start, format_args!("native lines"));
        return;
    };
    let touch = match scroll.touch_phase {
        TouchPhase::Started => 'S',
        TouchPhase::Moved => 'M',
        TouchPhase::Ended => 'E',
        TouchPhase::Cancelled => 'X',
    };
    log(
        start,
        format_args!(
            "native {direct}{touch}{momentum} {} {} {} {inverted}",
            f32::from(delta.x),
            f32::from(delta.y),
            u8::from(NSEvent::isSwipeTrackingFromScrollEventsEnabled()),
        ),
    );
}

fn log(start: Instant, event: fmt::Arguments<'_>) {
    let ms = start.elapsed().as_millis();
    drop(writeln!(
        std::io::stderr(),
        "docket gesture: {event} +{ms}ms"
    ));
}
