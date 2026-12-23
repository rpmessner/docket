# Review: docket-w5n (Mac List row menu closes itself)

Coordinator t5cg, 2026-12-22. Report: `report-r2.md`, head `a88634b741dfca14bad0c4f24f7d329915079d69`.

Accepted. A sub-pixel precise scroll no longer dismisses a popup; 1 px or more, or a line wheel, still does. Reproduced red at the window-event seam, then green; 49 menu tests pass; the gate passes. Two files. The owner checks a real trackpad on the Mac after install (step to file after merge).
