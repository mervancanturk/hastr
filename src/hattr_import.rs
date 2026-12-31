//! HATTR: "Import from Hattr". Moves what a person set up in Hattr over to
//! Hastr without redoing it: settings, the yayla book (order, colors, icons,
//! on/off, picks), each yayla's own settings, customised keys, and mods they
//! installed. Hattr is only read, never written. Only files named here are
//! copied, so tokens, pairing files and credentials never travel; machines
//! are handled by the dialog (names and addresses carry over, a pairing
//! through hattr-gate has to be made again).

use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// Where the folders are looked for. `real()` reads the process; tests build their own.
#[derive(Clone, Debug, Default)]
pub struct Env {
    pub home: PathBuf,
    pub xdg_config: Option<PathBuf>,
    /// Windows: %APPDATA%.
    pub appdata: Option<PathBuf>,
    /// HATTR_APP_HOME or HERDR_APP_HOME of a Hattr run on purpose (never Hastr's own).
    pub explicit: Option<PathBuf>,
}

impl Env {
    pub fn real() -> Env {
        let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        Env {
            home: std::env::home_dir().unwrap_or_default(),
            xdg_config: var("XDG_CONFIG_HOME"),
            appdata: var("APPDATA"),
            explicit: var("HATTR_IMPORT_FROM"),
        }
    }
}

/// Hattr's app home on every OS is `$XDG_CONFIG_HOME/hattr-app` or
/// `~/.config/hattr-app` (its `mods::app_dir`; on Windows the profile folder
/// stands for `~`). `%APPDATA%` and macOS's Application Support are tried
/// last in case a build put it there.
pub fn candidates(env: &Env) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let mut push = |p: PathBuf| {
        if !out.contains(&p) {
            out.push(p);
        }
    };
    if let Some(p) = &env.explicit {
        push(p.clone());
    }
    if let Some(x) = &env.xdg_config {
        push(x.join("hattr-app"));
    }
    push(env.home.join(".config").join("hattr-app"));
    if let Some(a) = &env.appdata {
        push(a.join("hattr-app"));
    }
    push(env.home.join("Library").join("Application Support").join("hattr-app"));
    out
}

/// The first candidate that holds something to import.
pub fn find(env: &Env) -> Option<PathBuf> {
    candidates(env).into_iter().find(|p| ["settings.json", "yayla.json", "keys.json", "mods"].iter().any(|f| p.join(f).exists()))
}

/// A person's settings may hold a token or a password: those keys never travel.
fn secret_key(key: &str) -> bool {
    let k = key.to_ascii_lowercase();
    ["token", "secret", "password", "passphrase", "credential", "apikey", "api_key", "api-key", "private", "pairing", "cloudflare"].iter().any(|w| k.contains(w))
}

fn strip_secrets(value: &mut Value) -> usize {
    let mut dropped = 0;
    match value {
        Value::Object(map) => {
            let keys: Vec<String> = map.keys().filter(|k| secret_key(k)).cloned().collect();
            for k in keys {
                map.remove(&k);
                dropped += 1;
            }
            for v in map.values_mut() {
                dropped += strip_secrets(v);
            }
        }
        Value::Array(list) => list.iter_mut().for_each(|v| dropped += strip_secrets(v)),
        _ => {}
    }
    dropped
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

/// Shipped key sets, so a file that is only a shipped default is not "customised".
fn shipped_bindings() -> std::collections::BTreeSet<(String, String, String)> {
    let mut out = std::collections::BTreeSet::new();
    for text in crate::keys::shipped_texts() {
        out.extend(bindings(&serde_json::from_str(text).unwrap_or(Value::Null)));
    }
    out
}

fn bindings(value: &Value) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for (section, keys) in value.as_object().into_iter().flatten() {
        for (key, action) in keys.as_object().into_iter().flatten() {
            out.push((section.clone(), key.clone(), action.to_string()));
        }
    }
    out
}

/// The bindings in a keys.json that no shipped default has: what the person chose.
pub fn custom_keys(text: &str) -> Vec<(String, String, Value)> {
    let Ok(value) = serde_json::from_str::<Value>(text) else { return Vec::new() };
    let known = shipped_bindings();
    let mut out = Vec::new();
    for (section, keys) in value.as_object().into_iter().flatten() {
        for (key, action) in keys.as_object().into_iter().flatten() {
            if !known.contains(&(section.clone(), key.clone(), action.to_string())) {
                out.push((section.clone(), key.clone(), action.clone()));
            }
        }
    }
    out
}

