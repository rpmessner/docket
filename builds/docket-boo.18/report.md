Design only. Recommend **B**, the right-aligned tooltip inside its own lane. Main already paints the tooltip on top; its left anchor and width make it cover part of “Finishing up.” A lifts the bubble clear of the heading but still crosses the lane border.

[Design and six comparison pictures](design.md). To compare, open [main](design/before-narrow.png) and [B](design/B-narrow.png) and look above the first Building card’s copy icon. Both normal release builds ran in private Sway with fictional Harbor data. OCR and pixel checks confirmed the label, hover exit, and unchanged neighboring lane in B at both sizes. No scratch windows remain.

Throwaway commit `f57b30b2` on `proto/docket-boo.18-tooltip`; do not merge it. To rerun the captures in the local scratch fixture, run `python3 /var/tmp/docket-boo18-private/capture.py B narrow 264 224` (use `A` or `before` for the other variants). In the build, still check keyboard focus, clipboard feedback, scrolling and layout breakpoints.
