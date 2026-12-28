docket-n0r.9 review r3: pass. Banners, status and setup button now match option A; behaviour unchanged from r2; gate passed at 26950ab0.

docket-n0r.9 review r4 (merge round): pass. Both sides kept; Install added to sync with a reproduced-then-passing test (an_install_change_survives_another_machines_review_change). Captures unchanged from r3. Gate blocked only by RUSTSEC-2026-0724; rerun after docket-geg merges.
docket-n0r.9 review r6: pass. Merge keeps settings history beside sync badges and banners; both resolve forms kept; captures byte-identical to r4 at 02e88714/853f6ba1; gate passed.
docket-n0r.9 review r7: pass. Merge with #642 keeps the Install row (both states) beside sync badges; Install tests pass; recaptures byte-identical to r6; gate at c389798f.
docket-n0r.9 review r8: pass. Merge with #632 keeps ticket rules and sync; settings screen unchanged; focused tests, clippy, verify-merge pass at 19f991ba.
Round 8 (merge after #632) was sent to a fresh builder (t1067) with a scratch brief; its result is report-r8.md.
docket-n0r.9 recapture: all 11 pictures byte-identical at d2546518/4b4ff26a.
docket-n0r.9 review r10: pass. Merge with #647 keeps warning_banner and picker_fill; all picture differences are #647's control restyle (rail, footer, button edges), the same on base and head; sync additions unchanged.
docket-n0r.9 review r11: pass. Merge with #654 keeps custom steps and sync; adds the install command to the sync field list with a regression test (a concurrent review-setting edit could drop it). Picture differences are #654's new step row.