/// A yayla as the dialog lists it.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct YaylaFound {
    pub name: String,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub disabled: bool,
    pub picks: usize,
    pub machines: Vec<String>,
    /// Already here (by id or name): left as it is.
    pub exists: bool,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct Found {
    pub path: String,
    pub settings: Vec<String>,
    pub settings_dropped: usize,
    pub yaylas: Vec<YaylaFound>,
    pub yayla_settings: Vec<String>,
    pub keys: Vec<String>,
    pub mods: Vec<String>,
}

fn shipped_mod(name: &str) -> bool {
    crate::mods::is_shipped_mod(name)
}

/// What is in Hattr's folder and what Hastr's folder lacks.
pub fn scan(src: &Path, dst: &Path) -> Found {
    let mut f = Found { path: src.display().to_string(), ..Found::default() };
    if let Some(mut theirs) = read_json(&src.join("settings.json")) {
        f.settings_dropped = strip_secrets(&mut theirs);
        let ours = read_json(&dst.join("settings.json")).unwrap_or(Value::Null);
        f.settings = theirs.as_object().into_iter().flatten().map(|(k, _)| k.clone()).filter(|k| ours.get(k).is_none()).collect();
    }
    if let Ok(Some(book)) = crate::yayla::read_only(&src.join("yayla.json")) {
        let ours = crate::yayla::read_only(&dst.join("yayla.json")).ok().flatten();
        for y in book.yaylas().iter().filter(|y| !y.is_herdr()) {
            let exists = ours.as_ref().is_some_and(|o| o.get(&y.id).is_some() || o.yaylas().iter().any(|x| x.label.eq_ignore_ascii_case(&y.label)));
            f.yaylas.push(YaylaFound { name: y.label.clone(), color: y.color.clone(), icon: y.icon.clone(), disabled: y.disabled, picks: y.picked.len(), machines: y.machines.iter().cloned().collect(), exists });
        }
    }
    for e in std::fs::read_dir(src.join("yaylas")).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.ends_with(".json") && !dst.join("yaylas").join(&name).exists() {
            f.yayla_settings.push(name.trim_end_matches(".json").to_owned());
        }
    }
    if let Ok(text) = std::fs::read_to_string(src.join("keys.json")) {
        let ours = std::fs::read_to_string(dst.join("keys.json")).ok().map(|t| custom_keys(&t)).unwrap_or_default();
        f.keys = custom_keys(&text).into_iter().filter(|(s, k, _)| !ours.iter().any(|(s2, k2, _)| s2 == s && k2 == k)).map(|(s, k, a)| format!("{s} {k}: {a}")).collect();
    }
    for e in std::fs::read_dir(src.join("mods")).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if e.path().is_dir() && !name.starts_with('.') && !shipped_mod(&name) && !name.ends_with("-edited") && !dst.join("mods").join(&name).exists() {
            f.mods.push(name);
        }
    }
    f.mods.sort();
    f
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct Report {
    pub settings: Vec<String>,
    pub yaylas: Vec<String>,
    pub yayla_settings: Vec<String>,
    pub keys: Vec<String>,
    pub mods: Vec<String>,
    pub backup: Option<String>,
}

/// Which parts to take (the dialog's checkboxes).
#[derive(Clone, Copy, Debug)]
pub struct Take {
    pub settings: bool,
    pub yaylas: bool,
    pub keys: bool,
    pub mods: bool,
}

impl Default for Take {
    fn default() -> Self {
        Take { settings: true, yaylas: true, keys: true, mods: true }
    }
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let (a, b) = (e.path(), to.join(e.file_name()));
        let ty = e.file_type()?;
        // Links are not followed: a mod never reaches outside its folder.
        if ty.is_dir() {
            copy_dir(&a, &b)?;
        } else if ty.is_file() {
            std::fs::copy(&a, &b)?;
        }
    }
    Ok(())
}

/// Keeps what is about to change: the old file goes under `<dst>/import-backup/<stamp>/`.
fn back_up(dst: &Path, stamp: &str, file: &str) -> std::io::Result<()> {
    let from = dst.join(file);
    if from.is_file() {
        let to = dst.join("import-backup").join(stamp).join(file);
        std::fs::create_dir_all(to.parent().unwrap())?;
        std::fs::copy(&from, &to)?;
    }
    Ok(())
}

