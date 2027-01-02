// HATTR: the title bar of a board tile (the board is a window of live
// terminals from any space: `board.add`). Shows whose terminal this is and
// where it lives; ↗ goes to its own pane, ✕ takes it off the board (the
// terminal keeps running in its space). The bar is also the window's handle.
// Props: { terminal, overlay }.

import { View, div, svg } from "gpui-kit";
import { h_flex } from "gpui-base";
import { agents, allSpaces, panes, run, terminals, theme, props, yaylas } from "herdr";
import { goTo, whereIs } from "./where.js";

const WORDS = { working: "working", blocked: "needs you", done: "finished", idle: "idle" };

export default class Board extends View {
  render() {
    const t = theme();
    const { terminal } = props() ?? {};
    const term = terminals().find((k) => k.address === terminal);
    const st = agents().find((a) => a.address === terminal)?.status ?? term?.status ?? null;
    const at = whereIs(terminal, allSpaces(), panes());
    const name = at?.pane?.name || (term?.program?.name) || term?.name || terminal;
    const place = at?.space ? `${at.space.name}${at.tab?.name ? ` › ${at.tab.name}` : ""}` : "";
    const button = (id, label, tip, f) => div().id(id).px(7).py(1).rounded(5).text_color(t.dim).cursor_pointer()
      .hover((s) => s.bg(t.hover).text_color(t.foreground)).tooltip(tip).on_click((_e, cx) => { cx.stop_propagation(); f(); }).child(label);
    return h_flex().id(`board-bar-${terminal}`).size_full().px(8).gap(8).items_center().bg(t.background).border_b(1).border_color(t.border).text_size(12)
      .child(svg("mods/pane/split-right.svg").size(13).flex_none().text_color(t.accent))
      .child(div().flex_none().truncate().max_w(180).font_medium().text_color(t.foreground).child(name))
      .child(div().flex_1().truncate().text_color(t.dim).child(place))
      .when(Boolean(st), (el) => el.child(div().flex_none().text_size(10.5).text_color(st === "blocked" ? t.blocked : t.muted).child(WORDS[st] ?? st)))
      .child(button(`board-go-${terminal}`, "↗", "Go to its space", () => goTo(terminal, allSpaces(), panes(), yaylas(), run)))
      .child(button(`board-x-${terminal}`, "✕", "Take off the board (it keeps running)", () => run("board.remove", { terminal })));
  }
}
