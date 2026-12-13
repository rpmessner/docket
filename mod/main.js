// PROTOTYPE, throwaway. Question: what should docket's views look like inside Herdr?
// Three screens (Dashboard, Graph, Task) and two graph variants (Edges, Waves), switched from the bottom bar.
// Data: graph.py over ~/dev/dotfiles tickets, a stand-in for `docket graph --json`. Nothing is written.
import { View, div, PathBuilder } from "gpui-kit";
import { v_flex, h_flex, TextView, InputState, Input } from "gpui-base";
import { exec, theme, checking, props as modProps } from "herdr";

const NW = 210, NH = 46, GY = 22, PAD = 24, TRACK = 9, HEAD = 7;

// Right-angle route through points, corners rounded by r.
function rounded(points, width, r = 8) {
  const pts = points.filter((p, i) => i === 0 || p[0] !== points[i - 1][0] || p[1] !== points[i - 1][1]);
  let b = PathBuilder.stroke(width).move_to(pts[0][0], pts[0][1]);
  for (let i = 1; i < pts.length - 1; i++) {
    const [ax, ay] = pts[i - 1], [cx, cy] = pts[i], [nx, ny] = pts[i + 1];
    const d1 = Math.hypot(cx - ax, cy - ay), d2 = Math.hypot(nx - cx, ny - cy), k = Math.min(r, d1 / 2, d2 / 2);
    if (k < 1) { b = b.line_to(cx, cy); continue; }
    b = b.line_to(cx - (cx - ax) / d1 * k, cy - (cy - ay) / d1 * k).curve_to(cx + (nx - cx) / d2 * k, cy + (ny - cy) / d2 * k, cx, cy);
  }
  const last = pts[pts.length - 1];
  return b.line_to(last[0], last[1]).build();
}
const SAMPLE = { repos: ["sample"], roots: {}, epics: [{ repo: "sample", id: "x-1", title: "Sample epic", status: "open", edges: [["x-1.1", "x-1.2"]], nodes: [
  { id: "x-1.1", title: "First", type: "task", state: "building", status: "in_progress", layer: 0, row: 0, priority: 2, labels: [], created: "", closed: null, close_reason: null, blocked_by: [], body: "", docs: [], unblocks: 1 },
  { id: "x-1.2", title: "Second", type: "task", state: "blocked", status: "open", layer: 1, row: 0, priority: 2, labels: [], created: "", closed: null, close_reason: null, blocked_by: ["x-1.1"], body: "", docs: [], unblocks: 0 }] }] };

export default class DocketProto extends View {
  init(given, cx) {
    const props = { ...(given ?? {}), ...(modProps() ?? {}) };
    this.data = SAMPLE; this.repo = props?.repo ?? "dotfiles"; this.screen = props?.screen ?? "dashboard"; this.variant = props?.variant ?? "edges"; this.epic = props?.epic ?? 0; this.sel = props?.sel ?? null; this.error = null;
    this.drawer = !!props?.drawer; this.doc = props?.doc ?? null; this.docText = {}; this.picks = {}; this.writing = props?.writing ?? null; this.inputs = {};
    if (this.writing) this.inputFor(this.writing);
    if (this.doc && !checking()) { const d = this.doc; this.doc = null; this.pendingDoc = d; }
    if (checking()) return;
    this.load(cx);
    cx.timer.every(5000, (cx) => this.load(cx));
  }

  load(cx) {
    cx.spawn(async (cx) => {
      const r = await exec("sh", ["-c", 'python3 -I "$HOME/.config/herdr-app/mods/docket-proto/graph.py" "$HOME/dev/dotfiles" "$HOME/dev/utils/skills"']);
      if (r.code !== 0) { this.error = r.stderr.slice(0, 300); cx.notify(); return; }
      const next = r.stdout;
      if (next === this.raw) return;
      this.raw = next; this.data = JSON.parse(next); this.error = null; cx.notify();
      if (this.pendingDoc) { const d = this.pendingDoc; this.pendingDoc = null; this.openDoc(d, cx); }
    });
  }

  color(t, state) {
    return { building: t.working, ready: t.ansi2, blocked: t.blocked, closed: t.dim }[state] ?? t.muted;
  }

  shown() { const e = this.data.epics.filter((x) => x.repo === this.repo); return e.length ? e : this.data.epics; }

