//! HATTR: Yayla — groups above spaces ("Project 1", "Personal", "Local").
//!
//! A yayla decides which spaces and machines this screen shows. It is app
//! state, never core state (core is a runtime, not a multiplexer).
//!
//! - The yayla list lives in the app home (`yayla.json`), per Mac.
//! - A space's yayla is its document field `rest.yayla`, so every screen and
//!   Herdr itself (which keeps unknown fields) agree on it.
//! - A yayla shows the spaces picked into it (from any machine) and the ones
//!   made in it. Its machines are only where those come from: the dialog
//!   lists their spaces to pick, the sidebar their rows.
//! - The "Herdr" yayla is always there (it can't be removed or renamed) and
//!   shows every space no other yayla shows, so nothing ever disappears from
//!   view. It raises no badge: it is where leftovers live.
//! - Machines stay connected whatever the yayla: the core owns connections,
//!   and background yaylas keep reporting agents.

use crate::model::Space;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::hash::{BuildHasher, Hasher};
use std::path::{Path, PathBuf};

/// The space document field that names its yayla.
pub const SPACE_FIELD: &str = "yayla";
/// 2: yaylas show picked spaces only (1 also spread whole machines).
const VERSION: u32 = 2;
pub const MAX_YAYLAS: usize = 10;
pub const MAX_LABEL_CHARS: usize = 10;
const MAX_SHORT_CHARS: usize = 3;
/// The yayla that is always there: it shows what no other yayla shows.
pub const HERDR_ID: &str = "herdr";
const HERDR_LABEL: &str = "Herdr";
const HERDR_COLOR: &str = "#6b7280";
/// Strong colors that read under white letters in light and dark themes. A new
/// yayla takes the first one no other yayla uses, so switching changes color.
/// Icons shipped in mods/yayla/icons (same order as the dialog). A yayla
/// without an icon or emoji gets one no other yayla uses.
pub const ICONS: &[&str] = &[
    "briefcase", "house", "building-2", "rocket", "flask-conical", "code", "server", "user",
    "heart", "star", "globe", "book-open", "coffee", "gamepad-2", "shield", "cloud",
    "music", "camera", "wrench", "zap", "leaf", "flag", "graduation-cap", "landmark",
];
pub const PALETTE: &[&str] = &[
    "#3f74d9", "#c8653a", "#2f8f55", "#7461e0", "#c24f84", "#1b8a7e", "#b8902a", "#d9493f", "#4f8fa8", "#8a6d5a",
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Yayla {
    pub id: String,
    pub label: String,
    /// Up to three characters for the rail.
    pub short: String,
    /// Accent `#rrggbb`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// `lucide:<name>` (an icon shipped in mods/yayla/icons) or an emoji.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Whether spaces on this device show.
    #[serde(default = "yes")]
    pub local: bool,
    /// Machines (`hc machine ls` names) whose spaces show.
    #[serde(default)]
    pub machines: BTreeSet<String>,
    /// Spaces picked one by one (ids), from any machine: they show here and
    /// only here. Kept on this device, nothing is written to the machine.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub picked: BTreeSet<String>,
    /// From version 1: machines ("" = this device) whose spaces it showed
    /// whole. Each one's spaces become picks the first time they are seen.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub claim: BTreeSet<String>,
    /// Turned off: not on the rail, skipped by next/prev and the number keys;
    /// its picks are kept but its spaces show in Herdr until it is turned on.
    #[serde(default, skip_serializing_if = "is_false")]
    pub disabled: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

fn yes() -> bool {
    true
}

impl Yayla {
    fn new(label: &str) -> Yayla {
        Yayla {
            id: fresh_id(),
            label: label.trim().to_owned(),
            short: short_from_label(label),
            color: None,
            icon: None,
            // Starts empty: its spaces stay in Herdr until it turns some on.
            local: false,
            machines: BTreeSet::new(),
            picked: BTreeSet::new(),
            claim: BTreeSet::new(),
            disabled: false,
        }
    }

    fn herdr() -> Yayla {
        Yayla {
            id: HERDR_ID.into(),
            label: HERDR_LABEL.into(),
            short: "H".into(),
            color: Some(HERDR_COLOR.into()),
            icon: Some("lucide:house".into()),
            local: true,
            ..Yayla::new(HERDR_LABEL)
        }
    }

    pub fn is_herdr(&self) -> bool {
        self.id == HERDR_ID
    }

    pub fn shows_machine(&self, machine: Option<&str>) -> bool {
        match machine {
            None => self.local,
            Some(name) => self.machines.contains(name),
        }
    }

    fn check(&self) -> Result<(), String> {
        let label = self.label.trim();
        if label.is_empty()
            || label.chars().count() > MAX_LABEL_CHARS
            || label.chars().any(char::is_control)
        {
            return Err(format!(
                "a yayla name is 1 to {MAX_LABEL_CHARS} printable characters"
            ));
        }
        let short = self.short.chars().count();
        if short == 0 || short > MAX_SHORT_CHARS || self.short.chars().any(char::is_control) {
            return Err(format!(
                "a yayla short name is 1 to {MAX_SHORT_CHARS} printable characters"
            ));
        }
        if let Some(color) = &self.color {
            parse_color(color)?;
        }
        if let Some(icon) = &self.icon {
            check_icon(icon)?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Book {
    version: u32,
    current: String,
    default: String,
    yaylas: Vec<Yayla>,
    /// Machines this device has met. A new one joins the current yayla once;
    /// one someone took out of every yayla stays out.
    #[serde(default)]
    seen: BTreeSet<String>,
    /// Machines turned off on this device: nothing of theirs shows, and their
    /// pairing and settings stay. (Their yayla picks are kept too.)
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    off: BTreeSet<String>,
    /// Spaces paused on this device: hidden from every list and search, while
    /// their terminals keep running. (Their yayla picks are kept too.)
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    paused: BTreeSet<String>,
}

impl Book {
    /// First run: only the Herdr yayla, which shows everything, so the app
    /// looks exactly like Herdr until someone adds a second.
    pub fn initial<'a>(machines: impl IntoIterator<Item = &'a str>) -> Book {
        Book {
            version: VERSION,
            current: HERDR_ID.into(),
            default: HERDR_ID.into(),
            seen: machines.into_iter().map(str::to_owned).collect(),
            off: BTreeSet::new(),
            paused: BTreeSet::new(),
            yaylas: vec![Yayla::herdr()],
        }
    }

    /// Books from before the Herdr yayla get it first. True if changed.
    pub fn ensure_herdr(&mut self) -> bool {
        let changed = self.get(HERDR_ID).is_none();
        if changed {
            self.yaylas.insert(0, Yayla::herdr());
        }
        if self.default != HERDR_ID {
            self.default = HERDR_ID.into();
            return true;
        }
        changed
    }

    /// Another yayla already has this name (any case).
    fn name_taken(&self, label: &str, except: Option<&str>) -> bool {
        let label = label.trim().to_lowercase();
        self.yaylas.iter().any(|y| Some(y.id.as_str()) != except && y.label.to_lowercase() == label)
    }

    pub fn yaylas(&self) -> &[Yayla] {
        &self.yaylas
    }

    pub fn current(&self) -> &Yayla {
        self.get(&self.current).unwrap_or(&self.yaylas[0])
    }

    pub fn current_index(&self) -> usize {
        self.index(&self.current).unwrap_or(0)
    }

    pub fn is_default(&self, id: &str) -> bool {
        self.default == id
    }

    pub fn get(&self, id: &str) -> Option<&Yayla> {
        self.yaylas.iter().find(|y| y.id == id)
    }

    fn get_mut(&mut self, id: &str) -> Result<&mut Yayla, String> {
        self.yaylas
            .iter_mut()
            .find(|y| y.id == id)
            .ok_or_else(|| format!("no yayla {id}"))
    }

    fn index(&self, id: &str) -> Option<usize> {
        self.yaylas.iter().position(|y| y.id == id)
    }

    // ---- switching ----

    pub fn select(&mut self, id: &str) -> bool {
        if self.get(id).is_none_or(|y| y.disabled) || self.current == id {
            return false;
        }
        self.current = id.to_owned();
        true
    }

    /// The yaylas that are turned on, in rail order.
    pub fn enabled(&self) -> impl Iterator<Item = &Yayla> {
        self.yaylas.iter().filter(|y| !y.disabled)
    }

    /// 0-based among the enabled yaylas (`yayla.select:1` is index 0): the
    /// number keys count what the rail shows.
    pub fn select_index(&mut self, index: usize) -> bool {
        let id = self.enabled().nth(index).map(|y| y.id.clone());
        id.is_some_and(|id| self.select(&id))
    }

    /// The id at a 1-based position among the enabled yaylas.
    pub fn enabled_id(&self, position: usize) -> Option<String> {
        self.enabled().nth(position.checked_sub(1)?).map(|y| y.id.clone())
    }

    pub fn step(&mut self, delta: isize) -> bool {
        let ids: Vec<String> = self.enabled().map(|y| y.id.clone()).collect();
        let n = ids.len() as isize;
        if n < 2 {
            return false;
        }
        let at = ids.iter().position(|id| *id == self.current).unwrap_or(0) as isize;
        self.select(&ids[(at + delta).rem_euclid(n) as usize])
    }

    /// Move a yayla to a 0-based place in the rail order (clamped). True if it moved.
    pub fn move_to(&mut self, id: &str, to: usize) -> Result<bool, String> {
        let from = self.index(id).ok_or_else(|| format!("no yayla {id}"))?;
        let to = to.min(self.yaylas.len() - 1);
        if from == to {
            return Ok(false);
        }
        let y = self.yaylas.remove(from);
        self.yaylas.insert(to, y);
        Ok(true)
    }

    /// Turn a yayla off or on. Herdr always stays on; turning off the shown
    /// one shows Herdr. Nothing closes and no pick is lost.
    pub fn set_disabled(&mut self, id: &str, disabled: bool) -> Result<(), String> {
        if disabled && id == HERDR_ID {
            return Err("the Herdr yayla can't be turned off".into());
        }
        self.get_mut(id)?.disabled = disabled;
        if disabled && self.current == id {
            self.current = self.default.clone();
        }
        Ok(())
    }

    /// HATTR: takes the yaylas of another book (Hattr's) that this one doesn't
    /// have (by id or name), in their order after the ones here, with their
    /// look, picks, machines and on/off. Herdr's yayla is never touched, the
    /// limit holds, and nothing already here changes. Returns the names added.
    pub fn import_yaylas(&mut self, other: &Book) -> Vec<String> {
        let mut added = Vec::new();
        for y in other.yaylas.iter().filter(|y| !y.is_herdr()) {
            if self.yaylas.len() >= MAX_YAYLAS || self.get(&y.id).is_some() || self.name_taken(&y.label, None) {
                continue;
            }
            let mut y = y.clone();
            y.claim.clear();
            if y.check().is_err() {
                continue;
            }
            added.push(y.label.clone());
            self.yaylas.push(y);
        }
        added
    }

    pub fn machine_off(&self, machine: &str) -> bool {
        self.off.contains(machine)
    }

    /// Turn a machine off or on. True if that changed anything.
    pub fn set_machine_off(&mut self, machine: &str, off: bool) -> bool {
        if off { self.off.insert(machine.to_owned()) } else { self.off.remove(machine) }
    }

    /// A space of a machine that is turned off, or a paused space.
    pub fn hides(&self, space: &Space) -> bool {
        self.paused.contains(&space.id) || space.machine.as_deref().is_some_and(|m| self.off.contains(m))
    }

    pub fn space_paused(&self, space: &str) -> bool {
        self.paused.contains(space)
    }

    /// Pause or resume a space. True if that changed anything.
    pub fn set_space_paused(&mut self, space: &str, paused: bool) -> bool {
        if paused { self.paused.insert(space.to_owned()) } else { self.paused.remove(space) }
    }

    pub fn paused_spaces(&self) -> &BTreeSet<String> {
        &self.paused
    }

    pub fn off_machines(&self) -> &BTreeSet<String> {
        &self.off
    }

    // ---- editing ----

    pub fn add(&mut self, label: &str) -> Result<String, String> {
        if self.yaylas.len() >= MAX_YAYLAS {
            return Err(format!("at most {MAX_YAYLAS} yaylas"));
        }
        if self.name_taken(label, None) {
            return Err(format!("there is already a yayla called {}", label.trim()));
        }
        let mut yayla = Yayla::new(label);
        yayla.color = Some(self.free_color());
        yayla.icon = Some(self.free_icon());
        yayla.check()?;
        let id = yayla.id.clone();
        self.yaylas.push(yayla);
        Ok(id)
    }

    /// Spaces of a removed yayla fall back to the default one (their stale
    /// `rest.yayla` reads as unknown).
    /// The first palette color no yayla uses (cycling when all are taken).
    fn free_color(&self) -> String {
        let used: BTreeSet<&str> = self.yaylas.iter().filter_map(|y| y.color.as_deref()).collect();
        PALETTE.iter().find(|c| !used.contains(*c)).unwrap_or(&PALETTE[self.yaylas.len() % PALETTE.len()]).to_string()
    }

    /// An icon no yayla uses, picked at random.
    fn free_icon(&self) -> String {
        let used: BTreeSet<&str> = self.yaylas.iter().filter_map(|y| y.icon.as_deref()?.strip_prefix("lucide:")).collect();
        let free: Vec<&&str> = ICONS.iter().filter(|i| !used.contains(**i)).collect();
        let pick = std::collections::hash_map::RandomState::new().build_hasher().finish() as usize;
        let name = if free.is_empty() { ICONS[pick % ICONS.len()] } else { free[pick % free.len()] };
        format!("lucide:{name}")
    }

    /// Gives every yayla without a color or an icon one (like a new one).
    pub fn fill_colors(&mut self) -> bool {
        let mut changed = false;
        for i in 0..self.yaylas.len() {
            if self.yaylas[i].color.is_none() {
                self.yaylas[i].color = Some(self.free_color());
                changed = true;
            }
            if self.yaylas[i].icon.is_none() {
                self.yaylas[i].icon = Some(self.free_icon());
                changed = true;
            }
        }
        changed
    }

    pub fn remove(&mut self, id: &str) -> Result<(), String> {
        let i = self.index(id).ok_or_else(|| format!("no yayla {id}"))?;
        // Never none: Herdr stays, and takes whatever the removed one showed.
        if id == HERDR_ID {
            return Err("the Herdr yayla can't be removed".into());
        }
        self.yaylas.remove(i);
        if self.current == id {
            self.current = self.default.clone();
        }
        Ok(())
    }

    pub fn edit(&mut self, id: &str, change: impl FnOnce(&mut Yayla)) -> Result<(), String> {
        let mut next = self.get(id).ok_or_else(|| format!("no yayla {id}"))?.clone();
        change(&mut next);
        let yayla = self.get(id).expect("checked above");
        if yayla.is_herdr() {
            // Only its look changes: it shows the leftovers, whatever it says.
            (next.label, next.short, next.local, next.machines, next.disabled) =
                (yayla.label.clone(), yayla.short.clone(), yayla.local, yayla.machines.clone(), false);
        } else if self.name_taken(&next.label, Some(id)) {
            return Err(format!("there is already a yayla called {}", next.label.trim()));
        }
        let yayla = self.get_mut(id)?;
        next.id = yayla.id.clone();
        if let Some(c) = &mut next.color {
            *c = c.to_ascii_lowercase();
        }
        next.label = next.label.trim().to_owned();
        next.short = next.short.trim().to_owned();
        next.check()?;
        *yayla = next;
        Ok(())
    }

    pub fn set_machine(&mut self, id: &str, machine: &str, shown: bool) -> Result<(), String> {
        // Placed by hand: it isn't new any more, so connecting later doesn't
        // add it to the shown yayla again.
        if !machine.is_empty() {
            self.seen.insert(machine.to_owned());
        }
        self.edit(id, |y| {
            if shown {
                y.machines.insert(machine.to_owned());
            } else {
                y.machines.remove(machine);
            }
        })
    }

    /// The core's machines, as listed now. A new one joins no yayla: its
    /// spaces show in Herdr until someone picks them. True if changed.
    pub fn observe_machines<'a>(&mut self, listed: impl IntoIterator<Item = &'a str>) -> bool {
        let before = self.seen.len();
        self.seen.extend(listed.into_iter().filter(|m| !m.is_empty()).map(str::to_owned));
        self.seen.len() != before
    }

    /// Take a machine's spaces ("" = this device) as they load (see settle).
    pub fn claim(&mut self, id: &str, machine: &str) -> Result<(), String> {
        self.get_mut(id)?.claim.insert(machine.to_owned());
        Ok(())
    }

    /// Version 1 books: spaces a yayla showed by machine become its picks,
    /// machine by machine, the first time that machine's spaces are seen
    /// (a machine still offline keeps its claim). True if changed.
    pub fn settle<'a>(&mut self, spaces: impl IntoIterator<Item = &'a Space>) -> bool {
        if self.yaylas.iter().all(|y| y.claim.is_empty()) {
            return false;
        }
        let mut seen_on: BTreeSet<String> = BTreeSet::new();
        let mut picks: Vec<(String, String)> = Vec::new();
        for space in spaces {
            let key = space.machine.clone().unwrap_or_default();
            seen_on.insert(key.clone());
            if self.picked_by(space).is_some() || self.tagged(space).is_some() {
                continue;
            }
            if let Some(y) = self.yaylas.iter().find(|y| y.claim.contains(&key)) {
                picks.push((y.id.clone(), space.id.clone()));
            }
        }
        let mut changed = !picks.is_empty();
        for (id, space) in picks {
            let _ = self.pick(&id, &space, true);
        }
        for y in &mut self.yaylas {
            let before = y.claim.len();
            y.claim.retain(|m| !seen_on.contains(m));
            changed |= y.claim.len() != before;
        }
        changed
    }

    /// Where to go when the shown space isn't in the current yayla: a yayla
    /// that shows it (following a click on an agent elsewhere), else None
    /// (pick a space of the current yayla).
    pub fn home_of(&self, space: &Space) -> Option<String> {
        if self.shows(space) {
            return None;
        }
        let id = self.yayla_of(space);
        (id != self.current && self.shows_in(self.get(id)?, space)).then(|| id.to_owned())
    }

    pub fn current_id(&self) -> &str {
        &self.current
    }

    /// The book for mods and `yayla.list`.
    pub fn to_json<'a>(&self, spaces: impl IntoIterator<Item = &'a Space>) -> serde_json::Value {
        let counts = self.counts(spaces);
        serde_json::Value::Array(
            self.yaylas
                .iter()
                .zip(counts)
                .enumerate()
                .map(|(i, (y, n))| {
                    serde_json::json!({
                        "id": y.id, "index": i + 1, "name": y.label, "short": y.short, "color": y.color, "icon": y.icon,
                        "local": y.local, "machines": y.machines, "picked": y.picked, "spaces": n,
                        "current": y.id == self.current, "default": y.id == self.default, "herdr": y.is_herdr(), "disabled": y.disabled,
                    })
                })
                .collect(),
        )
    }

    /// Forget machines the core no longer lists. True if anything changed.
    /// (Used by the Herdr import, faz 3.5.)
    #[allow(dead_code)]
    pub fn prune_machines<'a>(&mut self, known: impl IntoIterator<Item = &'a str>) -> bool {
        let known: BTreeSet<&str> = known.into_iter().collect();
        let mut changed = false;
        for y in &mut self.yaylas {
            let before = y.machines.len();
            y.machines.retain(|m| known.contains(m.as_str()));
            changed |= y.machines.len() != before;
        }
        changed
    }

    // ---- spaces ----

    /// The yayla that picked this space, if one did.
    fn picked_by(&self, space: &Space) -> Option<&Yayla> {
        self.yaylas.iter().find(|y| !y.disabled && y.picked.contains(&space.id))
    }

    /// Pick a space into a yayla (it leaves any other that picked it), or
    /// unpick it (it goes back to where its machine puts it).
    pub fn pick(&mut self, id: &str, space: &str, on: bool) -> Result<(), String> {
        self.get(id).ok_or_else(|| format!("no yayla {id}"))?;
        for y in &mut self.yaylas {
            if y.id == id && on {
                y.picked.insert(space.to_owned());
            } else {
                y.picked.remove(space);
            }
        }
        Ok(())
    }

    /// The yayla a space is tagged with (by an older build), if it exists.
    fn tagged(&self, space: &Space) -> Option<&Yayla> {
        let id = space.rest.get(SPACE_FIELD)?.as_str()?;
        self.get(id).filter(|y| !y.disabled)
    }

    /// Whether a yayla shows a space: the one that picked it (or, from an
    /// older build, tagged it), else Herdr. One space, one yayla.
    pub fn shows_in(&self, y: &Yayla, space: &Space) -> bool {
        // A machine turned off, or a paused space, shows nowhere.
        if self.hides(space) {
            return false;
        }
        if y.disabled {
            return false;
        }
        if let Some(p) = self.picked_by(space) {
            return p.id == y.id;
        }
        if let Some(t) = self.tagged(space) {
            return t.id == y.id;
        }
        y.is_herdr()
    }

    /// The yayla a space belongs to (for notifications and following): its
    /// tag, else the first yayla that shows it, else Herdr.
    pub fn yayla_of(&self, space: &Space) -> &str {
        if let Some(p) = self.picked_by(space) {
            return &p.id;
        }
        if let Some(t) = self.tagged(space) {
            return &t.id;
        }
        &self.default
    }

    /// Whether the current yayla shows this space.
    pub fn shows(&self, space: &Space) -> bool {
        self.get(&self.current).is_some_and(|y| self.shows_in(y, space))
    }

    /// How many spaces each yayla shows, in rail order (for badges/empty hints).
    pub fn counts<'a>(&self, spaces: impl IntoIterator<Item = &'a Space>) -> Vec<usize> {
        let mut counts = vec![0; self.yaylas.len()];
        for space in spaces {
            for (i, y) in self.yaylas.iter().enumerate() {
                counts[i] += usize::from(self.shows_in(y, space));
            }
        }
        counts
    }


    // ---- files ----

    fn check(&self) -> Result<(), String> {
        if self.get(HERDR_ID).is_none() || self.default != HERDR_ID {
            return Err("yayla.json has no Herdr yayla".into());
        }
        if self.version > VERSION {
            return Err(format!(
                "yayla.json version {} (this build reads {VERSION})",
                self.version
            ));
        }
        if self.yaylas.is_empty() || self.yaylas.len() > MAX_YAYLAS + 1 {
            return Err(format!("yayla.json holds 1 to {MAX_YAYLAS} yaylas"));
        }
        let mut ids = BTreeSet::new();
        for y in &self.yaylas {
            y.check()?;
            if !ids.insert(y.id.as_str()) {
                return Err(format!("yayla.json repeats {}", y.id));
            }
        }
        if !ids.contains(self.current.as_str()) || !ids.contains(self.default.as_str()) {
            return Err("yayla.json names a yayla it doesn't hold".into());
        }
        if self.yaylas.iter().any(|y| y.disabled && y.is_herdr()) {
            return Err("yayla.json turns off the Herdr yayla".into());
        }
        Ok(())
    }

    pub fn load() -> Result<Option<Book>, String> {
        load_from(&path())
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&path())
    }

    pub(crate) fn save_to(&self, path: &Path) -> Result<(), String> {
        self.check()?;
        let body = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
        }
        crate::persist::write_atomic(path, body)
            .map_err(|e| format!("cannot write {}: {e}", path.display()))
    }
}

