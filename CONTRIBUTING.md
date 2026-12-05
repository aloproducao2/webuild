# Contributing to webuild

Thanks for helping build a trust layer for AI-generated software. Contributions from **humans and AIs**
are equally welcome — the rules below apply to everyone.

## The one rule

> **No behavior ships without a failing test first and a green gate.**

Every change follows the same cycle:

1. **Spec** — create or update `spec/comportamento/FC-00X-name.md` with an explicit `**ID:** FC-00X`.
   New behavior gets a new ID; bug fixes reuse the existing ID.
2. **Test** — write the test first and cite the ID:

   ```rust
   // @spec: FC-002
   #[test]
   fn adds_two_numbers() {
       assert_eq!(somar(2, 3), 5);
   }
   ```

3. **Red** — run the tests and confirm the new test fails.
4. **Implement** — the smallest change that makes it pass without breaking existing tests.
5. **Gate** — run `webuild gate` until it prints `PRONTO` / `READY`.
6. **Propose** — open a small PR (≤ ~400 lines) with the spec ID and the gate evidence.

## Development setup

```sh
git clone https://github.com/aloproducao2/webuild
cd webuild
cargo test                 # 32 tests, no network required
cargo build --release      # CLI + desktop app
cargo run -p webuild-cli -- gate --dir examples/demo-app
```

Useful commands:

```sh
cargo run -p webuild-cli -- new ../my-app --name "My App" --summary "Solves X."
cargo run -p webuild-cli -- gate --dir ../my-app
cargo run -p webuild-cli -- ui --root ..
```

The CLI has **zero third-party Rust dependencies**. Please keep it that way unless there is a strong
reason; the desktop shell may use crates.

## Commit style

Conventional commits, scoped by spec when relevant:

```text
feat(FC-002): add search by tag
fix(FC-001): handle empty input
docs: document the GitHub flow
```

## Pull requests

- Keep PRs small and focused.
- Include the local gate output (or a screenshot of the gate panel).
- Link the spec ID(s) touched.
- CI runs the same gate with `webuild gate --ci`; the required check is named `gate`.
- If you used an AI assistant, say so — it is expected and welcome, but **you** own the result.

## Reporting bugs and proposing features

Use the issue templates. For security issues, follow [SECURITY.md](SECURITY.md) instead of opening a
public issue.

## Code of conduct

By participating you agree to the [Code of Conduct](CODE_OF_CONDUCT.md).