  pick(id, cx, screen) { this.sel = id; this.drawer = true; this.doc = null; if (screen) this.screen = screen; cx.notify(); }

  // Evidence documents are read from the repo on demand and shown in the drawer.
  openDoc(path, cx, root) {
    path = path.startsWith("/") ? path : `${root ?? this.data.roots?.dotfiles ?? ""}/${path}`;
    this.doc = path; this.drawer = true; cx.notify();
    if (this.docText[path] !== undefined) return;
    cx.spawn(async (cx) => {
      const r = await exec("cat", [path]);
      this.docText[path] = r.code === 0 ? r.stdout : `Could not read ${path}. Check the file exists.`; cx.notify();
    });
  }

  showInGraph(id, cx) {
    const hit = this.data.epics.find((e) => e.id === id || e.nodes.some((n) => n.id === id));
    if (hit) this.repo = hit.repo;
    const i = hit ? this.shown().indexOf(hit) : -1;
    if (i >= 0) { this.epic = i; this.screen = "graph"; this.sel = id; this.drawer = false; cx.notify(); }
  }

  button(t, id, label, on, fn) {
    return div().id(id).px(10).py(4).rounded(6).cursor_pointer().text_size(12)
      .bg(on ? t.selected : t.raised).text_color(on ? t.foreground : t.muted)
      .hover((s) => s.bg(t.hover)).on_click((_e, cx) => { fn(); cx.notify(); }).child(label);
  }

  bar(t, nodes, width) {
    const n = Math.max(1, nodes.length), seg = (st) => nodes.filter((x) => x.state === st).length;
    return h_flex().w(width).h(8).rounded(4).overflow_hidden().bg(t.border).children(
      ["closed", "building", "ready", "blocked"].map((st) => div().h(8).w(Math.round(width * seg(st) / n)).bg(this.color(t, st))));
  }

  node(t, n, x, y, focusSet) {
    const c = this.color(t, n.state), on = this.sel === n.id, faded = focusSet && !focusSet.has(n.id);
    return v_flex().id(`n-${n.id}`).absolute().left(x).top(y).w(NW).h(NH).px(8).py(4).rounded(6).cursor_pointer()
      .bg(on ? t.selected : t.surface).border(1).border_color(on ? t.accent : c).opacity(faded ? 0.35 : 1)
      .hover((s) => s.bg(t.hover)).on_click((_e, cx) => this.pick(n.id, cx))
      .child(h_flex().gap(6).items_center()
        .child(div().w(8).h(8).rounded(4).flex_none().bg(c).when(n.state === "building", (el) => el.loop("opacity", { from: 0.35, to: 1, period: 1100 })))
        .child(div().text_size(11).text_color(t.dim).child(n.id))
        .when(this.questionsFor(n.id).length > 0, (el) => el.child(div().px(5).rounded(4).text_size(10).bg(t.blocked).text_color(t.background).child("question")))
        .child(div().flex_1())
        .when(n.unblocks > 0 && n.state !== "closed", (el) => el.child(div().text_size(11).text_color(t.muted).child(`unblocks ${n.unblocks}`))))
      .child(div().text_size(12).truncate().text_color(n.state === "closed" ? t.muted : t.foreground).child(n.title));
  }

