// HATTR: "Import from Hattr" (yayla mod, part "import-hattr"). The command
// `yayla.import_hattr` does the files (settings, yaylas, keys, mods) in the app
// and hands this dialog what it found; this part adds the machines, read from
// Hattr's own core session (read only). Hattr is never written to.
//
// A machine entry holds a name and how to reach it. Reached by plain ssh, that is
// all there is (the keys are the person's own), so it is added here as it was.
// One paired through Cloudflare (hattr-link/hattr-gate) holds a pairing secret
// that is never copied: it is listed to pair again (Settings › Machines › Add a
// machine › From a .hattr file, or Set up a server).
import { div, svg } from "gpui-kit";
import { h_flex, v_flex } from "gpui-base";
import { exec, hc, notify, props, run } from "herdr";

const FROM = "hattr";
const CLEAN = "env -u XDG_STATE_HOME -u HERDR_APP_HOME -u HERDR_APP_ID";
const sh = line => exec("sh", ["-c", line], { timeout: 30000 });

export const needsPairing = m => Boolean(m.via) || /hattr-link/.test(m.target ?? "");

export class HattrImporter {
  constructor(notifyView, cx) {
    this.notify = notifyView;
    const p = props() ?? {};
    this.found = p.found ?? {};
    this.report = p.report ?? null;
    this.error = p.error ?? null;
    // What to take (the checkboxes).
    this.take = { settings: true, yaylas: true, keys: true, mods: true, machines: true };
    this.machines = null;
    if (!this.report) cx.spawn(async () => this.loadMachines());
  }

  async loadMachines() {
    try {
      const own = (await sh('printf %s "$HC_SESSION"')).stdout ?? "";
      if (own === FROM) { this.machines = []; this.error = "This app runs on Hattr's core session: open Hastr from its own app."; this.notify(); return; }
      const [theirs, ours] = await Promise.all([sh(`${CLEAN} HC_SESSION=${FROM} hc machine ls --json`), hc(["machine", "ls", "--json"])]);
      const list = r => { try { const d = JSON.parse(r.stdout); return (Array.isArray(d) ? d : d.machines ?? []).filter(m => !m.temporary); } catch { return []; } };
      const have = new Set(list(ours).map(m => m.name));
      this.machines = list(theirs).map(m => ({ ...m, here: have.has(m.name), pair: needsPairing(m) }));
    } catch { this.machines = []; }
    this.notify();
  }

  // The plain-ssh machines are added here; then the files by the command (it reopens this dialog with its report).
  async apply(cx) {
    this.working = true;
    this.notify();
    const lines = [];
    if (this.take.machines) {
      for (const m of (this.machines ?? []).filter(m => !m.here && !m.pair)) {
        const args = ["machine", "add"];
        if (m.target && m.target !== m.name) args.push("--name", m.name);
        if (m.session) args.push("--session", m.session);
        args.push(m.target || m.name);
        const r = await hc(args).catch(e => ({ code: 1, stderr: String(e), stdout: "" }));
        lines.push(r.code === 0 ? `+ ${m.name}` : `x ${m.name}: ${(r.stderr || r.stdout).trim()}`);
      }
      if (lines.length) notify({ title: "Machines from Hattr", body: lines.join("\n"), level: lines.some(l => l.startsWith("x")) ? "warning" : "info" });
    }
    run("yayla.import_hattr", { apply: true, settings: this.take.settings, yaylas: this.take.yaylas, keys: this.take.keys, mods: this.take.mods });
  }