/// Copies what `scan` found into `dst`, merging: nothing present in `dst` is
/// replaced, and a file that changes is backed up first. `book` is Hastr's
/// live yayla book (changed in memory; the caller saves it). Hattr is read only.
pub fn apply(src: &Path, dst: &Path, book: &mut crate::yayla::Book, take: Take, stamp: &str) -> std::io::Result<Report> {
    let mut r = Report::default();
    std::fs::create_dir_all(dst)?;
    let mut backed = false;
    let mut backup = |file: &str, r: &mut Report| -> std::io::Result<()> {
        back_up(dst, stamp, file)?;
        if !backed && dst.join(file).is_file() {
            backed = true;
            r.backup = Some(dst.join("import-backup").join(stamp).display().to_string());
        }
        Ok(())
    };
    if take.settings && let Some(mut theirs) = read_json(&src.join("settings.json")) {
        strip_secrets(&mut theirs);
        let mut ours = read_json(&dst.join("settings.json")).unwrap_or_else(|| Value::Object(Map::new()));
        if let (Some(o), Some(t)) = (ours.as_object_mut(), theirs.as_object()) {
            for (k, v) in t {
                if !o.contains_key(k) {
                    o.insert(k.clone(), v.clone());
                    r.settings.push(k.clone());
                }
            }
        }
        if !r.settings.is_empty() {
            backup("settings.json", &mut r)?;
            crate::persist::write_atomic(&dst.join("settings.json"), serde_json::to_vec_pretty(&ours).unwrap_or_default())?;
        }
    }
    if take.yaylas && let Ok(Some(theirs)) = crate::yayla::read_only(&src.join("yayla.json")) {
        backup("yayla.json", &mut r)?;
        r.yaylas = book.import_yaylas(&theirs);
        // Each added yayla's own settings, if Hastr has none for that id.
        for y in theirs.yaylas().iter().filter(|y| r.yaylas.contains(&y.label)) {
            let (from, to) = (src.join("yaylas").join(format!("{}.json", y.id)), dst.join("yaylas").join(format!("{}.json", y.id)));
            if from.is_file() && !to.exists() && let Some(mut v) = read_json(&from) {
                strip_secrets(&mut v);
                std::fs::create_dir_all(dst.join("yaylas"))?;
                crate::persist::write_atomic(&to, serde_json::to_vec_pretty(&v).unwrap_or_default())?;
                r.yayla_settings.push(y.label.clone());
            }
        }
    }
    if take.keys && let Ok(text) = std::fs::read_to_string(src.join("keys.json")) {
        let extras = custom_keys(&text);
        let ours_text = std::fs::read_to_string(dst.join("keys.json")).ok();
        let mut ours: Value = ours_text.as_deref().and_then(|t| serde_json::from_str(t).ok()).unwrap_or_else(|| serde_json::from_str(crate::keys::DEFAULTS).unwrap_or(Value::Null));
        if let Some(sections) = ours.as_object_mut() {
            for (section, key, action) in extras {
                let keys = sections.entry(section.clone()).or_insert_with(|| Value::Object(Map::new()));
                if let Some(keys) = keys.as_object_mut() && !keys.contains_key(&key) {
                    keys.insert(key.clone(), action);
                    r.keys.push(format!("{section} {key}"));
                }
            }
        }
        if !r.keys.is_empty() {
            backup("keys.json", &mut r)?;
            crate::persist::write_atomic(&dst.join("keys.json"), serde_json::to_vec_pretty(&ours).unwrap_or_default())?;
        }
    }
    if take.mods {
        for name in scan(src, dst).mods {
            copy_dir(&src.join("mods").join(&name), &dst.join("mods").join(&name))?;
            r.mods.push(name);
        }
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::yayla::Book;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("hastr-import-{name}-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn write(dir: &Path, file: &str, body: &str) {
        let p = dir.join(file);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, body).unwrap();
    }

    /// A Hattr folder: settings (with a secret), two yaylas (one off), the
    /// second's own settings, one changed key, one installed mod, a shipped
    /// mod, and a pairing file that must never travel.
    fn hattr_home(dir: &Path) {
        write(dir, "settings.json", r#"{"theme":"ink","zoom":1.2,"cloudflare_token":"SECRET","nested":{"api_key":"K","size":3}}"#);
        let mut book = Book::initial([]);
        let a = book.add("Work").unwrap();
        let b = book.add("Play").unwrap();
        book.edit(&a, |y| { y.color = Some("#3f74d9".into()); y.icon = Some("lucide:code".into()); y.machines.insert("box".into()); y.picked.insert("s1".into()); }).unwrap();
        book.set_disabled(&b, true).unwrap();
        book.save_to(&dir.join("yayla.json")).unwrap();
        write(dir, &format!("yaylas/{a}.json"), r#"{"theme":"paper","password":"x"}"#);
        write(dir, "keys.json", r#"{"global":{"ctrl-shift-j":"tab.new","ctrl-shift-t":"tab.new"}}"#);
        write(dir, "mods/my-mod/main.js", "export default class X {}");
        write(dir, "mods/picker/main.js", "// a shipped mod");
        write(dir, "pairing.hattr", "SECRET-PAIRING");
        write(dir, "hattr.token", "SECRET");
    }

    fn all_files(dir: &Path) -> Vec<(String, Vec<u8>)> {
        let mut out = Vec::new();
        fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                if e.path().is_dir() { walk(root, &e.path(), out) } else { out.push((e.path().strip_prefix(root).unwrap().display().to_string(), std::fs::read(e.path()).unwrap())) }
            }
        }
        walk(dir, dir, &mut out);
        out.sort();
        out
    }

    #[test]
    fn the_folder_is_found_on_all_three_layouts() {
        // Linux and macOS: ~/.config/hattr-app (what Hattr's mods::app_dir does).
        for os in ["linux", "macos"] {
            let home = tmp(os);
            hattr_home(&home.join(".config/hattr-app"));
            let env = Env { home: home.clone(), ..Env::default() };
            assert_eq!(find(&env), Some(home.join(".config/hattr-app")), "{os}");
        }
        // XDG_CONFIG_HOME moves it.
        let (home, xdg) = (tmp("xdg-home"), tmp("xdg"));
        hattr_home(&xdg.join("hattr-app"));
        let env = Env { home: home.clone(), xdg_config: Some(xdg.clone()), ..Env::default() };
        assert_eq!(find(&env), Some(xdg.join("hattr-app")));
        // Windows: the profile folder stands for ~, %APPDATA% is the fallback.
        let (profile, roaming) = (tmp("win-profile"), tmp("win-appdata"));
        hattr_home(&profile.join(".config/hattr-app"));
        let env = Env { home: profile.clone(), appdata: Some(roaming.clone()), ..Env::default() };
        assert_eq!(find(&env), Some(profile.join(".config/hattr-app")));
        let (profile, roaming) = (tmp("win-profile2"), tmp("win-appdata2"));
        hattr_home(&roaming.join("hattr-app"));
        let env = Env { home: profile, appdata: Some(roaming.clone()), ..Env::default() };
        assert_eq!(find(&env), Some(roaming.join("hattr-app")));
        // macOS Application Support, last resort; and nothing found when there is nothing.
        let home = tmp("mac-support");
        hattr_home(&home.join("Library/Application Support/hattr-app"));
        assert_eq!(find(&Env { home: home.clone(), ..Env::default() }), Some(home.join("Library/Application Support/hattr-app")));
        assert_eq!(find(&Env { home: tmp("empty"), ..Env::default() }), None);
        // Hastr's own folder is never a candidate.
        assert!(candidates(&Env { home: PathBuf::from("/h"), ..Env::default() }).iter().all(|p| !p.to_string_lossy().contains("hastr")));
    }

    #[test]
    fn scan_lists_what_is_new_and_never_the_secrets() {
        let (src, dst) = (tmp("scan-src"), tmp("scan-dst"));
        hattr_home(&src);
        write(&dst, "settings.json", r#"{"theme":"graphite"}"#);
        let found = scan(&src, &dst);
        assert!(found.settings.contains(&"zoom".to_owned()) && !found.settings.contains(&"theme".to_owned()), "{found:?}");
        assert!(!found.settings.iter().any(|k| k.contains("token")), "{found:?}");
        assert_eq!(found.settings_dropped, 2, "the token and the nested api_key");
        assert_eq!(found.yaylas.len(), 2);
        assert!(found.yaylas.iter().any(|y| y.name == "Work" && y.picks == 1 && y.machines == ["box"]));
        assert!(found.yaylas.iter().any(|y| y.name == "Play" && y.disabled));
        assert_eq!(found.keys.len(), 1, "only ctrl-shift-j: ctrl-shift-t is a shipped binding: {:?}", found.keys);
        assert_eq!(found.mods, ["my-mod"], "a shipped mod is not an installed one");
    }

    #[test]
    fn apply_merges_without_replacing_backs_up_and_leaves_hattr_alone() {
        let (src, dst) = (tmp("apply-src"), tmp("apply-dst"));
        hattr_home(&src);
        write(&dst, "settings.json", r#"{"theme":"graphite"}"#);
        let mut book = Book::initial([]);
        book.add("Mine").unwrap();
        let before = all_files(&src);
        let report = apply(&src, &dst, &mut book, Take::default(), "100").unwrap();
        // Hattr's folder is byte for byte what it was.
        assert_eq!(all_files(&src), before);
        // Settings: the new keys came, the existing one stayed, no secret crossed.
        let settings: Value = read_json(&dst.join("settings.json")).unwrap();
        assert_eq!(settings["theme"], "graphite");
        assert_eq!(settings["zoom"], 1.2);
        assert!(settings.get("cloudflare_token").is_none() && settings["nested"].get("api_key").is_none());
        assert_eq!(settings["nested"]["size"], 3);
        // The old file was saved first.
        assert!(std::fs::read_to_string(dst.join("import-backup/100/settings.json")).unwrap().contains("graphite"));
        assert!(report.backup.is_some());
        // Yaylas: Hattr's two, after the one here, with look, picks and the off flag.
        assert_eq!(report.yaylas, ["Work", "Play"]);
        let names: Vec<&str> = book.yaylas().iter().map(|y| y.label.as_str()).collect();
        assert_eq!(names, ["Herdr", "Mine", "Work", "Play"]);
        let work = book.yaylas().iter().find(|y| y.label == "Work").unwrap();
        assert_eq!((work.color.as_deref(), work.icon.as_deref()), (Some("#3f74d9"), Some("lucide:code")));
        assert!(work.picked.contains("s1") && work.machines.contains("box"));
        assert!(book.yaylas().iter().find(|y| y.label == "Play").unwrap().disabled);
        assert_eq!(report.yayla_settings, ["Work"]);
        let own = std::fs::read_dir(dst.join("yaylas")).unwrap().flatten().next().unwrap().path();
        assert!(!std::fs::read_to_string(own).unwrap().contains("password"));
        // Keys: Hattr's own binding is added to the default set; a mod came; the shipped mod and the pairing file did not.
        let keys: Value = read_json(&dst.join("keys.json")).unwrap();
        assert_eq!(keys["global"]["ctrl-shift-j"], "tab.new");
        assert!(dst.join("mods/my-mod/main.js").is_file() && !dst.join("mods/picker").exists());
        assert!(!dst.join("pairing.hattr").exists() && !dst.join("hattr.token").exists());
        // A second import changes nothing.
        let again = apply(&src, &dst, &mut book, Take::default(), "200").unwrap();
        assert_eq!((again.settings.len(), again.yaylas.len(), again.keys.len(), again.mods.len()), (0, 0, 0, 0));
        assert_eq!(book.yaylas().len(), 4);
    }

    #[test]
    fn nothing_is_taken_that_was_not_asked_for() {
        let (src, dst) = (tmp("take-src"), tmp("take-dst"));
        hattr_home(&src);
        let mut book = Book::initial([]);
        let take = Take { settings: false, yaylas: false, keys: false, mods: true };
        let report = apply(&src, &dst, &mut book, take, "1").unwrap();
        assert_eq!(report.mods, ["my-mod"]);
        assert!(!dst.join("settings.json").exists() && !dst.join("keys.json").exists());
        assert_eq!(book.yaylas().len(), 1);
    }

    #[test]
    fn reading_hattrs_book_never_writes_to_it() {
        let src = tmp("readonly");
        // A version 1 book would be migrated and saved by the normal load.
        write(&src, "yayla.json", r#"{"version":1,"current":"x","default":"x","yaylas":[{"id":"x","label":"Old","short":"O","local":true,"machines":[]}]}"#);
        let before = std::fs::read(src.join("yayla.json")).unwrap();
        let book = crate::yayla::read_only(&src.join("yayla.json")).unwrap().unwrap();
        assert!(book.yaylas().iter().any(|y| y.label == "Old"));
        assert_eq!(std::fs::read(src.join("yayla.json")).unwrap(), before);
    }
}
