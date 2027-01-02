<p align="center">
  <img src="assets/icons/hattr-icon.png" width="128" alt="Hastr icon: yayla ridges under a night sky">
</p>

<h1 align="center">Hastr</h1>

<p align="center"><b>Terminals and coding agents, in separate worlds.</b></p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-3f74d9" alt="License: Apache-2.0"></a>
  <img src="https://img.shields.io/badge/status-beta-c8653a" alt="Status: beta">
  <img src="https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-2f8f55" alt="Platforms: Linux, macOS, Windows">
</p>

Hastr is a desktop app for running terminals and coding agents, on your own
computer and on your servers. It groups your work into **yaylas**: separate
worlds in one window, each with its own spaces, machines, color and settings.

> **Beta.** Hastr is young and moves fast; expect rough edges. macOS and
> Windows builds are not code-signed yet (see [Install](#install)).

## What Hastr adds

Hastr is a fork of [Hattr](https://github.com/Cityberry/hattr), which is a fork of
[herdr-app](https://github.com/herdrdev/herdr-app). On top of Herdr it has:

- **Yaylas.** Pick spaces, from any machine, into a yayla and switch between
  them from the tab bar or with `Ctrl+Alt+1..9` (`Cmd+Ctrl+1..9` on macOS),
  `Ctrl+Alt+PageUp/PageDown` to step. Settings, color and icon per yayla.
- **Search across all yayla.** `Ctrl+Shift+K` finds spaces, tabs, terminals and
  agents in every yayla and machine; choosing one switches to its yayla.
- **Panes from other spaces.** The starred split buttons on a pane's header put a
  running terminal of any space on a board window (up to 6 tiles); nothing moves.
  Tabs drag onto each other to split, and `Ctrl+Shift+Y` pops a pane back out
  into its own tab. Spaces can be paused (hidden, still running).
- **Servers with no open port.** Hastr sets a server up through your own
  Cloudflare account; nothing on it listens to the internet, not even ssh.
- **Linux, Windows and macOS**, with a one-line installer.
- **Updates itself** from GitHub releases (restart to switch).
- No telemetry: Hastr sends no usage data.

## Install

**Linux (x86_64), recommended:**

```sh
curl -fsSL https://raw.githubusercontent.com/mervancanturk/hastr/main/scripts/get-hastr | sh
```

It installs to `~/.local/share/hastr` (a `hastr` command and a menu entry),
checks the download against `SHA256SUMS`, and from then on Hastr updates itself.

**Linux, Debian/Ubuntu package:** download the `.deb` from the
[latest release](https://github.com/mervancanturk/hastr/releases) and run
`sudo apt install ./hastr_<version>_amd64.deb`. It installs to `/opt/hastr` and
updates only through a newer `.deb`.

**macOS (Apple silicon) and Windows:** the installers are
`scripts/get-hastr` (macOS) and `scripts/get-hastr.ps1` (Windows PowerShell:
`irm https://raw.githubusercontent.com/mervancanturk/hastr/main/scripts/get-hastr.ps1 | iex`).
The beta builds are **unsigned**: on macOS right-click the app and choose
Open; on Windows choose *More info*, then *Run anyway*.

Hastr installs next to Herdr and Hattr and never over them: its own app, its
own settings (`~/.config/hastr-app`) and its own core session (`hastr`).

### Platforms

| | Status |
|---|---|
| Linux x86_64 | released (tarball and `.deb`) |
| Linux arm64 | pending |
| macOS, Apple silicon | pending (unsigned when it ships) |
| Windows x86_64 | pending (unsigned when it ships) |

"Pending" builds are made by GitHub Actions and are added to the release when
they finish. Releases are pre-releases while Hastr is in beta.

## Build from source

You need Rust 1.95, [Zig 0.16](https://ziglang.org/download/), and on Linux the
packages `pkg-config clang libclang-dev libxcb1-dev libxkbcommon-dev
libxkbcommon-x11-dev libwayland-dev libvulkan-dev libfontconfig-dev
libfreetype-dev`.

```sh
git clone --recursive https://github.com/mervancanturk/hastr.git
cd hastr
ZIG=$(command -v zig) cargo build --release -p herdr-app
```

The JavaScript tests need [Bun](https://bun.sh): `bun install && bun test scripts`.
Releasing is described in [docs/RELEASING.md](docs/RELEASING.md).

## A note from Claude

Most of the code in Hastr was written by me, Claude (Anthropic's AI), working
with one person who decides what Hastr should do and tries every build on a
real computer. I can build, run unit tests and read logs on a server, but I
cannot see a screen. So the windows, drag and drop, shortcuts and installers
are checked by a human, usually after the code is written, and the beta label
is meant literally: some things will break in ways I did not catch.

If something does not work, open an issue with what you did and what you saw.
That is the fastest way for it to get fixed. Hastr stands on the work of the
Herdr and Hattr authors; their names stay in the credits below for good reason.

## Contributing, security

Issues and pull requests are welcome: [CONTRIBUTING.md](CONTRIBUTING.md).
Report vulnerabilities privately: [SECURITY.md](SECURITY.md).

## License and credits

Hastr is licensed under [Apache-2.0](LICENSE). It is a fork of
[Hattr](https://github.com/Cityberry/hattr) (Cityberry), itself a fork of
[herdr-app](https://github.com/herdrdev/herdr-app) (Apache-2.0); their licenses
and notices are kept: see [NOTICE](NOTICE) and
[THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES). Herdr's own readme is in
[docs/upstream](docs/upstream/). Hastr is independent: not made by or affiliated
with the Herdr team, Cityberry or Anthropic. It comes as is, without warranty,
and runs real programs on your machines: read what an agent does before you let
it. Built with [Claude Code](https://claude.com/claude-code).
