# Contributing to Hastr

Issues and pull requests are welcome at https://github.com/mervancanturk/hastr.

- **Bugs:** open an issue with your Hastr version (`hastr --version`), OS and
  what happened. Remove secrets from logs and screenshots.
- **Changes:** keep them small and focused, and add a test in the existing
  style (Rust tests next to the code, JavaScript tests in `scripts/*.test.ts`).
  Run `cargo test -p herdr-app` and `bun test scripts` before you open a pull request.
- **Changes to Herdr's files** are marked with a `HATTR:` note so upstream
  merges stay easy. Release notes go in [CHANGELOG.md](CHANGELOG.md).
- **Releasing** is the maintainer's job: [docs/RELEASING.md](docs/RELEASING.md).
- Upstream's own developer guide, kept for reference:
  [docs/upstream/](docs/upstream/).

Report vulnerabilities privately, see [SECURITY.md](SECURITY.md).