fn load_from(path: &Path) -> Result<Option<Book>, String> {
    load_with(path, true)
}

/// HATTR: reads another app's book (Hattr's) without writing to it, not even
/// the migration `load_from` saves.
pub fn read_only(path: &Path) -> Result<Option<Book>, String> {
    load_with(path, false)
}

fn load_with(path: &Path, save: bool) -> Result<Option<Book>, String> {
    let text = match std::fs::read(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    let mut book: Book =
        serde_json::from_slice(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    // Books from before the Herdr yayla: add it (it may make 11).
    let mut migrated = book.ensure_herdr();
    if book.version < VERSION {
        // Version 1 showed whole machines: they turn into picks (settle).
        for y in book.yaylas.iter_mut().filter(|y| !y.is_herdr()) {
            y.claim = y.machines.clone();
            if y.local {
                y.claim.insert(String::new());
            }
        }
        book.version = VERSION;
        migrated = true;
    }
    if book.get(&book.current).is_none_or(|y| y.disabled) {
        book.current = book.default.clone();
    }
    book.check()?;
    if migrated && save {
        let _ = book.save_to(path);
    }
    Ok(Some(book))
}

/// The saved book, or a fresh one. A damaged file is kept as
/// `yayla.json.broken` rather than overwritten.
pub fn load_or_new() -> Book {
    // Each yayla's own settings live in yaylas/<id>.json (settings.rs).
    let _ = std::fs::create_dir_all(crate::mods::app_dir().join("yaylas"));
    match Book::load() {
        Ok(Some(mut book)) => {
            if book.fill_colors() {
                let _ = book.save();
            }
            book
        }
        Ok(None) => Book::initial([]),
        Err(e) => {
            tracing::warn!("{e}; starting a fresh yayla.json, the old one is yayla.json.broken");
            let _ = std::fs::rename(path(), path().with_extension("json.broken"));
            Book::initial([])
        }
    }
}

pub fn path() -> PathBuf {
    crate::mods::app_dir().join("yayla.json")
}

fn fresh_id() -> String {
    let random = || {
        std::collections::hash_map::RandomState::new()
            .build_hasher()
            .finish()
    };
    format!("y{:016x}", random() ^ random().rotate_left(17))
}

fn short_from_label(label: &str) -> String {
    let words: Vec<&str> = label.split_whitespace().collect();
    let short: String = if words.len() >= 2 {
        words
            .iter()
            .filter_map(|w| w.chars().next())
            .take(2)
            .collect()
    } else {
        label.trim().chars().take(2).collect()
    };
    let short: String = short.to_uppercase().chars().take(MAX_SHORT_CHARS).collect();
    if short.is_empty() { "?".into() } else { short }
}

/// `lucide:<name>` with a plain file name, or a short emoji/text (1 to 8 chars).
pub fn check_icon(icon: &str) -> Result<(), String> {
    if let Some(name) = icon.strip_prefix("lucide:") {
        let plain = !name.is_empty() && name.len() <= 32 && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        return if plain { Ok(()) } else { Err(format!("no icon {icon:?}")) };
    }
    let n = icon.chars().count();
    if n == 0 || n > 8 || icon.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("a yayla icon is lucide:<name> or one emoji".into());
    }
    Ok(())
}

pub fn parse_color(color: &str) -> Result<(u8, u8, u8), String> {
    let hex = color
        .strip_prefix('#')
        .filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(|| format!("a yayla color looks like #rrggbb, not {color:?}"))?;
    let at = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0);
    Ok((at(0), at(2), at(4)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn space(id: &str, machine: Option<&str>) -> Space {
        Space {
            id: id.into(),
            name: id.into(),
            folder: "/tmp".into(),
            machine: machine.map(str::to_owned),
            tabs: Vec::new(),
            active: None,
            rest: serde_json::Map::new(),
        }
    }

    fn tagged_to(id: &str, sp: &str) -> Space {
        let mut s = space(sp, None);
        s.rest.insert(SPACE_FIELD.into(), id.into());
        s
    }

    #[test]
    fn yaylas_move_and_the_number_keys_follow_the_order() {
        let mut book = Book::initial([]);
        let (a, b, c) = (book.add("A").unwrap(), book.add("B").unwrap(), book.add("C").unwrap());
        let order = |book: &Book| book.yaylas().iter().map(|y| y.label.clone()).collect::<Vec<_>>();
        assert_eq!(order(&book), ["Herdr", "A", "B", "C"]);
        assert_eq!(book.move_to(&c, 1), Ok(true));
        assert_eq!(order(&book), ["Herdr", "C", "A", "B"]);
        assert_eq!(book.move_to(&c, 1), Ok(false));
        // Past the end clamps; an unknown id is an error.
        assert_eq!(book.move_to(&c, 99), Ok(true));
        assert_eq!(order(&book), ["Herdr", "A", "B", "C"]);
        assert!(book.move_to("nope", 0).is_err());
        // Key 2 is whichever yayla is second now.
        book.move_to(&b, 1).unwrap();
        assert!(book.select_index(1));
        assert_eq!(book.current_id(), b);
        // The order survives a save and a load.
        let dir = std::env::temp_dir().join(format!("hastr-yayla-move-{}", fresh_id()));
        let file = dir.join("yayla.json");
        book.save_to(&file).unwrap();
        let loaded = load_from(&file).unwrap().unwrap();
        assert_eq!(order(&loaded), ["Herdr", "B", "A", "C"]);
        let _ = std::fs::remove_dir_all(dir);
        let _ = a;
    }

    #[test]
    fn a_disabled_yayla_leaves_the_rail_keys_and_stepping_but_keeps_its_picks() {
        let mut book = Book::initial([]);
        let (a, b) = (book.add("A").unwrap(), book.add("B").unwrap());
        let mine = space("mine", None);
        book.pick(&a, &mine.id, true).unwrap();
        book.select(&a);
        book.set_disabled(&a, true).unwrap();
        // The shown one turned off: Herdr shows; its space falls to Herdr meanwhile.
        assert_eq!(book.current_id(), HERDR_ID);
        assert_eq!(book.yayla_of(&mine), HERDR_ID);
        assert!(book.shows(&mine));
        assert!(!book.select(&a));
        // Number keys and next/prev skip it: 2 is B.
        assert!(book.select_index(1));
        assert_eq!(book.current_id(), b);
        assert!(!book.select_index(2));
        assert!(book.step(1));
        assert_eq!(book.current_id(), HERDR_ID);
        assert!(book.step(-1));
        assert_eq!(book.current_id(), b);
        // Herdr can't be turned off; turning A on returns its space.
        assert!(book.set_disabled(HERDR_ID, true).is_err());
        book.set_disabled(&a, false).unwrap();
        assert_eq!(book.yayla_of(&mine), a);
        assert_eq!(book.counts([&mine]), vec![0, 1, 0]);
        // A disabled yayla survives a save and a load.
        book.set_disabled(&b, true).unwrap();
        let dir = std::env::temp_dir().join(format!("hastr-yayla-off-{}", fresh_id()));
        let file = dir.join("yayla.json");
        book.save_to(&file).unwrap();
        assert!(load_from(&file).unwrap().unwrap().get(&b).unwrap().disabled);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_machine_turned_off_shows_nowhere_and_keeps_its_picks() {
        let mut book = Book::initial(["box"]);
        let a = book.add("A").unwrap();
        let (here, there) = (space("here", None), space("there", Some("box")));
        book.pick(&a, &there.id, true).unwrap();
        assert!(book.set_machine_off("box", true));
        assert!(!book.set_machine_off("box", true));
        assert!(book.hides(&there) && !book.hides(&here));
        assert_eq!(book.counts([&here, &there]), vec![1, 0]);
        assert!(!book.shows(&there));
        // Turning it on gives the space back to the yayla that picked it.
        book.set_machine_off("box", false);
        assert_eq!(book.counts([&here, &there]), vec![1, 1]);
        // Saved with the book.
        book.set_machine_off("box", true);
        let dir = std::env::temp_dir().join(format!("hastr-machine-off-{}", fresh_id()));
        let file = dir.join("yayla.json");
        book.save_to(&file).unwrap();
        assert!(load_from(&file).unwrap().unwrap().machine_off("box"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_paused_space_shows_nowhere_and_keeps_its_picks() {
        let mut book = Book::initial([]);
        let a = book.add("A").unwrap();
        let (one, two) = (space("one", None), space("two", None));
        book.pick(&a, &one.id, true).unwrap();
        assert!(book.set_space_paused("one", true));
        assert!(!book.set_space_paused("one", true));
        assert!(book.hides(&one) && !book.hides(&two));
        assert!(book.space_paused("one"));
        // Hidden from every yayla, including Herdr, and not counted.
        assert_eq!(book.counts([&one, &two]), vec![1, 0]);
        assert!(book.yaylas().iter().all(|y| !book.shows_in(y, &one)));
        assert_eq!(book.home_of(&one), None);
        // Resuming gives it back to the yayla that picked it.
        assert!(book.set_space_paused("one", false));
        assert_eq!(book.counts([&one, &two]), vec![1, 1]);
        // Saved with the book, and resumed.
        book.set_space_paused("one", true);
        let dir = std::env::temp_dir().join(format!("hastr-space-paused-{}", fresh_id()));
        let file = dir.join("yayla.json");
        book.save_to(&file).unwrap();
        let mut loaded = load_from(&file).unwrap().unwrap();
        assert!(loaded.space_paused("one"));
        assert!(loaded.set_space_paused("one", false));
        assert!(loaded.paused_spaces().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn first_run_looks_like_herdr() {
        let book = Book::initial(["box", "win1"]);
        assert_eq!(book.yaylas().len(), 1);
        assert_eq!(book.current().label, "Herdr");
        assert!(book.current().is_herdr() && book.is_default(HERDR_ID));
        assert!(book.shows(&space("a", None)));
        assert!(book.shows(&space("b", Some("win1"))));
        assert!(book.shows(&space("c", Some("unknown-machine"))));
    }

    #[test]
    fn a_yayla_shows_only_what_it_picked() {
        let mut book = Book::initial(["s02"]);
        let p = book.add("Proje").unwrap();
        book.set_machine(&p, "s02", true).unwrap();
        book.edit(&p, |y| y.local = true).unwrap();
        let (mac, s1, s2) = (space("m", None), space("a", Some("s02")), space("b", Some("s02")));
        // Machines are only where picks come from: nothing shows yet.
        assert_eq!(book.counts([&mac, &s1, &s2]), vec![3, 0]);
        book.pick(&p, &mac.id, true).unwrap();
        book.pick(&p, &s1.id, true).unwrap();
        assert_eq!(book.counts([&mac, &s1, &s2]), vec![1, 2]);
        book.select(&p);
        assert!(book.shows(&mac) && book.shows(&s1) && !book.shows(&s2));
        assert_eq!(book.yayla_of(&s2), HERDR_ID);
        // One space, one yayla: picking elsewhere moves it.
        let q = book.add("Diğer").unwrap();
        book.pick(&q, &s1.id, true).unwrap();
        assert_eq!(book.yayla_of(&s1), q.as_str());
        book.pick(&q, &s1.id, false).unwrap();
        assert_eq!(book.counts([&mac, &s1, &s2]), vec![2, 1, 0]);
    }

    #[test]
    fn removing_a_yayla_sends_its_spaces_to_herdr() {
        let mut book = Book::initial([]);
        let p1 = book.add("Proje 1").unwrap();
        let s = space("s", None);
        book.pick(&p1, &s.id, true).unwrap();
        book.select(&p1);
        assert!(book.shows(&s));
        book.remove(&p1).unwrap();
        assert!(book.current().is_herdr());
        assert!(book.shows(&s));
        assert_eq!(book.home_of(&s), None);
    }

    #[test]
    fn older_tags_still_count() {
        let mut book = Book::initial([]);
        let p1 = book.add("Proje 1").unwrap();
        let s = tagged_to(&p1, "s");
        assert_eq!(book.yayla_of(&s), p1.as_str());
        assert_eq!(book.home_of(&s).as_deref(), Some(p1.as_str()));
        assert_eq!(book.yayla_of(&tagged_to("gone", "t")), HERDR_ID);
        let list = book.to_json([&s]);
        assert_eq!((list[0]["spaces"].clone(), list[1]["spaces"].clone()), (serde_json::json!(0), serde_json::json!(1)));
        assert_eq!(list[1]["name"], "Proje 1");
        assert_eq!(list[0]["herdr"], true);
    }

    #[test]
    fn version_1_machines_turn_into_picks_as_spaces_load() {
        let mut book = Book::initial([]);
        let ana = book.add("Ana").unwrap();
        let a = book.add("abox").unwrap();
        book.edit(&ana, |y| y.local = true).unwrap();
        book.set_machine(&a, "abox", true).unwrap();
        for y in book.yaylas.iter_mut().filter(|y| !y.is_herdr()) {
            y.claim = y.machines.clone();
            if y.local {
                y.claim.insert(String::new());
            }
        }
        let (l, x) = (space("l", None), space("x", Some("abox")));
        // abox is offline: only this device's spaces settle.
        assert!(book.settle([&l]));
        assert_eq!(book.yayla_of(&l), ana.as_str());
        assert!(book.get(&a).unwrap().claim.contains("abox"));
        assert!(book.settle([&l, &x]));
        assert_eq!(book.yayla_of(&x), a.as_str());
        assert!(!book.settle([&l, &x, &space("later", Some("abox"))]), "claims are spent");
        assert_eq!(book.yayla_of(&space("later", Some("abox"))), HERDR_ID);
    }

    #[test]
    fn stepping_wraps_and_index_selects() {
        let mut book = Book::initial([]);
        book.add("B").unwrap();
        book.add("C").unwrap();
        assert!(book.step(-1));
        assert_eq!(book.current().label, "C");
        assert!(book.step(1));
        assert_eq!(book.current().label, "Herdr");
        assert!(book.select_index(1));
        assert_eq!(book.current().label, "B");
        assert!(!book.select_index(9));
    }

    #[test]
    fn edits_are_checked() {
        let mut book = Book::initial([]);
        let id = book.add("Proje").unwrap();
        book.edit(&id, |y| y.color = Some("#1E90FF".into())).unwrap();
        assert_eq!(book.get(&id).unwrap().color.as_deref(), Some("#1e90ff"));
        assert!(book.edit(&id, |y| y.color = Some("blue".into())).is_err());
        assert!(book.edit(&id, |y| y.short = "UZUN".into()).is_err());
        assert!(book.edit(&id, |y| y.label = "  ".into()).is_err());
        assert!(book.edit(&id, |y| y.id = "hijack".into()).is_ok());
        assert!(book.get(&id).is_some());
        assert_eq!(short_from_label("Proje 1"), "P1");
    }

    #[test]
    fn names_are_unique() {
        let mut book = Book::initial([]);
        let id = book.add("Proje").unwrap();
        assert!(book.add("proje ").is_err());
        assert!(book.add("herdr").is_err());
        let other = book.add("Diğer").unwrap();
        assert!(book.edit(&other, |y| y.label = "PROJE".into()).is_err());
        assert!(book.edit(&id, |y| y.label = "Proje".into()).is_ok(), "its own name");
    }

    #[test]
    fn herdr_stays_and_only_its_look_changes() {
        let mut book = Book::initial(["abox"]);
        assert!(book.remove(HERDR_ID).is_err());
        book.edit(HERDR_ID, |y| {
            y.label = "Other".into();
            y.local = false;
            y.icon = Some("🐑".into());
        })
        .unwrap();
        let h = book.get(HERDR_ID).unwrap();
        assert_eq!((h.label.as_str(), h.local, h.icon.as_deref()), ("Herdr", true, Some("🐑")));
        let p = book.add("Proje").unwrap();
        book.remove(&p).unwrap();
        assert_eq!(book.yaylas().len(), 1);
    }

    #[test]
    fn old_books_get_herdr_first() {
        let mut book = Book::initial([]);
        let ana = book.add("Ana").unwrap();
        book.yaylas.retain(|y| !y.is_herdr());
        book.default = ana.clone();
        book.current = ana.clone();
        assert!(book.ensure_herdr());
        assert_eq!(book.yaylas()[0].id, HERDR_ID);
        assert!(book.is_default(HERDR_ID) && book.current_id() == ana);
        assert!(!book.ensure_herdr());
    }

    #[test]
    fn new_machines_join_no_yayla() {
        let mut book = Book::initial([]);
        let p = book.add("Proje").unwrap();
        book.select(&p);
        assert!(book.observe_machines(["", "win1"]));
        assert!(!book.current().machines.contains("win1"));
        assert!(!book.observe_machines(["win1"]));
        assert!(!book.shows(&space("w", Some("win1"))));
    }

    #[test]
    fn machines_can_be_pruned() {
        let mut book = Book::initial(["keep", "gone"]);
        let p = book.add("Proje").unwrap();
        book.set_machine(&p, "gone", true).unwrap();
        book.set_machine(&p, "keep", true).unwrap();
        assert!(book.prune_machines(["keep"]));
        assert_eq!(book.get(&p).unwrap().machines, ["keep".to_owned()].into());
    }

    #[test]
    fn every_yayla_gets_its_own_color_and_icon() {
        let mut book = Book::initial([]);
        let ids: Vec<String> = (0..3).map(|i| book.add(&format!("Y{i}")).unwrap()).collect();
        let colors: BTreeSet<String> = book.yaylas().iter().map(|y| y.color.clone().unwrap()).collect();
        assert_eq!(colors.len(), 4, "Herdr's gray and three of the palette");
        book.edit(&ids[0], |y| { y.color = None; y.icon = None; }).unwrap();
        assert!(book.fill_colors());
        assert!(book.yaylas().iter().all(|y| y.color.is_some() && y.icon.is_some()));
        while book.yaylas().len() < MAX_YAYLAS {
            book.add(&format!("more{}", book.yaylas().len())).unwrap();
        }
        assert!(book.add("one more").is_err());
        let colors: BTreeSet<String> = book.yaylas().iter().map(|y| y.color.clone().unwrap()).collect();
        assert_eq!(colors.len(), MAX_YAYLAS, "ten yaylas (Herdr's gray and nine), ten colors");
        let icons: BTreeSet<String> = book.yaylas().iter().map(|y| y.icon.clone().unwrap()).collect();
        assert_eq!(icons.len(), MAX_YAYLAS, "and ten icons");
    }

    #[test]
    fn names_and_icons_have_limits() {
        let mut book = Book::initial([]);
        let id = book.add("Tam10Harf!").unwrap();
        assert!(book.add("OnBirHarfli").is_err());
        for ok in ["lucide:rocket", "🚀", "🧑‍💻"] {
            assert!(book.edit(&id, |y| y.icon = Some(ok.into())).is_ok(), "{ok}");
        }
        for bad in ["lucide:../x", "lucide:", "two words", "123456789"] {
            assert!(book.edit(&id, |y| y.icon = Some(bad.into())).is_err(), "{bad}");
        }
    }

    #[test]
    fn file_roundtrips_and_refuses_damage() {
        let dir = std::env::temp_dir().join(format!("hattr-yayla-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let file = dir.join("yayla.json");
        assert_eq!(load_from(&file).unwrap(), None);
        let mut book = Book::initial(["box"]);
        book.add("Kişisel").unwrap();
        book.save_to(&file).unwrap();
        assert_eq!(load_from(&file).unwrap(), Some(book));
        std::fs::write(&file, br#"{"version":9,"current":"x","default":"x","yaylas":[]}"#).unwrap();
        assert!(load_from(&file).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
