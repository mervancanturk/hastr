# Hastr changelog

Hastr's own notes, shown in What's new. Format as Herdr's CHANGELOG.md:
`## [version] - date`, `<!-- spotlight -->` to open the window once after an
update, `- **Headline** detail`.

## [0.1.0-beta.8] - 2027-01-02
- **Split with another space's terminal now splits the screen** The split buttons with a star (and Select from opened) opened the chosen terminal in a separate floating window in beta.7. They now split the current pane in place, right or below as the button says, inside the tab's own layout. The terminal stays in its own space, the new pane is only a view of it, closing that pane never ends the terminal, and a screen holds at most 6 panes. The view closes by itself if the terminal ends. Commands: `pane.split {direction, pane?, terminal}`; `board.add`, `board.remove` and `board.clear` now work on the tab's layout the same way (a board window kept by beta.7 is closed by `board.clear`). Dragging a tab onto another to join it works as before.

## [0.1.0-beta.7] - 2027-01-02
- **Board: terminals from other spaces in one window** Hover a pane's header and there are two new buttons, the split icons with a star. They open the new-terminal menu with an extra row, Select from opened, which lists the spaces, tabs and terminals of the shown yayla; choosing one puts that terminal on the board, a movable window of live tiles (right of the last tile, or below). Nothing moves and nothing closes: the terminal stays in its own space, and taking a tile off the board (its x) only closes that view; its arrow goes to the terminal's own tab. The board keeps at most 6 tiles, comes back after a restart, and its tiles take input. It is a window over the layout, not a split inside the tab, so it covers part of the screen until you move it. Commands: `board.add`, `board.remove`, `board.clear`.
- **Pop a pane out with a key** `Ctrl+Shift+Y` (`Cmd+Shift+Y` on macOS) runs `pane.pop`, the reverse of joining tabs; right-click Move to its own tab does the same. A keys.json you never edited gets the key automatically.
- **Machines in search** Type a machine's name in Go to… (Ctrl+Shift+K) or the command palette (Ctrl+Shift+P): it lists the machine. Choosing it opens its first space (in its yayla); a machine that is turned off, or has no space, opens its page in Settings.
- **Coming from Hattr on Windows** The welcome screen now notices a Hattr folder on Windows too (`%USERPROFILE%\.config\hattr-app`, then `%APPDATA%\hattr-app`) and offers Import from Hattr.

## [0.1.0-beta.6] - 2026-12-31
- **Drag a tab onto another to split** Press a tab in the tab bar and drag it onto the shown tab: the right half makes a split to its right, the bottom half one below (highlighted while you drag; Esc cancels). All its panes come along, no terminal closes, and at most 6 panes fit on a screen (a 7th is refused with a note). The tab context menu has "Join previous tab, right/below" and a pane's has "Move to its own tab" for the reverse; the commands are `tab.merge` and `pane.pop`.
- **Pause a space** Right-click a space and choose Pause (or run `space.pause`): it disappears from the sidebar, search, the picker and every list on this device, while its terminals keep running and nothing closes. Settings › Spaces lists the paused ones with Resume (`space.resume`). Pausing is kept on this device only.

## [0.1.0-beta.5] - 2026-12-31
- **Import from Hattr** Coming from Hattr? Settings › Yaylas (and the welcome screen, when Hattr's folder is there) has Import from Hattr. It lists what it found, asks first, and merges in your settings, yaylas (order, colors, icons, on/off, picks), the keys you changed and the mods you installed. Nothing in Hastr is replaced, a changed file is saved first under `import-backup/`, and Hattr is only read. Passwords, tokens and pairing files are never copied: ssh machines are added again, and a server paired through Cloudflare is listed to pair again.
- **About** Settings › About shows Hastr's version, links to its source, releases, issues and license, and the credits (Hastr, Hattr by Cityberry, Herdr). From Hattr 0.7.4. The gate also waits for the link's close, so long output isn't cut off.

## [0.1.0-beta.4] - 2026-12-30
- **Yayla shortcuts on Linux and Windows** Ctrl+Alt+1..9 shows a yayla, Ctrl+Alt+PageDown and Ctrl+Alt+PageUp go to the next and previous one (macOS keeps Cmd+Ctrl). A keys.json you never edited gets them automatically.
- **Reorder yaylas** Drag one yayla onto another in the tab bar, use the arrows in Settings › Yaylas or in its edit dialog, or run `yayla.move`. The number keys (Ctrl+Alt+1..9) follow the new order. The order is kept on this device.
- **Turn a yayla off** `yayla.disable` / `yayla.enable` (or Turn off in Settings › Yaylas or its edit dialog): it leaves the tab bar and is skipped by Ctrl+Alt+PageUp/PageDown and the number keys. Nothing closes and nothing is forgotten; its spaces show in Herdr until it is turned on again.
- **Turn a machine off** `machine.disable` / `machine.enable` (Turn off in Settings › Machines): this device stops syncing it and hides its spaces and agents everywhere, including search, while its pairing and settings stay. Different from hiding it in one yayla (`yayla.machine`).
- **Settings › Yaylas** lists every yayla, the turned-off ones too: turn on or off, reorder, edit (name, color, icon), remove, new.
- **Go to… searches every yayla** Type in the picker (Ctrl+Shift+K) and it finds spaces, tabs, terminals and agents in all yaylas and machines, not only the shown one. Each result carries its yayla's tag, the shown yayla's matches come first, and choosing one switches to that yayla and the tab. With nothing typed it still lists only the shown yayla.
- **The command palette finds tabs too** Type in Ctrl+Shift+P and it also lists tabs, spaces and yaylas from every yayla (with the yayla's tag); choosing one switches to its yayla. Commands rank as before.
- **New tab in a deleted folder** A new tab or space whose folder is gone now starts in your home folder instead of failing with "cannot start /bin/bash: No such file or directory"; a really missing shell says so and names the folder.

## [0.1.0-beta.3] - 2026-12-30
- **First build from the release pipeline** Linux x86_64 (tarball and .deb) built on the maintainer's runner; the other platforms follow when their builds finish.

## [0.1.0-beta.2] - 2026-12-30
- **Hattr 0.7.2 base** Settings has Automatic, Notify only and Off for updates, with a separate Download step; a new Settings window; system notifications; faster terminal redraws; Herdr v0.1.21 fixes.

## [0.1.0-beta.1] - 2026-12-30
<!-- spotlight -->
- **Hastr, first public beta** Hastr is a fork of Hattr (Cityberry), itself a fork of herdr-app, now maintained as its own project with its own releases on GitHub (mervancanturk/hastr).
- **Its own home** Hastr keeps its settings in `~/.config/hastr-app` and runs its own herdr-core session (`hastr`), next to Herdr and Hattr and never over them.
- **Cross-platform wording** The welcome and settings say "Only this device" instead of "Only this Mac"; Hastr runs on macOS, Linux and Windows.
- **Unsigned builds** The macOS and Windows beta builds are not code-signed: on macOS right-click the app and choose Open; on Windows choose More info, then Run anyway.
- **Feedback goes here** Send feedback opens an issue in the Hastr repository. Hastr sends no usage data.
