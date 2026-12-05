# Changelog

All notable changes to webuild are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.7.0] — 2026-12-05

### Added

- **First-run analytics consent (LGPD/GDPR).** Google Analytics only loads after the user accepts the
  consent banner; declining stores the choice locally and sends nothing. The Settings toggle now
  applies immediately and can be changed at any time.
- Consent banner in English, Portuguese and Spanish.

### Changed

- **Generated projects now default to AGPL-3.0-only** (`webuild new --license` still allows any other
  license). Existing project manifests are unchanged.
- New-project creation in the UI and CLI uses the same AGPL default.

## [0.6.1] — 2026-12-05

### Changed

- **License is now AGPL-3.0-only**, matching CastDeck. See `LICENSE`.
- CI workflow downloads the gate binary from the latest **webuild** release; the separate
  `webuild-bin` repository was removed. `WEBUILD_CLI_URL` still allows custom mirrors.
- Added **Google Analytics 4** (`G-6B798YQVS1`, same property as CastDeck) with anonymous usage events
  and an opt-out in Settings. See [docs/PRIVACY.md](docs/PRIVACY.md).
- Removed the public demo repository; the GitHub flow is documented in the README and skills.

## [0.6.0] — 2026-12-05

### Added

- **Multilingual app**: English, Portuguese (pt-BR) and Spanish UI, auto-detected from the browser with a
  PT/EN/ES selector. The choice is stored locally and applied to the interface.
- **Localized gate and setup assistant**: stage titles, statuses, details and diagnostics follow the
  selected language (`webuild gate --lang en`, `?lang=` and request `lang` fields).
- **AI follows the language**: prompts and engine instructions make the model answer in the selected
  language, including explanations and summaries.
- English/Spanish documentation screenshots.

### Changed

- Settings now persist the language preference alongside engines.
- Team names, roles and taglines are localized in the interface.

## [0.5.1] — 2026-12-05

### Fixed

- Portable path test: the core test suite now passes on Linux as well as Windows (CI).
- Removed an unused workspace manifest field that produced a Cargo warning.

## [0.5.0] — 2026-12-05

### Added

- **GitHub-native collaboration.** `webuild publish` creates the repository, pushes the code, installs
  a GitHub Actions workflow, enables auto-merge and configures branch protection requiring the `gate`
  check. `webuild propose` runs the gate, opens a Pull Request as a proposal and arms auto-merge.
- **CI mode for the gate.** `webuild gate --ci` compares the PR against its merge base and runs the
  red-proof against the base commit, so placeholder tests are rejected in CI as well as locally.
- **GitHub panel in the desktop UI** (publish, propose, open proposals) plus `webuild prs` and
  `webuild github` commands.
- CI and release workflows for the project itself, issue templates, PR template, Dependabot.

### Changed

- Repository presentation, documentation and community files are in English. The Brazilian Portuguese
  README is kept at [README.pt-BR.md](README.pt-BR.md).
- The gate binary used by CI is distributed from a dedicated release channel.

## [0.4.1] — 2026-11-23

### Added

- **AI setup assistant** (`✨`): detects WebView2, Git, curl, Node, cloudflared and local agent CLIs,
  reuses API keys from `DEEPSEEK_API_KEY` / `OPENROUTER_API_KEY` / `ANTHROPIC_API_KEY`, and tests the
  selected engine with a minimal request.
- **Simplified UI**: a 58 px icon rail with expandable panels; project files are no longer shown by
  default.
- Static Windows binaries (no VC++ runtime dependency) and a double-click-friendly launcher.

## [0.4.0] — 2026-11-23

### Added

- **Native desktop app** (`webuild-app.exe`): WebView2 window with splash screen, embedded local server,
  "running" title and clean shutdown when the window closes.
- Workspace restructured so the server is a library shared by the CLI and the desktop shell.

## [0.3.1] — 2026-11-23

### Fixed

- Double-clicking the executable now opens the studio instead of printing help and exiting.
- Windows release built with a static CRT and a launcher script.

## [0.3.0] — 2026-11-23

### Added

- **Agent team**: nine specialists with personalities (Maestro, Builder, Tester, Critic, Architect,
  Designer, Streamer, Narrator, Guardian) and real delegation via `ask_specialist`.
- Personalization: nickname, playful/serious tone, avatars and colors.

## [0.2.0] — 2026-11-23

### Added

- **API engines**: DeepSeek, OpenRouter and Claude (Anthropic), with a tool loop (list/read/write files,
  run the gate) and local encrypted-free key storage in `~/.webuild/settings.json`.
- **Collaboration rooms** with a temporary public link through a Cloudflare tunnel, restricted external
  access, shared gate status and messages.
- Web UI: engine selector, settings, share modal and room/hub pages.

## [0.1.0] — 2026-11-23

### Added

- Initial release: Rust workspace (`webuild-core`, `webuild-gate`, `webuild-cli`), project scaffolding
  (`webuild new`), the TDD gate (tests, spec coverage, red-proof), `webuild explain`, local web UI,
  portable agent skills, BroadcastKit reference docs and a demo project.
