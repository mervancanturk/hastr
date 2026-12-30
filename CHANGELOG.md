# Hastr changelog

Hastr's own notes, shown in What's new. Format as Herdr's CHANGELOG.md:
`## [version] - date`, `<!-- spotlight -->` to open the window once after an
update, `- **Headline** detail`.

## [0.1.0-beta.4] - unreleased
- **Yayla shortcuts on Linux and Windows** Ctrl+Alt+1..9 shows a yayla, Ctrl+Alt+PageDown and Ctrl+Alt+PageUp go to the next and previous one (macOS keeps Cmd+Ctrl). A keys.json you never edited gets them automatically.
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
