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
        .and_then(|mtm| NSApplication::sharedApplication(mtm).currentEvent())
        .filter(|e| e.r#type() == NSEventType::ScrollWheel);
    let (direct, momentum, inverted) = event.as_ref().map_or(('?', '?', '?'), |event| {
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
    let enabled = NSEvent::isSwipeTrackingFromScrollEventsEnabled();
    log(
        start,
        format_args!(
            "native {direct}{touch}{momentum} {} {} {} {inverted}",
            f32::from(delta.x),
            f32::from(delta.y),
            u8::from(enabled),
        ),
    );
    if let Some(event) = event
        && probe_start(
            std::env::var("DOCKET_TRACE_PAIR").as_deref() == Ok("1"),
            enabled,
            event.hasPreciseScrollingDeltas(),
            direct,
            momentum,
        )
    {
        use objc2::runtime::Bool;
        use std::sync::atomic::{AtomicUsize, Ordering};

        // Callbacks can outlive dispatch and overlap another begin. Never capture GPUI state.
        static NEXT: AtomicUsize = AtomicUsize::new(1);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        log(start, format_args!("track {id}"));
        let handler = block2::RcBlock::new(
            move |amount: f64, physical: NSEventPhase, done: Bool, _: std::ptr::NonNull<Bool>| {
                let sample = progress(id, phase(physical), amount, done.as_bool());
                log(start, format_args!("{sample}"));
            },
        );
        event.trackSwipeEventWithOptions_dampenAmountThresholdMin_max_usingHandler(
            objc2_app_kit::NSEventSwipeTrackingOptions::empty(),
            -1.0,
            1.0,
            &handler,
        );
    }
}

#[cfg(any(test, target_os = "macos"))]
fn probe_start(mode: bool, enabled: bool, precise: bool, direct: char, momentum: char) -> bool {
    mode && enabled && precise && direct == 'B' && momentum == '-'
}

fn log(start: Instant, event: fmt::Arguments<'_>) {
    let ms = start.elapsed().as_millis();
    drop(writeln!(
        std::io::stderr(),
        "docket gesture: {event} +{ms}ms"
    ));
}

#[cfg(any(test, target_os = "macos"))]
fn progress(id: usize, phase: char, amount: f64, done: bool) -> impl fmt::Display {
    fmt::from_fn(move |f| write!(f, "progress {id} {phase} {amount} {}", u8::from(done)))
}

#[cfg(test)]
mod tests {
    use super::{probe_start, progress};

    #[test]
    fn records_physical_end_separately_from_tracker_completion() {
        assert_eq!(
            progress(2, 'X', -0.1, false).to_string(),
            "progress 2 X -0.1 0"
        );
        assert_eq!(progress(2, '-', 0.0, true).to_string(), "progress 2 - 0 1");
    }

    #[test]
    fn tracker_only_starts_on_enabled_direct_begins_in_pair_mode() {
        assert!(probe_start(true, true, true, 'B', '-'));
        assert!(!probe_start(false, true, true, 'B', '-'));
        assert!(!probe_start(true, false, true, 'B', '-'));
        assert!(!probe_start(true, true, false, 'B', '-'));
        assert!(!probe_start(true, true, true, 'B', 'E'));
        for phase in "PCSEX-?".chars() {
            assert!(!probe_start(true, true, true, phase, '-'));
        }
    }
}