  render(t, close) {
    const f = this.found;
    const box = (id, key, text, note) => h_flex().id(id).h(30).gap(8).items_center().cursor_pointer()
      .on_click((_e, cx) => { this.take[key] = !this.take[key]; cx.notify(); })
      .child(h_flex().size(16).flex_none().items_center().justify_center().rounded(4).border_1()
        .border_color(this.take[key] ? t.accent : t.input).bg(this.take[key] ? t.accent : t.background)
        .text_size(11).font_bold().text_color(t.accent_foreground).child(this.take[key] ? "✓" : ""))
      .child(div().flex_1().min_w(0).truncate().text_size(12.5).child(text))
      .child(div().text_size(11.5).text_color(t.dim).child(note));
    const line = (text, color) => div().text_size(12).text_color(color ?? t.muted).child(text);
    const section = text => div().pt(12).pb(4).text_size(11.5).text_color(t.dim).child(text);
    const button = (id, text, primary, action) => h_flex().id(id).h(32).px(14).items_center().rounded(8)
      .border_1().border_color(primary ? t.solid : t.input).bg(primary ? t.solid : t.raised)
      .text_color(primary ? t.solid_foreground : t.foreground).text_size(12.5).font_medium()
      .cursor_pointer().hover(s => s.opacity(0.88)).on_click(action).child(text);
    const body = v_flex();
    if (this.report) {
      const r = this.report;
      const did = (n, what) => n.length ? line(`+ ${what}: ${n.join(", ")}`) : null;
      body.child(line("Done. Hattr was only read; nothing there changed.", t.foreground))
        .children([did(r.settings, "settings"), did(r.yaylas, "yaylas"), did(r.yayla_settings, "yayla settings"), did(r.keys, "keys"), did(r.mods, "mods")].filter(Boolean))
        .when(r.backup, el => el.child(line(`What changed was saved first in ${r.backup}`)))
        .when(!r.settings.length && !r.yaylas.length && !r.keys.length && !r.mods.length, el => el.child(line("Nothing new: everything was already here.")))
        .child(this.repairNote(t, line));
    } else {
      body.child(div().text_size(12.5).text_color(t.muted).line_height("19px")
        .child(`Found Hattr at ${f.path ?? "?"}. Nothing here is replaced: what Hastr already has stays, what you take is added, and a changed file is saved first. Passwords, tokens and pairing files are never copied.`))
        .child(section("Files"))
        .child(box("hi-settings", "settings", "Settings", f.settings?.length ? `${f.settings.length} new` : "nothing new"))
        .child(box("hi-yaylas", "yaylas", "Yaylas (order, colors, icons, on/off, picks)", `${(f.yaylas ?? []).filter(y => !y.exists).length} new`))
        .children((f.yaylas ?? []).map(y => line(`${y.exists ? "already here" : "add"}: ${y.name}${y.disabled ? " (off)" : ""}${y.picks ? `, ${y.picks} picked spaces` : ""}`, y.exists ? t.dim : t.muted)))
        .child(box("hi-keys", "keys", "Keys you changed", f.keys?.length ? `${f.keys.length} new` : "none"))
        .child(box("hi-mods", "mods", "Mods you installed", f.mods?.length ? `${f.mods.length} new` : "none"))
        .children((f.mods ?? []).map(m => line(`mod: ${m}`)))
        .child(section("Machines"))
        .child(this.machines === null ? line("Reading Hattr's machines…")
          : this.machines.length === 0 ? line("none found")
          : v_flex().children(this.machines.map(m => line(`${m.name}: ${m.here ? "already here" : m.pair ? "pair again (Cloudflare)" : "add (ssh)"}`, m.pair ? t.blocked : t.muted))))
        .when((this.machines ?? []).length > 0, el => el.child(box("hi-machines", "machines", "Add the ssh machines", `${(this.machines ?? []).filter(m => !m.here && !m.pair).length} new`)))
        .child(this.repairNote(t, line));
    }
    return v_flex().w_full().p(18).bg(t.popover).text_color(t.foreground)
      .child(h_flex().items_center().child(div().flex_1().text_size(15).font_semibold().child("Import from Hattr"))
        .child(div().text_size(11).text_color(t.dim).child("Esc")))
      .when(Boolean(this.error), el => el.child(div().pt(8).text_size(12.5).text_color(t.blocked).child(this.error)))
      .child(div().pt(10).child(body))
      .child(h_flex().pt(18).gap(8).items_center().child(div().flex_1())
        .child(button("hi-close", this.report ? "Close" : "Cancel", Boolean(this.report), close))
        .when(!this.report && !this.working, el => el.child(button("hi-go", "Import", true, (_e, cx) => cx.spawn(async cx => this.apply(cx))))));
  }

  // How to pair a Cloudflare server again, for the machines that need it.
  repairNote(t, line) {
    const pair = (this.machines ?? []).filter(m => m.pair);
    if (!pair.length) return div();
    return v_flex().pt(10).gap(2)
      .child(line(`${pair.map(m => m.name).join(", ")} need pairing again: Settings › Machines › Add a machine › From a .hattr file (export it from Hattr, or Set up a server again).`, t.blocked));
  }
}
