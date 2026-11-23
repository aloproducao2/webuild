# webuild

**Estúdio de apps com TDD.** Uma pessoa descreve o problema, a IA constrói com testes, e o mundo melhora
o app — só sobe o que passa no gate.

> Status: **v0.1 — fundação funcionando**. CLI + gate local com prova do vermelho + interface web local
> + repositório de skills portáveis + kit de broadcast. O hub colaborativo (propostas, fila de merge,
> revisores) é o próximo passo.

![interface do webuild](docs/ui.png)

## O que já funciona

| Recurso | Estado |
|---|---|
| `webuild new` — cria projeto com spec, teste e docs | ✅ |
| `webuild gate` — G1 testes, G2 spec × testes, G3 prova do vermelho | ✅ |
| `webuild explain` — mapa do projeto | ✅ |
| `webuild ui` — interface local (chat + arquivos + gate) | ✅ |
| `webuild-skills/` — 7 skills portáveis + prompt único | ✅ |
| `kits/broadcast/` — arquitetura de estúdio de live | ✅ documentado |
| Agente externo por CLI (BYO-AI) na interface | ✅ configurável |
| Hub colaborativo (propostas, revisores, fila) | ⏳ próximo |
| Android / Tauri / release assinada | ⏳ próximo |

## Começar

```sh
# build (Rust 1.75+; sem dependências externas)
cargo build --release

# criar um app
target/release/webuild new meu-app --name "Meu App" --summary "Resolve X."

# testar e rodar o gate
cd meu-app
../target/release/webuild test
../target/release/webuild gate

# interface local
cd ..
target/release/webuild ui --root .
```

A interface abre em `http://127.0.0.1:4317` (use `--port` se ocupado).

## O gate em 30 segundos

```
✓ G1 Testes            — o comando de teste do projeto passa
✓ G2 Comportamento     — todo ID de spec tem teste com @spec:, e vice-versa
✓ G3 Prova do vermelho — os testes novos FALHAM na versão anterior
– G4–G7                — deriva, revisão independente, segurança e humano (no hub)
```

A prova do vermelho é o que impede teste de fachada: o gate copia os testes novos para uma worktree do
commit anterior e roda. Se passarem sem a implementação, a proposta é reprovada.

```text
$ webuild gate
✗ Prova do vermelho — FALHOU
   os 1 teste(s) novo(s) passam mesmo sem a implementação — eles não provam a mudança.
```

## Interface

A interface é um harness local (HTML/CSS/JS embutidos, servidos pelo binário Rust):

- **chat** com o agente (se houver CLI configurada) ou **prompt copiável** para colar na sua IA;
- **arquivos** e **specs** do projeto;
- **gate ao vivo**, com detalhe de cada porta;
- **criar app** em um formulário (nome + problema);
- **configurações** para comando do agente (ex.: `claude -p "{prompt}"`).

Sem agente configurado, o modo manual mostra o prompt completo com o contexto do projeto — a sua IA
trabalha na pasta e você roda o gate.

## Skills portáveis (`webuild-skills/`)

Um repositório de habilidades para copiar e colar nas IAs:

- `webuild-builder` — criar e evoluir apps pelo método;
- `webuild-gate` — rodar e interpretar o gate;
- `webuild-broadcast` — arquitetura de live local-first;
- `webuild-skill-authoring` — criar skills baratas e testáveis;
- `webuild-release` / `webuild-public-mirror` — publicar sem vazar;
- `webuild-collab` — contribuir em projeto coletivo;
- `prompts/webuild-prompt-unico.md` — tudo em um prompt para IAs sem suporte a skills.

Instalação em `webuild-skills/INSTALL.md`.

## Broadcast

`kits/broadcast/` traz a arquitetura herdada do CastDeck: estrela P2P sem SFU, compositor, mesa
PVW/PGM, saída RTMP/SRT, TURN e túnel, retorno de convidado, legenda em worker separado, e2e e armadilhas.
É a base para apps de áudio/vídeo/live do webuild.

## Estrutura do repositório

```
crates/
  webuild-core/   manifesto, scaffold, specs, testes, JSON, relatórios
  webuild-gate/   testes, cobertura de spec, prova do vermelho
  webuild-cli/    CLI + servidor local + interface (ui/)
kits/broadcast/   arquitetura pronta de estúdio de live
examples/demo-app/ projeto de exemplo com gate passando
webuild-skills/   skills portáveis para IAs
PLANO.md          plano de produto e arquitetura (v0.2)
```

## Desenvolvimento

```sh
cargo test              # testes do workspace
cargo build             # binário em target/debug/webuild
webuild gate --dir examples/demo-app
```

Sem dependências externas: o build é rápido e funciona offline.

## Licença

MIT — veja `LICENSE`. O kit de broadcast referencia o CastDeck (AGPL-3.0-only com opção comercial);
código derivado deve respeitar a licença de origem.
