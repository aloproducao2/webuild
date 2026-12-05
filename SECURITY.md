# Security policy

## Supported versions

The latest release on the `main` branch receives security fixes. Older tags are provided for
reproducibility but are not actively patched.

## Reporting a vulnerability

Please do **not** open a public issue for security problems. Use GitHub's private vulnerability
reporting:

1. Go to the repository's **Security** tab.
2. Click **Report a vulnerability**.
3. Include affected version, reproduction steps, and impact.

You can expect an initial response within a few days. We will coordinate a fix and a disclosure
timeline with you.

## Threat model

webuild is **local-first**. The main trust boundaries are:

- **AI engines.** API keys are stored only on the user's machine (`~/.webuild/settings.json`). They
  are sent only to the chosen provider. The local HTTP API returns masked keys, never the full value.
  Environment variables (`DEEPSEEK_API_KEY`, `OPENROUTER_API_KEY`, `ANTHROPIC_API_KEY`) are read as a
  fallback and are never written to disk by the app.
- **Local server.** The UI server binds to `127.0.0.1`. Requests coming through a tunnel are treated
  as external and restricted to public room/hub routes; settings, project files, keys and host actions
  return `403`.
- **Agent tooling.** The API engine can write files inside the project and run the project's test
  command. It cannot write to `.git/`, `target/` or `.webuild/`, and it cannot escape the project root.
- **GitHub Actions.** The generated workflow runs with `permissions: contents: read`, receives no AI
  keys, and deliberately avoids `pull_request_target`. The gate executes PR code on an ephemeral
  runner without access to the maintainer's machine or keys.
- **Supply chain.** The CLI currently has no third-party Rust dependencies and uses the system `curl`
  for HTTP. The desktop shell uses `tao`/`wry` to embed the platform WebView2 runtime.

## Known limitations

- The Windows executables are currently **unsigned**; SmartScreen may warn.
- The GitHub CI workflow runs on Windows only.
- AI-generated changes are verified by tests, but tests can still miss product-level issues. Review and
  manual testing remain important for sensitive areas (e.g., live media/WebRTC).

## Hardening checklist for users

- Prefer environment variables or a local secret manager for API keys.
- Review `webuild.toml` and the generated `.github/workflows/webuild.yml` before publishing.
- Keep the app and the CI binary updated from official releases.
- Never run `webuild` with elevated privileges.
