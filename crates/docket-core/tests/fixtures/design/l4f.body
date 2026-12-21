## Summary

Tickets: docket-l4f

Design: docket-l4f docket-q-5de2de40d013db4f 15bfd4a6c94dfa7252411d36ef9a1174e47b3a19820cad358939543792d7a3bf Marks everywhere

Visual change: docket-l4f/rest-658: narrow, seven projects: each shortcut button and the picker button start with the coloured letter mark.

Visual change: docket-l4f/rest-1198: the same, wide.

Visual change: docket-l4f/overflow-658: narrow, when shortcuts do not all fit: one marked shortcut and "+3 more need you" (two unmarked shortcuts fitted before).

Visual change: docket-l4f/overflow-1198: wide, when shortcuts do not all fit: three marked shortcuts and "+2 more need you" (four and "+1" before).

Visual change: docket-l4f/menu-658: narrow, project menu open: every project row starts with its mark; "All projects" has none.

Visual change: docket-l4f/menu-1198: the same, wide.

Every project name in the top bar and the project menu now carries the coloured letter mark, however many projects there are. This builds your pick, "Marks everywhere".

```diff
 top bar, more than five projects
-  shortcut buttons: name and count
-  picker button:    name and arrow
-  menu rows:        name and count
+  shortcut buttons: mark, name and count
+  picker button:    mark, name and arrow
+  menu rows:        mark, name and count
   "All projects" and the parked "Projects" fallback: no mark (unchanged)
 top bar, five or fewer projects
   project buttons: mark and name (unchanged)
-  picker button:   name and arrow
+  picker button:   mark, name and arrow
+ when the bar is tight, the picker's name shortens (to a mark, a few letters and the arrow) before any project button scrolls away
```

Which projects get a shortcut, their order, counts and what a click does are unchanged.

## Try it

After this is installed, look at the top bar: each project shortcut and the current project's picker button start with a coloured initial. Open the picker: every project row has the same mark, and "All projects" has none.

## Evidence

Captured: b6527d180fd1ad76ffb6688e7f2aba1f57caf905 1ed191b892de002d36e759de8c1a5251470b850e

Offscreen renders of the real window code with seven made-up projects, two pinned, three with counts; cropped to the top bar, and to the menu where it is open.

| Change | Before | After |
| --- | --- | --- |
| docket-l4f/rest-658 | ![before](https://github.com/rpmessner/docket/blob/b69622d474272636e4b32bc98d75671475ee79f5/docket-l4f/rest-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b69622d474272636e4b32bc98d75671475ee79f5/docket-l4f/rest-658/built-after.png?raw=true) |
| docket-l4f/rest-1198 | ![before](https://github.com/rpmessner/docket/blob/b69622d474272636e4b32bc98d75671475ee79f5/docket-l4f/rest-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b69622d474272636e4b32bc98d75671475ee79f5/docket-l4f/rest-1198/built-after.png?raw=true) |
| docket-l4f/overflow-658 | ![before](https://github.com/rpmessner/docket/blob/b69622d474272636e4b32bc98d75671475ee79f5/docket-l4f/overflow-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b69622d474272636e4b32bc98d75671475ee79f5/docket-l4f/overflow-658/built-after.png?raw=true) |
| docket-l4f/overflow-1198 | ![before](https://github.com/rpmessner/docket/blob/b69622d474272636e4b32bc98d75671475ee79f5/docket-l4f/overflow-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b69622d474272636e4b32bc98d75671475ee79f5/docket-l4f/overflow-1198/built-after.png?raw=true) |
| docket-l4f/menu-658 | ![before](https://github.com/rpmessner/docket/blob/b69622d474272636e4b32bc98d75671475ee79f5/docket-l4f/menu-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b69622d474272636e4b32bc98d75671475ee79f5/docket-l4f/menu-658/built-after.png?raw=true) |
| docket-l4f/menu-1198 | ![before](https://github.com/rpmessner/docket/blob/b69622d474272636e4b32bc98d75671475ee79f5/docket-l4f/menu-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b69622d474272636e4b32bc98d75671475ee79f5/docket-l4f/menu-1198/built-after.png?raw=true) |

- The six after pictures match the lower panels of the pictures you picked pixel for pixel (0 differing pixels each).
- Tests check the mark's position on shortcuts, the picker button in both layouts and all seven menu rows, that "All projects" and "Projects" have none, that long names still shorten, and that the picker shortens before a project button scrolls.
- `scripts/gate.sh` exited 0.

**What it costs:** each mark takes 27 px. In the pictures with short names the same three shortcuts fit before and after. With long project names fewer fit: one instead of two at the narrow width and three instead of four at the wide one in the overflow pictures, and in one test fixture with longer names one instead of three at the narrow width. The rest stay reachable through "+N more need you". With five or fewer projects and three machines, project buttons start to scroll 5 px sooner (below 658 instead of below 653).

**Not verified:** not tried in your real window with your project names.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

The top bar's project shortcuts, picker button and project menu.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
