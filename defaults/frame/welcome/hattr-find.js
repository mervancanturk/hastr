// HATTR: where Hattr keeps its app folder, for the welcome's "Coming from Hattr?".
// Windows has no sh to ask (maybe no Git or WSL either), so the folders are
// probed by reading a file in them. The same places as src/hattr_import.rs:
// `~/.config/hattr-app` (the profile folder stands for `~`), then %APPDATA%.
// (Tested in scripts/import-hattr.test.ts with fake folders.)

// What Hattr leaves in its folder (the import reads these).
export const HATTR_FILES = ["settings.json", "yayla.json", "keys.json"];

export function hattrHomes(platform, home) {
  const h = String(home ?? "").replace(/[\\/]+$/, "");
  if (!h) return [];
  if (platform === "windows") {
    const w = (...parts) => [h, ...parts].join("\\");
    return [w(".config", "hattr-app"), w("AppData", "Roaming", "hattr-app")];
  }
  const out = [`${h}/.config/hattr-app`];
  if (platform === "macos") out.push(`${h}/Library/Application Support/hattr-app`);
  return out;
}

/** The first candidate folder holding one of Hattr's files, else null. `read(path)` is readTextFile. */
export async function findHattrHome(read, platform, home) {
  const sep = platform === "windows" ? "\\" : "/";
  for (const dir of hattrHomes(platform, home)) {
    for (const file of HATTR_FILES) {
      const text = await read(`${dir}${sep}${file}`).catch(() => null);
      if (text !== null && text !== undefined) return dir;
    }
  }
  return null;
}