  graph(t, epic) {
    const byId = Object.fromEntries(epic.nodes.map((n) => [n.id, n]));
    const layers = Math.max(...epic.nodes.map((n) => n.layer)) + 1;
    const rows = Math.max(...epic.nodes.map((n) => n.row), ...epic.edges.flatMap((e) => e[2] ?? [])) + 1;
    // Each edge is a chain of hops, one per gutter. Hops ending on the same slot share one track; no other hops do.
    const gutters = Array.from({ length: layers }, () => new Map());
    const plans = this.variant === "edges" ? epic.edges.map(([a, b, via]) => {
      const A = byId[a], B = byId[b], stops = [A.row, ...(via ?? []), B.row];
      stops.forEach((r, i) => { if (i && r !== stops[i - 1]) { const g = gutters[A.layer + i - 1]; if (!g.has(r)) g.set(r, []); g.get(r).push(stops[i - 1]); } });
      return { a, b, A, B, stops };
    }) : [];
    // Track order (left to right): hops going down, lowest destination first; then hops going up, highest first.
    const track = gutters.map((m) => {
      const info = [...m.entries()].map(([dest, src]) => ({ dest, down: src.reduce((x, y) => x + y, 0) / src.length < dest }));
      info.sort((x, y) => (x.down !== y.down ? (x.down ? -1 : 1) : x.down ? y.dest - x.dest : x.dest - y.dest));
      return new Map(info.map((x, i) => [x.dest, i]));
    });
    const GX = Math.max(64, 16 + HEAD + 14 + Math.max(0, ...gutters.map((m) => m.size)) * TRACK);
    const pos = {}, cy = (row) => PAD + 22 + row * (NH + GY) + NH / 2;
    for (const n of epic.nodes) pos[n.id] = { x: PAD + n.layer * (NW + GX), y: PAD + 22 + n.row * (NH + GY) };
    const W = PAD * 2 + layers * (NW + GX), H = PAD * 2 + 22 + rows * (NH + GY);
    const near = this.sel && pos[this.sel] ? new Set([this.sel, ...epic.edges.filter((e) => e[0] === this.sel || e[1] === this.sel).flatMap((e) => [e[0], e[1]])]) : null;
    const layer = (el, faded) => el.absolute().left(0).top(0).w(W).h(H).opacity(faded ? 0.2 : 1);
    const edges = plans.map(({ a, b, A, stops }) => {
      const hot = near && (a === this.sel || b === this.sel), pts = [[pos[a].x + NW, cy(stops[0])]];
      for (let i = 1; i < stops.length; i++) if (stops[i] !== stops[i - 1]) {
        const g = A.layer + i - 1, x = PAD + g * (NW + GX) + NW + 14 + track[g].get(stops[i]) * TRACK;
        pts.push([x, cy(stops[i - 1])], [x, cy(stops[i])]);
      }
      pts.push([pos[b].x - HEAD, cy(stops[stops.length - 1])]);
      return layer(window.paint_path(rounded(pts, hot ? 2.5 : 1.5), hot ? t.accent : A.state === "closed" ? t.muted : t.blocked), near && !hot);
    });
    // One arrowhead per ticket that has incoming edges, pointing into it.
    const arrows = [...new Set(plans.map((e) => e.b))].map((b) => {
      const q = pos[b], y = q.y + NH / 2, hot = near && near.has(b) && (b === this.sel || plans.some((e) => e.b === b && e.a === this.sel));
      const open = plans.some((e) => e.b === b && e.A.state !== "closed");
      const head = PathBuilder.fill().move_to(q.x - HEAD - 2, y - 5).line_to(q.x - 1, y).line_to(q.x - HEAD - 2, y + 5).close().build();
      return layer(window.paint_path(head, hot ? t.accent : open ? t.blocked : t.muted), near && !hot);
    });
    const heads = Array.from({ length: layers }, (_, l) => div().absolute().left(PAD + l * (NW + GX)).top(PAD - 4).text_size(11).text_color(t.dim)
      .child(this.variant === "waves" ? (l === 0 ? "Wave 0 · can run now" : `Wave ${l} · after wave ${l - 1}`) : `Layer ${l}`));
    return div().id("graph-scroll").size_full().overflow_x_scrollbar().child(
      div().id("graph-y").h_full().overflow_y_scroll().child(
        div().relative().w(W).h(H).children([...edges, ...arrows, ...heads, ...epic.nodes.map((n) => this.node(t, n, pos[n.id].x, pos[n.id].y, near))])));
  }

