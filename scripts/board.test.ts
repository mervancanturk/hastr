import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";

// HATTR: the board's pure helpers (which terminals can be picked, where one lives, how to go there).
const load = async (file: string, exports: string) => {
  const src = (await readFile(new URL(`../defaults/mods/${file}`, import.meta.url), "utf8")).replace(/^import .*;\n/gm, "").replace(/^export /gm, "");
  return new Function(`${src}\nreturn { ${exports} };`)();
};

const spaces = [
  { id: "s1", name: "api", tabs: [{ id: "c1", name: "server" }, { id: "c2", name: "" }], yaylas: ["herdr"] },
  { id: "s2", name: "docs", tabs: [{ id: "c3", name: "site" }], yaylas: ["work"] },
  { id: "s3", name: "empty", tabs: [{ id: "c4", name: "mods" }], yaylas: ["herdr"] },
];
const panes = [
  { pane: "p1", tab: "c1", terminal: "t1", name: "logs", program: { name: "bash" } },
  { pane: "p2", tab: "c1", terminal: "t2", name: null, program: { name: "claude" } },
  { pane: "p3", tab: "c2", terminal: "t3", name: null, title: "vim" },
  { pane: "p4", tab: "c3", terminal: "t4", name: "preview" },
  { pane: "p5", tab: "c4", terminal: null, mod: "notes" },
];

test("Select from opened lists every space's terminals by space and tab, and leaves mod panes out", async () => {
  const { openedTerminals } = await load("new-menu/opened.js", "openedTerminals");
  const groups = openedTerminals(spaces, panes);
  expect(groups.map((g: any) => g.space)).toEqual(["api", "docs"]);
  expect(groups[0].rows.map((r: any) => [r.terminal, r.label, r.tab])).toEqual([
    ["t1", "logs", "server"], ["t2", "claude", "server"], ["t3", "vim", "c2"],
  ]);
  expect(openedTerminals([], panes)).toEqual([]);
});

test("a board title bar knows where its terminal lives", async () => {
  const { whereIs } = await load("board/where.js", "whereIs");
  const at = whereIs("t4", spaces, panes);
  expect(at.space.name).toBe("docs");
  expect(at.tab.name).toBe("site");
  expect(whereIs("t99", spaces, panes)).toBeNull();
});

test("going to a board terminal selects its yayla first only when it is somewhere else", async () => {
  const { goTo } = await load("board/where.js", "goTo, whereIs");
  const ran: [string, any][] = [];
  const run = (c: string, a: any) => ran.push([c, a]);
  expect(goTo("t4", spaces, panes, [{ id: "herdr", current: true }, { id: "work" }], run)).toBe(true);
  expect(ran).toEqual([["yayla.select", { id: "work" }], ["tab.select", { id: "c3" }]]);
  ran.length = 0;
  expect(goTo("t1", spaces, panes, [{ id: "herdr", current: true }, { id: "work" }], run)).toBe(true);
  expect(ran).toEqual([["tab.select", { id: "c1" }]]);
  ran.length = 0;
  expect(goTo("t99", spaces, panes, [], run)).toBe(false);
  expect(ran).toEqual([]);
});

test("a guest view of another tab's terminal is not offered again and is never where its terminal lives", async () => {
  const { openedTerminals } = await load("new-menu/opened.js", "openedTerminals");
  const { whereIs } = await load("board/where.js", "whereIs");
  const withGuest = [{ pane: "g1", tab: "c3", terminal: null, guest: "t1" }, { pane: "g2", tab: "c3", terminal: "t1", guest: true }, ...panes];
  const groups = openedTerminals(spaces, withGuest);
  expect(groups.find((g: any) => g.space === "docs").rows.map((r: any) => r.terminal)).toEqual(["t4"]);
  expect(whereIs("t1", spaces, withGuest).space.name).toBe("api");
});
