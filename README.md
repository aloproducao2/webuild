<p align="center">
  <img src="docs/ui-desktop.png" alt="webuild desktop studio" width="720" />
</p>

<h1 align="center">webuild</h1>

<p align="center"><strong>Describe the app. Any AI builds it. Tests decide what ships.</strong></p>

<p align="center"><a href="README.md">English</a> · <a href="README.pt-BR.md">Português (Brasil)</a></p>

<p align="center">
  <a href="https://github.com/aloproducao2/webuild/actions/workflows/ci.yml"><img src="https://github.com/aloproducao2/webuild/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/aloproducao2/webuild/releases"><img src="https://img.shields.io/github/v/release/aloproducao2/webuild?color=5eead4" alt="Release" /></a>
  <img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="AGPL-3.0" />
  <img src="https://img.shields.io/badge/rust-1.75%2B-b7410e?logo=rust" alt="Rust" />
  <img src="https://img.shields.io/badge/platform-Windows-0078D6?logo=windows" alt="Windows" />
  <img src="https://img.shields.io/badge/AI--native-agents%20welcome-818cf8" alt="AI-native" />
</p>

**webuild is an AI-native app studio with a TDD gate.** You describe the problem; any AI engine
(DeepSeek, OpenRouter, Claude, Claude Code, Codex) builds the app with tests; and nothing reaches
`main` unless it passes a verifiable gate.

The AI era does not need more code generators. It needs a **trust layer** for the code they produce.
webuild is that layer: spec IDs, tests written first, a red-proof check that rejects placeholder tests,
and a GitHub workflow where the same gate is a required status check.

```text
idea → spec (FC-001) → failing test (@spec: FC-001) → implementation → gate → merge
```

## Why webuild

AI can write a whole app in minutes. What it cannot do is **prove** the app works, avoid regressions,
or coordinate with other people and other AIs safely.

- **Quality is enforced, not promised.** The gate runs real tests, checks every spec ID is covered,
  and re-runs new tests against the previous code. If a test passes without the implementation, it is
  rejected — even if an AI wrote it.
- **Bring your own AI.** Local-first by default. Use API engines or a CLI agent; keys never leave your
  machine.
- **Collaboration that scales.** A Pull Request is a proposal. GitHub Actions runs the gate. The
  required `gate` check plus auto-merge means only green changes land.
- **Built for humans who are not developers.** A desktop app, plain-language setup, a team of
  specialists, and no terminal required.

## Features

| | |
|---|---|
| **Desktop studio** | Native window (WebView2) with splash, embedded local server, no console. |
| **TDD gate** | G1 tests · G2 spec coverage · G3 red-proof (tests must fail on the base). |
| **AI engines** | DeepSeek, OpenRouter, Claude (Anthropic API) and CLI agents like Claude Code. |
| **Agent team** | 9 specialists (Maestro, Builder, Tester, Critic, Architect, Designer, Streamer, Narrator, Guardian) with real delegation. |
| **AI setup assistant** | Detects runtimes, CLIs and API keys, then tests the connection. |
| **GitHub collaboration** | `publish`, PR = proposal, required `gate` check in Actions, auto-merge. |
| **Live rooms** | Share a temporary public link (Cloudflare tunnel) for real-time co-building. |
| **Skills for AIs** | Portable `SKILL.md` packs so any agent can learn the method. |
| **Local-first** | Projects are plain git repos; everything works offline. |
| **Multilingual** | English, Portuguese (pt-BR) and Spanish UI, auto-detected with a one-click switcher. |

## Screenshots

| Studio | AI setup |
|---|---|
| ![Studio](docs/ui.png) | ![Setup](docs/ui-setup.png) |

| Agent team | GitHub collaboration |
|---|---|
| ![Team](docs/ui-team.png) | ![GitHub](docs/ui-github.png) |

> The UI ships in **English**, **Portuguese (pt-BR)** and **Spanish**, auto-detected from the browser
> and switchable at any time (PT / EN / ES selector). The method and the gate are language-agnostic;
> AI answers and gate reports follow the selected language.

## Languages

| English | Español |
|---|---|
| ![English UI](docs/ui-en.png) | ![Spanish UI](docs/ui-es.png) |

Portuguese screenshot: [docs/ui-pt.png](docs/ui-pt.png). The selector sits in the top bar; the choice
is remembered per browser and applies to the gate, the setup assistant and AI prompts.

## Quick start

