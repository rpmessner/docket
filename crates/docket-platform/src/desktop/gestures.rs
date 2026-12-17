use gpui::{
    DispatchPhase, MouseButton, MouseDownEvent, MouseUpEvent, PinchEvent, ScrollEvent, Window,
};
use std::{fmt, io::Write, time::Instant};

fn trace_start() -> Option<Instant> {
    static START: std::sync::OnceLock<Option<Instant>> = std::sync::OnceLock::new();
    *START.get_or_init(|| {
        if !cfg!(target_os = "macos")
            || std::env::var("DOCKET_TRACE_GESTURES").as_deref() != Ok("1")
        {
            return None;
        }
        let now = Instant::now();
        log(now, format_args!("enabled"));
        Some(now)
    })
}

/// Install during paint, before input consumers. Observe GPUI delivery, not
/// inferred gestures: a Navigate down alone cannot identify a trackpad.
pub fn trace_gestures(window: &mut Window) {
    #[cfg(target_os = "macos")]
    observe_swipes(window);
    let Some(start) = trace_start() else {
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

#[cfg(target_os = "macos")]
use objc2_app_kit::{NSEvent, NSEventPhase};

#[cfg(target_os = "macos")]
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

#[cfg(target_os = "macos")]
use super::swipes::record::{Entry, send};
#[cfg(target_os = "macos")]
use std::sync::atomic::AtomicUsize;
#[cfg(any(test, target_os = "macos"))]
use std::sync::atomic::Ordering;

#[cfg(target_os = "macos")]
fn current_event() -> Option<objc2::rc::Retained<NSEvent>> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;
    MainThreadMarker::new().and_then(|mtm| NSApplication::sharedApplication(mtm).currentEvent())
}

// GPUI collapses MayBegin and Began, and omits momentumPhase.
#[cfg(target_os = "macos")]
fn current_scroll() -> Option<objc2::rc::Retained<NSEvent>> {
    current_event().filter(|e| e.r#type() == objc2_app_kit::NSEventType::ScrollWheel)
}

// Capture and bubble are synchronous on the main thread. Only the completion
// escapes dispatch; it keeps its own copy of the sequence number.
#[cfg(target_os = "macos")]
static SEQUENCE: AtomicUsize = AtomicUsize::new(0);

#[cfg(target_os = "macos")]
fn observe_swipes(window: &mut Window) {
    window.on_mouse_event(|e: &MouseDownEvent, dispatch, _, _| {
        if dispatch == DispatchPhase::Capture
            && let MouseButton::Navigate(direction) = e.button
            && let Some(event) = current_event()
            && event.r#type() == objc2_app_kit::NSEventType::Swipe
        {
            let id = SEQUENCE.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
            send(Entry::Start(
                id,
                format!("swipe phase={} {direction:?}", phase(event.phase())),
            ));
        }
    });
    window.on_mouse_event(|e: &ScrollEvent, dispatch, _, _| {
        if dispatch != DispatchPhase::Capture || e.touch_phase != gpui::TouchPhase::Started {
            return;
        }
        let id = SEQUENCE.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
        let event = current_scroll();
        let (x, y) = match e.delta {
            gpui::ScrollDelta::Pixels(d) => (f32::from(d.x), f32::from(d.y)),
            gpui::ScrollDelta::Lines(d) => (d.x, d.y),
        };
        let direct = event.as_ref().map_or('?', |n| phase(n.phase()));
        if y.abs() > x.abs() || (direct == 'P' && x == 0.) {
            return;
        }
        let momentum = event.as_ref().map_or('?', |n| phase(n.momentumPhase()));
        let precise = event.as_ref().is_some_and(|n| n.hasPreciseScrollingDeltas());
        let enabled = NSEvent::isSwipeTrackingFromScrollEventsEnabled();
        let inverted = event.as_ref().is_some_and(|n| n.isDirectionInvertedFromDevice());
        send(Entry::Start(id, format!("scroll phase={direct} momentum={momentum} precise={precise} x={x} y={y} inverted={inverted} enabled={enabled}")));
        send(Entry::Outcome(id, " no-root tracker=no".into()));
    });
}

#[cfg(target_os = "macos")]
fn trace_native(start: Instant, scroll: &ScrollEvent) {
    use gpui::{ScrollDelta, TouchPhase};
    let event = current_scroll();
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

#[cfg(any(test, target_os = "macos"))]
fn history_start(
    enabled: bool,
    precise: bool,
    direct: char,
    momentum: char,
    x: f32,
    y: f32,
) -> Result<(), &'static str> {
    match (enabled, precise, direct, momentum) {
        (false, ..) => Err("disabled"),
        (_, false, ..) => Err("imprecise"),
        (_, _, _, m) if m != '-' => Err("momentum"),
        (_, _, 'B', _) if x.abs() > y.abs() => Ok(()),
        (_, _, 'B', _) => Err("not-horizontal"),
        _ => Err("not-began"),
    }
}

/// GPUI applies built-in horizontal scrolling before custom bubble listeners,
/// but does not stop the scroll from reaching the history listener itself.
pub fn keep_horizontal_scroll(scroll: &ScrollEvent, _: &mut Window, cx: &mut gpui::App) {
    if cfg!(target_os = "macos")
        && let gpui::ScrollDelta::Pixels(delta) = scroll.delta
        && delta.x.abs() > delta.y.abs()
    {
        cx.stop_propagation();
    }
}

/// Called only for scrolls that bubbled past competing content.
#[cfg(not(target_os = "macos"))]
pub fn track_history_swipe(_: &ScrollEvent, _: impl Fn(gpui::NavigationDirection) + 'static) {}

#[cfg(target_os = "macos")]
pub fn track_history_swipe(
    scroll: &ScrollEvent,
    travel: impl Fn(gpui::NavigationDirection) + 'static,
) {
    use objc2::runtime::Bool;
    if scroll.touch_phase != gpui::TouchPhase::Started {
        return;
    }
    if matches!(scroll.delta, gpui::ScrollDelta::Pixels(d) if d.y.abs() > d.x.abs()) {
        return;
    }
    let id = SEQUENCE.load(Ordering::Relaxed);
    let reject = |reason: &str| send(Entry::Outcome(id, format!(" {reason} tracker=no")));
    let gpui::ScrollDelta::Pixels(delta) = scroll.delta else {
        return reject("lines");
    };
    // Diagnostic modes own the stream, including the paired tracker.
    if trace_start().is_some() {
        return reject("trace-mode");
    }
    let Some(event) = current_scroll() else {
        return reject("no-native-scroll");
    };
    if let Err(reason) = history_start(
        NSEvent::isSwipeTrackingFromScrollEventsEnabled(),
        event.hasPreciseScrollingDeltas(),
        phase(event.phase()),
        phase(event.momentumPhase()),
        delta.x.into(),
        delta.y.into(),
    ) {
        return reject(reason);
    }
    let page = page_handler();
    let handler = block2::RcBlock::new(
        move |amount: f64, physical: NSEventPhase, done: Bool, _: std::ptr::NonNull<Bool>| {
            let cancelled = physical == NSEventPhase::Cancelled;
            let direction = page(amount, cancelled, done.as_bool());
            if cancelled || done.as_bool() {
                send(Entry::Outcome(
                    id,
                    format!(
                        " eligible tracker=yes phase={} done={} amount={amount} page={direction:?}",
                        phase(physical),
                        done.as_bool()
                    ),
                ));
            }
            if let Some(direction) = direction {
                travel(direction);
            }
        },
    );
    send(Entry::Outcome(id, " eligible tracker=yes pending".into()));
    event.trackSwipeEventWithOptions_dampenAmountThresholdMin_max_usingHandler(
        objc2_app_kit::NSEventSwipeTrackingOptions::empty(),
        -1.0,
        1.0,
        &handler,
    );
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

#[cfg(any(test, target_os = "macos"))]
fn page_handler() -> impl Fn(f64, bool, bool) -> Option<gpui::NavigationDirection> {
    use gpui::NavigationDirection::{Back, Forward};
    use std::sync::atomic::AtomicBool;
    // One latch per AppKit block. Cancellation can precede animation completion.
    let finished = AtomicBool::new(false);
    move |amount, cancelled, done| {
        if cancelled {
            finished.store(true, Ordering::Relaxed);
        }
        if !done || finished.swap(true, Ordering::Relaxed) {
            return None;
        }
        match amount {
            // AppKit already applied the user's scroll direction preference.
            1.0 => Some(Back),
            -1.0 => Some(Forward),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{probe_start, progress};
    use gpui::NavigationDirection::{Back, Forward};

    #[test]
    fn completed_page_travels_once_in_webkit_ltr_direction() {
        // WebKit ViewGestureControllerMac.mm: trackSwipeGesture gives Back
        // [0, +1] and Forward [-1, 0] (isPhysicallySwipingLeft in LTR).
        for (amount, direction) in [(1., Back), (-1., Forward)] {
            let tracker = super::page_handler();
            assert_eq!(tracker(amount, false, false), None);
            assert_eq!(tracker(amount, false, true), Some(direction));
            assert_eq!(tracker(amount, false, true), None);
        }
    }

    #[test]
    fn no_travel_without_a_page_or_after_cancellation() {
        for samples in [
            vec![],
            vec![(-1., false, false)],
            vec![(-1., false, false), (0., false, true)],
            vec![(0.9, false, true)],
            vec![(1., true, true)],
            vec![(0.5, true, false), (1., false, true)],
        ] {
            let tracker = super::page_handler();
            let pages: Vec<_> = samples
                .into_iter()
                .filter_map(|(amount, cancelled, done)| tracker(amount, cancelled, done))
                .collect();
            assert_eq!(pages, []);
        }
    }

    #[test]
    fn history_requires_enabled_precise_horizontal_direct_begin() {
        use super::history_start;
        for x in [-1., 1.] {
            assert_eq!(history_start(true, true, 'B', '-', x, 0.5), Ok(()));
        }
        assert_eq!(
            history_start(false, true, 'B', '-', 1., 0.),
            Err("disabled")
        );
        assert_eq!(
            history_start(true, false, 'B', '-', 1., 0.),
            Err("imprecise")
        );
        assert_eq!(history_start(true, true, 'B', 'C', 1., 0.), Err("momentum"));
        for phase in "PCSEX-?".chars() {
            assert_eq!(
                history_start(true, true, phase, '-', 1., 0.),
                Err("not-began")
            );
        }
        for (x, y) in [(0., 0.), (1., -2.), (-1., 1.)] {
            assert_eq!(
                history_start(true, true, 'B', '-', x, y),
                Err("not-horizontal")
            );
        }
    }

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
