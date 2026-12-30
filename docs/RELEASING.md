# Releasing Hastr

Releases are built by `.github/workflows/hastr-release.yml` on GitHub-hosted
runners, only from a pushed `hastr-v<version>` tag or a manual run by the
owner. Never a pull request.

1. Bump `HATTR_VERSION` and the constant in `src/update_notes.rs`, add the
   section to `HATTR_CHANGELOG.md`. Commit, push `main`.
2. `git tag hastr-v<version> && git push origin hastr-v<version>`.
3. Watch: `gh run watch` / `gh run view`. The release is a PRE-release and is
   published as soon as Linux x86_64 and the gate are done; macOS, Linux arm
   and Windows are added to the same release when they finish.

Publishing is idempotent: `scripts/publish-release` uploads to the SAME release
with `--clobber`, merges the assets already there, and regenerates
`SHA256SUMS` and `hattr-latest.json` (the manifest installed Hastrs read:
`{version, targets: {"<os>-<arch>": {url, sha256}}}`) over all of them.
To build again against an existing release (GitHub cancels runs queued for
more than 24 hours):

    gh workflow run hastr-release -f tag=hastr-v0.1.0-beta.3

(`-f targets=macos|linux|windows` builds one platform.)

## Installing and updating

- Primary: `curl -fsSL https://raw.githubusercontent.com/mervancanturk/hastr/main/scripts/get-hastr | sh`
  installs to `~/.local/share/hastr`; Hastr then updates itself from the GitHub
  releases (pre-releases included).
- Alternative: the `.deb` (`sudo apt install ./hastr_<version>_amd64.deb`). It
  lives in root's `/opt/hastr`, so it does NOT update itself: only a newer
  `.deb` updates it.

## Optional fallback: the maintainer's own runner

If GitHub-hosted runners are stuck, Linux x86_64 can be built by hand
(`cargo build --release` as the workflow does, `scripts/package-hattr`,
`scripts/package-deb`, `scripts/publish-release`) or on a self-hosted runner
(label `hastr-linux`, installed in `~/actions-runner-hastr`, service
`hastr-runner`, helper `~/bin/hastr-runner on|off|status`). It stays OFF
except when used: with it off, nothing can run on that machine. To use it,
change `runs-on` of `gate` and `app-linux-x86_64` to
`[self-hosted, hastr-linux]` for that run, never for pull requests.

Remove the runner for good: `hastr-runner off`, then in
`~/actions-runner-hastr`: `./config.sh remove --token <token from
gh api -X POST repos/mervancanturk/hastr/actions/runners/remove-token>`,
delete the folder and `~/.config/systemd/user/hastr-runner.service`.

Never set `HERDR_APP_RELEASE` (upstream telemetry). Builds are unsigned (beta).
