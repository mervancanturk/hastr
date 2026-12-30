import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";

// The yayla rail (drag to reorder, turned-off yaylas hidden) and the Yaylas settings page.
class Element {
  nodes: Element[] = [];
  calls: Record<string, any[]> = {};
  find(id: string): Element | undefined {
    if (this.calls.id?.[0] === id) return this;
    for (const child of this.nodes) { const f = child?.find?.(id); if (f) return f; }
  }
  constructor() {
    const proxy: Element = new Proxy(this, {
      get: (target, key: string) => key in target ? Reflect.get(target, key) : (...args: any[]) => {
        if (key === "child") target.nodes.push(args[0]);
        else if (key === "children") target.nodes.push(...args[0]);
        else if (key === "when") { if (args[0]) args[1](proxy); }
        else target.calls[key] = args;
        return proxy;
      },
    });
    return proxy;
  }
}
const element = () => new Element();
const ran: [string, any][] = [];
const mk = (id: string, name: string, extra: any = {}) => ({ id, name, short: name[0], color: "#3f74d9", icon: null, spaces: 1, blocked: 0, done: 0, current: false, herdr: false, disabled: false, ...extra });
let list: any[] = [];
const base: Record<string, any> = {
  div: element, svg: element, h_flex: element, v_flex: element,
  keys: () => [], openOverlay() {}, run: (c: string, a: any) => ran.push([c, a]),
  yaylas: () => list, appHome: () => "/h", exec() {},
};
const load = async (file: string, exports: string, extra: Record<string, any> = {}) => {
  const src = (await readFile(new URL(file, import.meta.url), "utf8")).replace(/^import .*;\n/gm, "").replace(/^export /gm, "");
  const values = { ...base, ...extra };
  return new Function(...Object.keys(values), `${src}\nreturn { ${exports} };`)(...Object.values(values));
};
const t = { hover: "", border: "", chrome: "", dim: "", foreground: "", accent: "", blocked: "" };

test("the rail leaves out turned-off yaylas and a drag from one to another moves it", async () => {
  const { yaylaStrip } = await load("../defaults/mods/sheet-tabs/yayla.js", "yaylaStrip");
  list = [mk("h", "Herdr", { index: 1, herdr: true, current: true }), mk("a", "A", { index: 2 }), mk("b", "B", { index: 3, disabled: true }), mk("c", "C", { index: 4 })];
  const strip = yaylaStrip(t) as Element;
  expect(strip.find("yayla-a")).toBeTruthy();
  expect(strip.find("yayla-b")).toBeUndefined();
  // Press on C, release on A: C goes to A's place (2) in the whole list.
  strip.find("yayla-c")!.calls.on_mouse_down[1]({}, { stop_propagation() {} });
  strip.find("yayla-a")!.calls.on_mouse_up[1]();
  expect(ran.at(-1)).toEqual(["yayla.move", { id: "c", to: 2 }]);
  // A plain press and release on one yayla moves nothing.
  ran.length = 0;
  strip.find("yayla-a")!.calls.on_mouse_down[1]({}, { stop_propagation() {} });
  strip.find("yayla-a")!.calls.on_mouse_up[1]();
  expect(ran).toEqual([]);
});

test("the Yaylas page lists every yayla, off ones too, and its buttons run the commands", async () => {
  const { hattrSettings } = await load("../defaults/frame/settings/hattr.js", "hattrSettings", { MONO: "" });
  list = [mk("h", "Herdr", { herdr: true, current: true }), mk("a", "A"), mk("b", "B", { disabled: true })];
  const buttons = new Map<string, any>();
  const self = {
    button: (_t: any, id: string, _label: string, onClick: any) => { buttons.set(id, onClick); return element(); },
    pill: element, confirmStrip: element,
  };
  hattrSettings.yaylas.call(self, t, {});
  // Herdr can't be turned off or removed, and can't move above the first place.
  expect(buttons.has("st-y-off-h")).toBe(false);
  expect(buttons.has("st-y-rm-h")).toBe(false);
  expect(buttons.get("st-y-up-h")).toBeNull();
  ran.length = 0;
  buttons.get("st-y-off-a")();
  buttons.get("st-y-off-b")();
  buttons.get("st-y-down-a")();
  expect(ran).toEqual([["yayla.disable", { id: "a" }], ["yayla.enable", { id: "b" }], ["yayla.move", { id: "a", by: 1 }]]);
  // The last one can't move down.
  expect(buttons.get("st-y-down-b")).toBeNull();
});
