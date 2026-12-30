# Releasing Hastr

Releases are built by `.github/workflows/hastr-release.yml`, only from a pushed
`hastr-v<version>` tag or a manual run by the owner. Never a pull request.
Linux x86_64 (and the server gate) build on the maintainer's own runner
(label `hastr-linux`, installed in `~/actions-runner-hastr`, service
`hastr-runner`, helper `~/bin/hastr-runner`). It stays OFF except while a
version is cut: with it off, nothing can run on that machine.

1. Bump `HATTR_VERSION` and the constant in `src/update_notes.rs`, add the
   section to `HATTR_CHANGELOG.md`. Commit, push `main`.
2. `hastr-runner on` (starts the service, waits until GitHub shows it online).
3. `git tag hastr-v<version> && git push origin hastr-v<version>`.
4. Watch: `gh run watch` / `gh run view`. The release is a PRE-release and is
   published as soon as Linux x86_64 is done; macOS, Linux arm and Windows
   (GitHub-hosted runners) are added to it when they finish.
5. `hastr-runner off` (stops it, waits until offline).

Remove the runner for good: `hastr-runner off`, then in
`~/actions-runner-hastr`: `./config.sh remove --token <token from
gh api -X POST repos/mervancanturk/hastr/actions/runners/registration-token>`,
delete the folder and `~/.config/systemd/user/hastr-runner.service`.

Never set `HERDR_APP_RELEASE` (upstream telemetry). Builds are unsigned (beta).
