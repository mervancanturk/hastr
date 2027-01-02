// HATTR: finding tabs across every yayla. The same file lives in
// mods/picker/ and frame/palette/ (an app can't import outside its folder); a
// test keeps the two identical. Edit both together.
import { h_flex } from "gpui-base";
import { allAgents, allSpaces, machines, panes, terminals, yaylas } from "herdr";

// A row reads what the tab bar reads: clean() and label() are the tabs mod's.
const clean = (s) => (s ?? "").replace(/^[^\p{L}\p{N}\p{Ps}\p{Pi}]+/u, "").replace(/^\[ [!.] \] /, "").trim();
export function label(tab, lead) {
  const prog = lead?.program?.name;
  const base = tab.named ? tab.name : prog ?? "Terminal";
  if (!lead?.program?.agent) return base;
  const live = clean(lead.title);
  // clean() would strip a path's leading ~ or /: test the title with only its status glyph gone.
  const path = /^[~/]|^[A-Za-z]:\\/.test((lead.title ?? "").replace(/^[^\p{L}\p{N}~/]+/u, ""));
  const telling = live && live !== lead.terminal && live !== prog && !path && !live.includes("@") && live.toLowerCase() !== lead.program.key;
  return (tab.name === prog || !tab.named) && telling ? live : base;
}

// HATTR: the yayla that owns a space: the shown one when it shows it, else the first
// that does, else Herdr (the default yayla takes every space nobody picked).
export function ownerOf(w, list) {
  const mine = w.yaylas ?? [];
  return list.find((y) => y.current && mine.includes(y.id)) ?? list.find((y) => mine.includes(y.id)) ?? list.find((y) => y.default) ?? null;
}

/**
 * Machines whose name contains every word (only while typing): what choosing one
 * does is `machineTarget`. `first` is its first space, if it has one to show.
 */
export function searchMachines(words) {
  if (!words.length) return [];
  const spaces = allSpaces();
  const list = yaylas();
  return machines()
    .filter((m) => m.name && words.every((w) => m.name.toLowerCase().includes(w)))
    .map((m) => {
      const first = m.disabled ? null : spaces.find((w) => w.machine === m.name) ?? null;
      return { name: m.name, disabled: Boolean(m.disabled), layout: m.layout, first, owner: first ? ownerOf(first, list) : null };
    });
}

/** A machine turned off (or with no space yet) shows its status in Settings; else its first space opens. */
export function machineTarget(m) {
  return m.first
    ? { name: "space.select", args: { id: m.first.id } }
    : { name: "app.settings", args: { section: "machines" } };
}

export function machineNote(m) {
  if (m.disabled) return "turned off \u00b7 see Settings";
  if (!m.first) return m.layout === "ready" ? "no spaces yet \u00b7 see Settings" : `${m.layout ?? "unknown"} \u00b7 see Settings`;
  return "open its first space";
}

function by(items, key) {
  const groups = new Map();
  for (const item of items) {
    const id = item[key];
    if (!groups.has(id)) groups.set(id, []);
    groups.get(id).push(item);
  }
  return groups;
}

function matches(words, visible, names) {
  const text = visible.toLowerCase();
  const hints = new Set();
  for (const word of words) {
    if (text.includes(word)) continue;
    const match = names.find((s) => s?.toLowerCase().includes(word));
    if (!match) return null;
    hints.add(match);
  }
  return [...hints].join(" · ");
}


/**
 * Every space's tabs that match `words` (lowercase words; none = no filter),
 * grouped by space: [{ w, owner, ctxs: [{ w, ctx, name, who, hint, team, owner }] }].
 * Without words only the shown yayla's spaces have tabs.
 */
export function searchTabs(words) {
    const all = by(allAgents(), "tab");
    const yl = yaylas();
    const allPanes = panes();
    const perTab = by(allPanes, "tab");
    const live = terminals().filter((x) => x.state === "live");
    const children = by(live, "parent");
    const paned = new Set(allPanes.map((p) => p.terminal));
    const terms = new Map(live.map((x) => [x.address, x]));
    // Team counts include children with panes. Search leaves them to their own tabs.
    function descendants(root, stopAtPane) {
      if (!children.has(root)) return [];
      const result = [];
      const seen = new Set([root]);
      for (const address of seen) {
        for (const child of children.get(address) ?? []) {
          if (seen.has(child.address) || (stopAtPane && paned.has(child.address))) continue;
          seen.add(child.address);
          result.push(child);
        }
      }
      return result;
    }
    // HATTR: with a filter, every yayla's spaces are searched; without, the shown one's.
    const groups = allSpaces().map((w) => {
      const owner = ownerOf(w, yl);
      const ctxs = [];
      if (!words.length && owner && !owner.current) return { w, owner, ctxs };
      for (const ctx of w.tabs) {
        const mine = all.get(ctx.id) ?? [];
        const own = perTab.get(ctx.id) ?? [];
        const name = label(ctx, own.find((p) => p.program?.agent) ?? own[0]);
        const who = mine.map((a) => a.program?.name ?? "agent").join(" · ");
        let hint = "";
        if (words.length) {
          const names = [ctx.name];
          for (const p of own) {
            names.push(p.title, p.name);
            const term = terms.get(p.terminal);
            if (!term) continue;
            names.push(term.title, term.name);
            for (const child of descendants(term.address, true)) names.push(child.title, child.name);
          }
          hint = matches(words, [w.name, name, who, w.machine, owner?.name].join(" "), names);
          if (hint === null) continue;
        }
        let team = 0;
        for (const a of mine) team += descendants(a.address, false).length;
        ctxs.push({ w, ctx, name, who, hint, team, owner });
      }
      return { w, owner, ctxs };
    });
  return groups;
}

/** Groups with matches, the shown yayla's first, then spaces needing you, then quiet ones. */
export function orderGroups(groups) {
  const busy = groups.filter((p) => p.w.status && p.ctxs.length);
  const quiet = groups.filter((p) => !p.w.status && p.ctxs.length);
  const here = (g) => (g.owner && !g.owner.current ? 1 : 0);
  busy.sort((a, b) => here(a) - here(b) || (b.w.status === "blocked") - (a.w.status === "blocked"));
  quiet.sort((a, b) => here(a) - here(b));
  return { busy, quiet, ordered: [...busy, ...quiet].sort((a, b) => here(a) - here(b)) };
}

/** The owning yayla, small: its color and short name. */
export function yaylaTag(t, y) {
  return h_flex().flex_none().px(6).h(16).rounded(4).items_center().text_size(10).font_semibold()
    .bg(`${y.color ?? t.dim}33`).text_color(y.color ?? t.dim).child(y.short || y.name);
}
