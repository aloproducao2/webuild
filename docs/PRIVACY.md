# Privacy

webuild is local-first. Your projects, files and API keys stay on your machine. This page explains the
small amount of data that can leave it.

## Usage analytics (optional, consent-first)

The studio loads **Google Analytics 4** with measurement ID **`G-6B798YQVS1`** — the same property used
by CastDeck — to understand adoption and prioritize the roadmap.

**Nothing is sent until you accept.** On first launch a consent banner asks whether anonymous usage
data may be collected. You can accept, decline, or change the choice later in Settings. The decision is
stored only on your machine (`webuild.analytics.consent`).

Events sent:

- `app_open` (language, desktop vs browser)
- `gate_run` (pass/fail, number of gates)
- `project_created`
- `publish` / `propose` (GitHub collaboration actions)

Not sent: project names, file contents, prompts, AI responses, API keys, tokens, room messages, IP
anonymization is requested from GA4.

### How to disable

1. Open **Settings → Share anonymous usage data** and uncheck it — it applies immediately.
2. Or clear/deny in the first-run consent banner.
3. Or run in the browser console: `localStorage.setItem('webuild.analytics.consent', '0')`.
4. Or block `googletagmanager.com` / `google-analytics.com` at the network level.

The preference is stored locally and applies from the next page load.

## What never leaves your computer

- API keys (`~/.webuild/settings.json`; the local API returns masks only).
- Project files and specs.
- AI prompts and responses — sent only to the provider you configured.
- Room messages — sent only through the local server/tunnel you started.
- GitHub tokens — used by the local `gh` CLI, never stored by webuild.

## Third parties

| Service | When | Purpose |
|---|---|---|
| Google Analytics 4 | Every studio page load, if enabled | Anonymous usage metrics |
| Your AI provider (DeepSeek/OpenRouter/Anthropic/…) | Only when you chat | Model responses |
| GitHub | Only after `publish`/`propose` | Repositories, PRs, checks |
| Cloudflare | Only while a public room link is active | Tunnel for the room |

## Contact

Open an issue at <https://github.com/aloproducao2/webuild> or use the Security tab for sensitive
reports.