Download the latest Windows build from [Releases](https://github.com/aloproducao2/webuild/releases):

- **`webuild-app.exe`** — the desktop studio. Double-click it; the AI setup assistant opens on first run.
- **`webuild.exe`** — the CLI for terminals.

```powershell
# create a project (AGPL-3.0 by default; use --license to choose another)
webuild new meu-app --name "My App" --summary "Solves a real problem."

# work with tests + gate
cd meu-app
..\webuild.exe gate

# publish to GitHub and propose a change
..\webuild.exe publish --name meu-app
..\webuild.exe propose --title "FC-002: add search"
```

### Build from source

Requires Rust 1.75+ and Windows for the desktop app (WebView2 runtime is included with modern Edge).

```powershell
git clone https://github.com/aloproducao2/webuild
cd webuild
cargo build --release
# CLI:        target/release/webuild.exe
# Desktop:    target/release/webuild-app.exe
```

## How the gate works

Every behavior needs an ID in `spec/` and a test that cites it:

```rust
// @spec: FC-002
#[test]
fn adds_two_numbers() {
    assert_eq!(somar(2, 3), 5);
}
```

| Gate | What it checks |
|---|---|
| **G1** | The project's test command passes. |
| **G2** | Every spec ID has a test, every `@spec:` maps to a real ID, no untagged test files. |
| **G3** | New tests **fail** against the previous commit (red-proof). A test that passes without the code proves nothing. |
| G4–G7 | Spec drift, independent AI review, security/licensing, human approval — next in the roadmap. |

In GitHub Actions the same binary runs `webuild gate --ci`, comparing the PR against its merge base.
The check is named `gate` and is required before merge.

## GitHub-native collaboration

```text
webuild publish   → creates the repo, pushes code, adds the workflow, enables auto-merge
webuild propose   → runs the gate, opens a PR with evidence, arms auto-merge
```

- **PR = proposal** (diff + spec ID + gate report).
- The workflow has **read-only** repository permissions, no AI keys and never uses `pull_request_target`.
- The `gate` status check is enforced by branch protection; auto-merge squash lands green PRs.
- The gate binary used by CI comes from the latest [webuild release](https://github.com/aloproducao2/webuild/releases/latest)
  (`WEBUILD_CLI_URL` can override it).

## AI engines

| Engine | Type | Default |
|---|---|---|
| DeepSeek | OpenAI-compatible API | `deepseek-chat` |
| OpenRouter | OpenAI-compatible API | any model on OpenRouter |
| Claude | Anthropic Messages API | `claude-sonnet-4-5` |
| Claude Code / Codex / any CLI | local process | configurable command |

Configuration is local (`~/.webuild/settings.json`); the API only ever returns masked keys. Environment
variables (`DEEPSEEK_API_KEY`, `OPENROUTER_API_KEY`, `ANTHROPIC_API_KEY`) are detected automatically.

## Architecture

| Crate / folder | Purpose |
|---|---|
| `crates/webuild-core` | Manifest, project scaffold, spec/test scanning, JSON, reports. |
| `crates/webuild-gate` | Test runner, spec coverage, red-proof (local + CI). |
| `crates/webuild-cli` | CLI, local HTTP server, UI assets, AI engines, team, rooms, tunnel, GitHub forge. |
| `crates/webuild-desktop` | Native desktop shell (tao + wry/WebView2) with embedded server. |
| `kits/broadcast` | Reference architecture for a live-streaming kit. |
| `webuild-skills/` | Portable agent skills and a single copy-paste prompt. |
| `examples/demo-app` | A minimal project with a passing gate. |

The CLI has **zero third-party Rust dependencies**; HTTP calls use the system `curl`. The desktop
shell adds `tao`/`wry` for WebView2.

## Roadmap

See [ROADMAP.md](ROADMAP.md). Highlights:

- [ ] AI review inside PRs (fresh-context reviewers as a required check)
- [ ] Manual-test areas as a blocking check
- [ ] Linux and macOS builds; mobile later
- [ ] BroadcastKit MVP (WebRTC guests + compositor + RTMP)
- [ ] Signed installers and auto-update

## Contributing

Contributions from **humans and AIs** are welcome. The rule is the same for everyone: a spec ID, a
failing test first, and a green gate. Read [CONTRIBUTING.md](CONTRIBUTING.md).

```sh
cargo test             # 32 tests, no network needed
cargo build            # build everything
cargo run -p webuild-cli -- gate --dir examples/demo-app
```

## Security

Local-first, bring-your-own-key, read-only CI. See [SECURITY.md](SECURITY.md) for the threat model and
how to report a vulnerability.

## Usage analytics

**Consent-first.** On first launch the studio asks whether it may send anonymous usage events. Nothing
is sent to Google Analytics before you accept.

- Measurement ID **`G-6B798YQVS1`** (the same property used by CastDeck).
- Events: app open, gate run, project creation, publish/propose. No project content, prompts, keys or
  personal data.
- Change your mind any time in **Settings → Share anonymous usage data** (works immediately).
- Consent is stored locally (`webuild.analytics.consent`); no server-side account is created.
- The local-first core works offline; analytics is best-effort and never blocks the app.
- Privacy details: [docs/PRIVACY.md](docs/PRIVACY.md).

![First-run analytics consent](docs/ui-consent.png)

## License

**GNU Affero General Public License v3.0** — see [LICENSE](LICENSE).
If you run a modified webuild as a network service, the AGPL requires you to offer the corresponding
source to its users.

**Generated projects are AGPL-3.0-only by default** (use `webuild new --license MIT` to choose another
license).

## Acknowledgements

The gate/review philosophy is inspired by [Elephant-Goldfish Model](https://egm.dev), the agent
environment ideas of [REA](https://github.com/morluto/rea), the clean-room workflow of
[Craft Anything](https://github.com/storytold/craft-anything), and the production-tested broadcast
architecture of [CastDeck](https://github.com/aloproducao2/castdeck-local).
