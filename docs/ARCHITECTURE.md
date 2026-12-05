# Architecture

webuild is a Rust workspace with a local-first server and three surfaces (desktop app, CLI, and an
MCP-friendly HTTP API). It has no third-party Rust dependencies in the core path; the desktop shell adds
`tao`/`wry` for WebView2.

```text
┌──────────────────────────── desktop app (WebView2) ────────────────────────────┐
│  HTML/CSS/JS studio (embedded assets)                                          │
└───────────────────────────────┬────────────────────────────────────────────────┘
                                │ HTTP (localhost)
┌───────────────────────────────▼────────────────────────────────────────────────┐
│ webuild-cli: local server, engines, rooms, tunnel, GitHub forge                │
│  ├─ engines (OpenAI-compatible / Anthropic) ──► provider APIs                  │
│  ├─ CLI agents (Claude Code, Codex, ...)                                       │
│  ├─ collaboration rooms ──► Cloudflare tunnel (optional)                       │
│  └─ GitHub forge (gh CLI) ──► repos, PRs, checks, auto-merge                   │
└───────────────────────────────┬────────────────────────────────────────────────┘
                                │ library calls
┌───────────────────────────────▼────────────────────────────────────────────────┐
│ webuild-core: manifest, scaffold, spec/test scanning, JSON, reports            │
│ webuild-gate: test runner, spec coverage, red-proof (local + CI)               │
└────────────────────────────────────────────────────────────────────────────────┘
```

## Crates

| Crate | Responsibility |
|---|---|
| `webuild-core` | `webuild.toml` parsing, project scaffolding, spec IDs, test annotations, JSON, paths, command execution with timeout, gate report model. |
| `webuild-gate` | Runs the project's test command, validates spec coverage, and proves the red state by copying new tests onto a git worktree of the base commit. `--ci` compares against the PR merge base. |
| `webuild-cli` | CLI (`new`, `test`, `gate`, `explain`, `ui`, `publish`, `propose`, `prs`, `github`), the local HTTP server and UI assets, AI engines, agent team, rooms, tunnel and GitHub forge. |
| `webuild-desktop` | Native window (WebView2) with splash screen. Starts the server in-process, waits for the health probe, then loads the UI. |

## Data and state

- **Project**: a normal git repository with `webuild.toml`, `spec/`, tests and documentation.
- **Local app state**: `~/.webuild/settings.json` (engines and keys), `~/.webuild/rooms.json` (rooms),
  `~/.webuild/bin/` (optional cloudflared). Nothing is sent to a webuild server — there isn't one.
- **Evidence**: gate reports are produced locally and included in PR bodies; in CI the same binary runs
  the same gate.

## The gate

```text
G1  test command passes
G2  spec IDs ↔ tests are consistent (every ID tested, every @spec real, no untagged test files)
G3  red-proof: new tests fail against the base commit
G4–G7 (roadmap) drift, independent review, security/license, human approval
```

Red-proof is implemented with `git worktree`: a temporary checkout of the base commit receives only the
new/changed test files and runs the project's test command. Passing there means the test proves nothing
and the proposal is rejected.

## Security boundaries

- The local server binds to `127.0.0.1`; tunneled traffic is detected via peer address, forwarded
  headers and `Host`, and is restricted to public room/hub routes.
- AI keys are local; the API returns masks only. The engine's file tools are restricted to the project
  root and cannot touch `.git/`, `target/` or `.webuild/`.
- GitHub Actions runs with `contents: read`, no secrets, and no `pull_request_target`.
