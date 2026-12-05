# Roadmap

webuild's goal is to be the **trust layer for AI-built software**: anyone can build, any AI can
contribute, and tests decide what ships. This roadmap is ordered by impact, not by ease.

## Now (v0.5)

- [x] Local TDD gate with red-proof
- [x] AI engines (APIs + CLI) and an agent team with delegation
- [x] Desktop studio, AI setup assistant, simplified UI
- [x] GitHub collaboration: publish, PR = proposal, required `gate` check, auto-merge
- [x] Collaboration rooms with a temporary public link

## Next

- [ ] **AI review inside PRs.** Fresh-context reviewers read only the diff, the spec and the tests and
  post a formal review. Runs without executing PR code.
- [ ] **Manual-test checks.** Sensitive areas (WebRTC call, security) require owner approval before
  merge, recorded in the PR.
- [ ] **Gate G4–G7 on the server:** spec drift, independent review, security/licensing, human approval.
- [ ] **`webuild review`** command for local and CI review.
- [ ] **Signed installers and auto-update** (MSI/NSIS, code signing, delta updates).
- [ ] **Linux and macOS builds** for the CLI and desktop app.

## Later

- [ ] **BroadcastKit MVP**: WebRTC guest + compositor + RTMP output inside the studio.
- [ ] **PodcastKit** and media templates for artists and creators.
- [ ] **Self-hostable hub** for teams that cannot use GitHub (GitLab/Gitea adapters, federation).
- [ ] **Mobile**: companion app for rooms and reviewing proposals.
- [ ] **Marketplace** for verified skill packs and kits.
- [x] Multilingual UI (English, Portuguese, Spanish) and localized gate/setup
- [ ] **More languages** (French, German, Japanese) and localized project templates
- [ ] **Marketplace** for verified skill packs and kits

## Guiding principles

1. Simplicity first: three files per project, four steps per contribution.
2. The gate decides, not the reviewer's reputation.
3. Bring your own AI; no lock-in to a model or a forge.
4. Local-first; the cloud is optional convenience.
5. Cross-platform by construction, not by afterthought.

See [CHANGELOG.md](CHANGELOG.md) for what has shipped.
