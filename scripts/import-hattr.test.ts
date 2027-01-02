import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";

// "Import from Hattr": which machines are added, which need pairing again, and the command it runs.
class Element {
  nodes: Element[] = [];
  calls: Record<string, any[]> = {};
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
const hcCalls: string[][] = [];
const toasts: any[] = [];
const values: Record<string, any> = {
  div: element, svg: element, h_flex: element, v_flex: element,
  exec: async () => ({ stdout: "", code: 0 }),
  hc: async (args: string[]) => { hcCalls.push(args); return { code: 0, stdout: "", stderr: "" }; },
  notify: (n: any) => toasts.push(n),
  props: () => ({ found: { path: "/h/.config/hattr-app", yaylas: [], settings: [], mods: [], keys: [] } }),
  run: (c: string, a: any) => ran.push([c, a]),
};
const src = (await readFile(new URL("../defaults/mods/yayla/import-hattr.js", import.meta.url), "utf8")).replace(/^import .*;\n/gm, "").replace(/^export /gm, "");
const { HattrImporter, needsPairing } = new Function(...Object.keys(values), `${src}\nreturn { HattrImporter, needsPairing };`)(...Object.values(values));

test("a Cloudflare pairing is never carried: only the plain ssh machines are added", async () => {
  expect(needsPairing({ name: "a", target: "me@host" })).toBe(false);
  expect(needsPairing({ name: "b", via: "x" })).toBe(true);
  expect(needsPairing({ name: "c", target: "hattr-link vps" })).toBe(true);
  const view = new HattrImporter(() => {}, { spawn() {} });
  view.machines = [
    { name: "plain", target: "me@plain", here: false, pair: false },
    { name: "same", target: "same", here: true, pair: false },
    { name: "paired", target: "hattr-link paired", here: false, pair: true },
  ];
  await view.apply({});
  expect(hcCalls).toEqual([["machine", "add", "--name", "plain", "me@plain"]]);
  expect(ran).toEqual([["yayla.import_hattr", { apply: true, settings: true, yaylas: true, keys: true, mods: true }]]);
  // The unchecked parts are not asked for.
  ran.length = 0; hcCalls.length = 0;
  const v2 = new HattrImporter(() => {}, { spawn() {} });
  v2.machines = view.machines;
  v2.take = { settings: false, yaylas: true, keys: false, mods: false, machines: false };
  await v2.apply({});
  expect(hcCalls).toEqual([]);
  expect(ran[0][1]).toEqual({ apply: true, settings: false, yaylas: true, keys: false, mods: false });
});

test("the dialog says which machines need pairing again, and what changed after the import", () => {
  const view = new HattrImporter(() => {}, { spawn() {} });
  view.machines = [{ name: "paired", pair: true }];
  const t = new Proxy({}, { get: () => "#000" });
  const tree = JSON.stringify(view.repairNote(t, (text: string) => ({ text })), null, 0);
  expect(tree).toContain("paired need pairing again");
  expect(tree).toContain("From a .hattr file");
});

// HATTR: the welcome finds Hattr's folder on Windows by reading files (no sh there), in the same
// places as the Rust import (src/hattr_import.rs: ~/.config/hattr-app, then %APPDATA%).
test("Windows welcome detection probes Hattr's folders with fake directories", async () => {
  const src = (await readFile(new URL("../defaults/frame/welcome/hattr-find.js", import.meta.url), "utf8")).replace(/^export /gm, "");
  const { hattrHomes, findHattrHome } = new Function(`${src}\nreturn { hattrHomes, findHattrHome };`)();
  expect(hattrHomes("windows", "C:\\Users\\Ada\\")).toEqual(["C:\\Users\\Ada\\.config\\hattr-app", "C:\\Users\\Ada\\AppData\\Roaming\\hattr-app"]);
  expect(hattrHomes("linux", "/home/ada")).toEqual(["/home/ada/.config/hattr-app"]);
  expect(hattrHomes("macos", "/Users/ada")).toEqual(["/Users/ada/.config/hattr-app", "/Users/ada/Library/Application Support/hattr-app"]);
  expect(hattrHomes("windows", "")).toEqual([]);
  const fake = (files: Record<string, string>) => async (path: string) => (path in files ? files[path] : null);
  // The profile folder layout, and the roaming one, and an empty machine.
  expect(await findHattrHome(fake({ "C:\\Users\\Ada\\.config\\hattr-app\\yayla.json": "{}" }), "windows", "C:\\Users\\Ada")).toBe("C:\\Users\\Ada\\.config\\hattr-app");
  expect(await findHattrHome(fake({ "C:\\Users\\Ada\\AppData\\Roaming\\hattr-app\\settings.json": "" }), "windows", "C:\\Users\\Ada")).toBe("C:\\Users\\Ada\\AppData\\Roaming\\hattr-app");
  expect(await findHattrHome(fake({}), "windows", "C:\\Users\\Ada")).toBeNull();
  // A failing read is "not there", never an error.
  expect(await findHattrHome(async () => { throw new Error("denied"); }, "windows", "C:\\Users\\Ada")).toBeNull();
  // The other file of Hattr's folder counts too.
  expect(await findHattrHome(fake({ "/home/ada/.config/hattr-app/keys.json": "{}" }), "linux", "/home/ada")).toBe("/home/ada/.config/hattr-app");
});