  dashboard(t) {
    const shown = this.shown(), all = shown.flatMap((e) => e.nodes.map((n) => ({ ...n, epic: e.title })));
    const col = (title, list, empty) => v_flex().flex_1().min_w(0).gap(6)
      .child(div().text_size(11).text_color(t.dim).child(`${title} (${list.length})`))
      .children(list.length ? list.slice(0, 12).map((n) => v_flex().id(`d-${title}-${n.id}`).p(8).rounded(6).bg(t.surface).border(1).border_color(this.color(t, n.state)).cursor_pointer()
        .hover((s) => s.bg(t.hover)).on_click((_e, cx) => this.pick(n.id, cx))
        .child(div().text_size(12).truncate().child(n.title))
        .child(div().text_size(11).text_color(t.muted).truncate().child(`${n.id} · ${n.epic}${n.unblocks ? ` · unblocks ${n.unblocks}` : ""}`)))
        : [div().text_size(12).text_color(t.muted).child(empty)]);
    const ready = all.filter((n) => n.state === "ready").sort((a, b) => b.unblocks - a.unblocks || a.priority - b.priority);
    return v_flex().size_full().p(PAD).gap(18).overflow_y_scroll().id("dash")
      .child(v_flex().gap(8).children(shown.map((e, i) => h_flex().id(`e-${e.id}`).gap(12).items_center().cursor_pointer()
        .on_click((_e, cx) => { this.epic = i; this.screen = "graph"; cx.notify(); })
        .child(div().w(360).text_size(13).truncate().child(e.title))
        .child(this.bar(t, e.nodes, 260))
        .child(div().text_size(11).text_color(t.muted).child(`${e.nodes.filter((n) => n.state === "closed").length}/${e.nodes.length} done`)))))
      .child(h_flex().gap(16).items_start()
        .child(col("Building now", all.filter((n) => n.state === "building"), "Nothing is building."))
        .child(col("Ready next", ready, "Nothing is ready."))
        .child(col("Blocked", all.filter((n) => n.state === "blocked"), "Nothing is blocked.")));
  }

  find(id) {
    for (const e of this.data.epics) { if (e.id === id) return { id, title: e.title, epic: true, state: e.status }; const n = e.nodes.find((x) => x.id === id); if (n) return n; }
    return null;
  }

  // Interim delivery: answer.py records the answer in questions.json and sends it to the asking session with hc send.
  answer(q, kind, text, cx) {
    q.answer = kind === "reopen" ? null : { kind, text, at: "just now" }; this.writing = null; delete this.picks[q.id]; cx.notify();
    cx.spawn(async (cx) => {
      const r = await exec("sh", ["-c", 'python3 -I "$HOME/.config/herdr-app/mods/docket-proto/answer.py" "$@"', "sh", q.id, kind, text]);
      if (r.code !== 0) { this.error = `The answer was not saved or sent: ${r.stderr.slice(0, 200)}`; cx.notify(); }
      this.load(cx);
    });
  }
  inputFor(q) { return (this.inputs[q.id ?? q] ??= InputState.new({ placeholder: "Type your answer, then press Send" })); }
  open(q) { return !q.answer || q.answer.kind === "later"; }

  actions(t, q) {
    const a = q.answer;
    const btn = (id, label, primary, fn, off) => div().id(id).px(12).py(6).rounded(6).text_size(12)
      .bg(primary ? t.solid : t.raised).text_color(primary ? t.solid_foreground : t.foreground).opacity(off ? 0.4 : 1)
      .when(!off, (el) => el.cursor_pointer().hover((s) => s.opacity(0.85)).on_click((_e, cx) => fn(cx))).child(label);
    if (a) return v_flex().gap(6).p(10).rounded(6).bg(t.raised)
      .child(h_flex().gap(8).items_center()
        .child(div().text_size(12).text_color(a.kind === "later" ? t.muted : t.done).child(a.kind === "evidence" ? "You asked for more evidence" : a.kind === "later" ? "Set aside for later" : "Answered"))
        .child(div().text_size(11).text_color(t.dim).child(a.via === "chat" ? "in chat" : a.kind === "later" ? "not sent" : `sent to ${q.from}`))
        .child(div().flex_1())
        .child(btn(`re-${q.id}`, a.kind === "later" ? "Answer now" : "Change answer", false, (cx) => this.answer(q, "reopen", "", cx))))
      .child(div().text_size(13).child(a.text));
    if (this.writing === q.id && this.inputs[q.id]) {
      const input = this.inputs[q.id];
      return v_flex().gap(8)
        .child(div().id(`in-${q.id}`).h(34).px(10).flex().items_center().rounded(6).border(1).border_color(t.accent).bg(t.background).child(Input.new(input)))
        .child(h_flex().gap(8)
          .child(btn(`send-${q.id}`, "Send answer", true, (cx) => { const v = input.value().trim(); if (v) { input.set_value(""); this.answer(q, "own", v, cx); } }))
          .child(btn(`cancel-${q.id}`, "Cancel", false, (cx) => { this.writing = null; cx.notify(); })));
    }
    const rest = [
      btn(`own-${q.id}`, "Answer differently", false, (cx) => { this.inputFor(q).focus(); this.writing = q.id; cx.notify(); }),
      btn(`more-${q.id}`, "Ask for more evidence", false, (cx) => this.answer(q, "evidence", "Show me more evidence before I decide.", cx)),
      btn(`later-${q.id}`, "Not now", false, (cx) => this.answer(q, "later", "Not deciding this yet.", cx))];
    if (q.kind === "choice" || q.kind === "multi") {
      const multi = q.kind === "multi", picked = this.picks[q.id] ?? [];
      const toggle = (o, cx) => { this.picks[q.id] = multi ? (picked.includes(o) ? picked.filter((x) => x !== o) : [...picked, o]) : [o]; cx.notify(); };
      return v_flex().gap(8)
        .child(div().text_size(11).text_color(t.dim).child(multi ? "Pick any that apply" : "Pick one"))
        .child(v_flex().gap(2).children(q.options.map((o, i) => { const on = picked.includes(o);
          return h_flex().id(`opt-${q.id}-${i}`).gap(10).px(8).py(6).rounded(6).items_center().cursor_pointer().hover((s) => s.bg(t.hover)).on_click((_e, cx) => toggle(o, cx))
            .child(div().w(14).h(14).flex_none().rounded(multi ? 3 : 7).border(1).border_color(on ? t.accent : t.input).bg(on ? t.accent : t.background))
            .child(div().flex_1().text_size(13).child(o)); })))
        .child(h_flex().gap(8).flex_wrap().child(btn(`pick-${q.id}`, picked.length ? "Send answer" : "Pick an option to send", true, (cx) => this.answer(q, "pick", picked.join("; "), cx), !picked.length)).children(rest));
    }
    if (q.kind === "text") return h_flex().gap(8).flex_wrap().children([btn(`own1-${q.id}`, "Write an answer", true, (cx) => { this.inputFor(q).focus(); this.writing = q.id; cx.notify(); }), ...rest.slice(1)]);
    return h_flex().gap(8).flex_wrap().child(btn(`acc-${q.id}`, "Accept recommendation", true, (cx) => this.answer(q, "accept", q.recommend, cx))).children(rest);
  }

