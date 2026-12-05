# webuild-skills

Habilidades portáveis para dar a **qualquer IA** (DeepSeek Harness, Claude Code, Codex, Gemini,
agentes locais) o método **webuild** de construção de software:

> **spec → teste → implementação → gate**. Só sobe o que passa no TDD.

Este diretório foi feito para virar um repositório independente. Ele não depende do código do webuild:
basta copiar as pastas de skill para o diretório de skills do seu agente, ou colar o prompt consolidado
no contexto. Depois disso, a IA sabe criar projeto, escrever spec com IDs, escrever teste antes do código,
rodar o gate, interpretar falhas e explicar o funcionamento do projeto.

## O que tem aqui

| Caminho | Para quê |
|---|---|
| `skills/webuild-builder/` | Criar e evoluir um app pelo método webuild |
| `skills/webuild-gate/` | Rodar e interpretar o gate TDD (G1–G7, prova do vermelho) |
| `skills/webuild-engines/` | Configurar motores de IA por API (DeepSeek, OpenRouter, Claude) e CLI |
| `skills/webuild-team/` | Equipe de subagentes por área, com delegação e personalidade |
| `skills/webuild-github/` | Colaboração via GitHub: PR = proposta, gate no CI e auto-merge |
| `skills/webuild-hub/` | Salas colaborativas ao vivo e link público por túnel Cloudflare |
| `skills/webuild-broadcast/` | Arquitetura de broadcast ao vivo (herdada do CastDeck) |
| `skills/webuild-skill-authoring/` | Criar skills baratas, testáveis e organizadas |
| `skills/webuild-release/` | Validar → compilar → publicar → conferir |
| `skills/webuild-public-mirror/` | Espelho público limpo, sem segredos e por allowlist |
| `skills/webuild-collab/` | Contribuir em projeto coletivo com tarefas, propostas e revisão |
| `prompts/webuild-prompt-unico.md` | Tudo em um prompt para IAs sem suporte a skills |
| `INSTALL.md` | Como instalar em cada tipo de agente |
| `webuild.skills.json` | Manifesto (nome, versão, arquivos) |

## Instalação rápida

1. **Com suporte a Agent Skills** (DeepSeek Harness, Claude Code, Codex...): copie `skills/*` para a
   pasta de skills do agente (no DSH: `~/.agents/skills/`; no projeto: `.agents/skills/`).
2. **Sem suporte a skills:** cole o conteúdo de `prompts/webuild-prompt-unico.md` como instruções de
   sistema/projeto.
3. **Em qualquer caso:** instale a CLI `webuild` (veja o README do webuild) — as skills assumem
   `webuild gate` disponível. Sem a CLI, dá para rodar `cargo test` manualmente e seguir as regras.

## Regra de ouro

A IA não decide que o código está pronto. **O gate decide.** Teste que passa sem a implementação é
reprovado pela prova do vermelho — e isso vale para todo mundo, humano ou IA.

## Licença

AGPL-3.0-only. Veja `LICENSE`.