  questionsFor(id) { return (this.data.questions ?? []).filter((q) => q.ticket === id); }

  questions(t) {
    const every = this.data.questions ?? [], waiting = every.filter((q) => this.open(q)), qs = [...waiting, ...every.filter((q) => !this.open(q))];
    if (!qs.length) return div().p(PAD).text_size(13).text_color(t.muted).child("No open questions. Agents are not waiting on you.");
    const chip = (id, label, fn) => div().id(id).px(8).py(4).rounded(6).text_size(12).cursor_pointer().bg(t.raised).text_color(t.accent).hover((s) => s.bg(t.hover)).on_click((_e, cx) => fn(cx)).child(label);
    return v_flex().id("questions").size_full().p(PAD).gap(14).overflow_y_scroll()
      .when(!waiting.length, (el) => el.child(div().text_size(13).text_color(t.muted).child("Nothing is waiting on you. Answered questions are kept below.")))
      .children(qs.map((q, i) => {
      const about = this.find(q.ticket);
      return v_flex().p(14).gap(10).rounded(8).bg(t.surface).border(1).border_color(t.border)
        .child(h_flex().gap(8).items_center()
          .child(div().text_size(11).text_color(this.open(q) ? t.blocked : t.dim).child(this.open(q) ? `Waiting on you · ${i + 1} of ${waiting.length} · asked by ${q.from}` : `Answered · ${q.answer.at.slice(0, 10)}`))
          .child(div().flex_1())
          .child(chip(`qt-${q.id}`, `About ${q.ticket}`, (cx) => this.pick(q.ticket, cx)))
          .child(chip(`qg-${q.id}`, "Show in graph", (cx) => this.showInGraph(q.ticket, cx))))
        .child(div().text_size(15).font_semibold().child(q.title))
        .when(!!about, (el) => el.child(div().text_size(11).text_color(t.muted).truncate().child(about.title)))
        .child(TextView.markdown(`q-ask-${q.id}`, q.ask).text_size(13))
        .child(h_flex().gap(8).child(div().text_size(12).text_color(t.dim).child("Recommended")).child(div().flex_1().text_size(12).child(q.recommend)))
        .child(this.actions(t, q))
        .child(div().text_size(11).text_color(t.dim).child(`Evidence (${q.evidence.length})`))
        .child(v_flex().gap(4).children(q.evidence.map((ev, j) => {
          const n = ev.ticket ? this.find(ev.ticket) : null;
          return h_flex().id(`ev-${q.id}-${j}`).gap(8).px(8).py(6).rounded(6).cursor_pointer().hover((s) => s.bg(t.hover))
            .on_click((_e, cx) => (ev.doc ? this.openDoc(ev.doc, cx, this.data.roots?.[q.repo ?? "dotfiles"]) : this.pick(ev.ticket, cx)))
            .child(div().w(64).flex_none().text_size(11).text_color(t.dim).child(ev.doc ? "Document" : "Ticket"))
            .child(v_flex().flex_1().min_w(0)
              .child(div().text_size(12).text_color(t.accent).truncate().child(ev.doc ? ev.label : `${ev.ticket} · ${n?.title ?? ""}`))
              .child(div().text_size(11).text_color(t.muted).truncate().child(ev.doc ? ev.doc : n?.close_reason ? `Decided: ${n.close_reason}` : `State: ${n?.state ?? "unknown"}`)));
        })));
    }));
  }

  // The drawer shows one ticket in full, or one evidence document, beside whatever screen is open.
  drawerView(t) {
    const all = this.data.epics.flatMap((e) => e.nodes), n = this.find(this.sel);
    const close = div().id("drawer-close").px(8).py(2).rounded(6).text_size(12).cursor_pointer().text_color(t.muted).hover((s) => s.bg(t.hover)).on_click((_e, cx) => { this.drawer = false; cx.notify(); }).child("Close");
    const width = this.size?.width ?? 1200, wide = width >= 860;
    const shell = (head, body) => v_flex().when(wide, (el) => el.w(Math.min(520, Math.round(width * 0.45))).flex_none()).when(!wide, (el) => el.flex_1().min_w(0)).h_full().border_l(1).border_color(t.border).bg(t.surface)
      .child(h_flex().px(14).py(8).gap(8).items_center().border_b(1).border_color(t.border).children(head).child(div().flex_1()).child(close))
      .child(div().flex_1().min_h(0).relative().child(v_flex().id(`drawer-body-${this.doc ?? this.sel}`).absolute().inset_0().p(14).gap(8).overflow_y_scroll().children(body)));
    if (this.doc) {
      const text = this.docText[this.doc];
      return shell([
        div().id("doc-back").px(8).py(2).rounded(6).text_size(12).cursor_pointer().text_color(t.accent).hover((s) => s.bg(t.hover)).when(!!n, (el) => el.on_click((_e, cx) => { this.doc = null; cx.notify(); }).child(`Back to ${this.sel}`)),
        div().text_size(11).text_color(t.dim).truncate().child(this.doc.replace(/^.*\/dev\//, ""))],
        [text === undefined ? div().text_size(12).text_color(t.muted).child("Loading document…") : TextView.markdown(`doc-${this.doc}`, text).text_size(13).selectable(true)]);
    }
    if (!n) return shell([div().text_size(12).text_color(t.muted).child("No ticket selected")], [div().text_size(12).text_color(t.muted).child("Pick a ticket to read it here.")]);
    const row = (k, v) => h_flex().gap(12).child(div().w(84).flex_none().text_size(12).text_color(t.dim).child(k)).child(div().flex_1().text_size(12).child(String(v)));
    const link = (id) => div().id(`l-${id}`).text_size(12).text_color(t.accent).cursor_pointer().on_click((_e, cx) => this.pick(id, cx)).child(`${id} · ${this.find(id)?.title ?? "(not in this repo's epics)"}`);
    const qs = this.questionsFor(n.id), dependents = all.filter((x) => x.blocked_by.includes(n.id));
    const body = [div().text_size(15).font_semibold().child(n.title)];
    if (qs.length) body.push(div().id("to-questions").px(8).py(6).rounded(6).text_size(12).cursor_pointer().bg(t.raised).text_color(t.blocked).hover((s) => s.bg(t.hover))
      .on_click((_e, cx) => { this.screen = "questions"; cx.notify(); }).child(`${qs.length} open question${qs.length > 1 ? "s" : ""} for you: ${qs[0].title}`));
    if (n.epic) body.push(row("State", n.state), div().text_size(12).text_color(t.muted).child("This is an epic. Open it in the graph to see its tickets."));
    else {
      body.push(row("State", n.state), row("Type", n.type), row("Priority", `P${n.priority}`), row("Created", n.created), row("Closed", n.closed ?? "not closed"), row("Labels", n.labels.join(", ") || "none"));
      if (n.close_reason) body.push(row("Outcome", n.close_reason));
      body.push(div().pt(8).text_size(11).text_color(t.dim).child(`Waiting on (${n.blocked_by.length})`), ...n.blocked_by.map(link));
      body.push(div().pt(8).text_size(11).text_color(t.dim).child(`Unblocks (${dependents.length})`), ...dependents.map((d) => link(d.id)));
      body.push(div().pt(8).text_size(11).text_color(t.dim).child(`Documents (${n.docs.length})`),
        ...(n.docs.length ? n.docs.map((d) => div().id(`doc-${d}`).text_size(12).text_color(t.accent).cursor_pointer().on_click((_e, cx) => this.openDoc(`builds/${n.id}/${d}`, cx, n.root)).child(d)) : [div().text_size(12).text_color(t.muted).child("No documents yet.")]));
      body.push(div().pt(8).text_size(11).text_color(t.dim).child("Ticket text"), n.body ? TextView.markdown(`body-${n.id}`, n.body).text_size(13).selectable(true) : div().text_size(12).text_color(t.muted).child("This ticket has no text."));
    }
    return shell([div().text_size(12).text_color(t.dim).child(n.id)], body);
  }

  render(_cx) {
    const t = theme(), shown = this.shown(), epic = shown[Math.min(this.epic, shown.length - 1)], nq = (this.data.questions ?? []).filter((q) => this.open(q)).length;
    const main = this.error ? div().p(PAD).text_color(t.blocked).text_size(13).child(`Could not read tickets: ${this.error}`)
      : this.screen === "dashboard" ? this.dashboard(t) : this.screen === "questions" ? this.questions(t) : this.graph(t, epic);
    const narrow = (this.size?.width ?? 1200) < 860;   // a narrow pane gives the drawer the whole width
    const body = h_flex().size_full().when(!(narrow && this.drawer), (el) => el.child(div().flex_1().min_w(0).h_full().relative().child(div().absolute().inset_0().child(main)))).when(this.drawer, (el) => el.child(this.drawerView(t)));
    return v_flex().id("docket-proto").on_size_change((size, cx) => { this.size = size; cx.notify(); }).size_full().min_h(0).bg(t.background).text_color(t.foreground)
      .child(h_flex().px(PAD).py(10).gap(12).items_center().border_b(1).border_color(t.border)
        .child(div().text_size(13).font_semibold().child(this.screen === "graph" ? epic.title : this.screen === "dashboard" ? `docket · ${this.repo}` : "Open questions"))
        .when(this.screen === "graph", (el) => el.child(this.bar(t, epic.nodes, 200)))
        .child(div().flex_1())
        .child(div().text_size(11).text_color(t.dim).child(h_flex().gap(6).flex_none().children((this.data.repos ?? []).map((r) => this.button(t, `repo-${r}`, r, r === this.repo, () => { this.repo = r; this.epic = 0; this.sel = null; this.drawer = false; }))))))
      .child(div().flex_1().min_h(0).relative().child(div().absolute().inset_0().child(body)))
      .child(h_flex().px(PAD).py(8).gap(8).items_center().border_t(1).border_color(t.border)
        .child(this.button(t, "s-dash", "Dashboard", this.screen === "dashboard", () => { this.screen = "dashboard"; }))
        .child(this.button(t, "s-graph", "Graph", this.screen === "graph", () => { this.screen = "graph"; }))
        .child(this.button(t, "s-q", `Questions (${nq})`, this.screen === "questions", () => { this.screen = "questions"; }))
        .child(div().w(16))
        .when(this.screen === "graph", (el) => el
          .child(this.button(t, "v-edges", "Variant A: edges", this.variant === "edges", () => { this.variant = "edges"; }))
          .child(this.button(t, "v-waves", "Variant B: waves", this.variant === "waves", () => { this.variant = "waves"; }))
          .child(div().w(16))
          .children(shown.map((e, i) => this.button(t, `ep-${i}`, e.id, i === this.epic, () => { this.epic = i; this.sel = null; this.drawer = false; })))));
  }
}
