# webuild

[English](README.md) Â· PortuguÃªs (Brasil)

**EstÃºdio de apps com TDD.** Uma pessoa descreve o problema, a IA constrÃ³i com testes, e o mundo
melhora o app â€” sÃ³ sobe o que passa no gate.

> Status: **v0.6.0 â€” multilÃ­ngue (pt-BR, English, EspaÃ±ol)**. AlÃ©m da interface em trÃªs idiomas, o
> gate, o assistente e os prompts da IA seguem o idioma escolhido; colaboraÃ§Ã£o via GitHub, app desktop,
> equipe de subagentes e salas ao vivo continuam.
> app desktop nativo, interface simplificada, assistente de IA, motores por API, equipe de subagentes,
> hub de salas ao vivo e **GitHub**: publicar, PR = proposta, check `gate` obrigatÃ³rio e auto-merge.
> O prÃ³ximo passo Ã© revisÃ£o por IA no PR e o gate remoto G4â€“G7.

![Interface do webuild](docs/ui-pt.png)

## O que jÃ¡ funciona

| Recurso | Estado |
|---|---|
| **App desktop nativo** (`dist\webuild-app.exe`) â€” janela prÃ³pria, splash e servidor embutido | âœ… |
| ExecutÃ¡vel Windows x64 estÃ¡tico (`dist\webuild.exe`, CLI) | âœ… |
| `webuild new` â€” cria projeto com spec, teste e docs | âœ… |
| `webuild gate` â€” G1 testes, G2 spec Ã— testes, G3 prova do vermelho | âœ… |
| `webuild explain` â€” mapa do projeto | âœ… |
| `webuild ui` â€” interface local (chat + arquivos + gate) | âœ… |
| Motores por API: **DeepSeek**, **OpenRouter**, **Claude (Anthropic)** com loop de ferramentas | âœ… |
| Agente CLI local (Claude Code/Codex/...) via comando configurÃ¡vel | âœ… |
| Hub colaborativo: salas, chat, gate compartilhado | âœ… |
| Link pÃºblico temporÃ¡rio por **tÃºnel Cloudflare** | âœ… |
| **GitHub**: publicar, proposta = PR, check `gate` obrigatÃ³rio e auto-merge | âœ… |
| Gate rodando no GitHub Actions com prova do vermelho contra a base do PR | âœ… |
| Acesso externo restrito (visitante sÃ³ vÃª sala e hub) | âœ… |
| **Equipe de subagentes** por Ã¡rea, com delegaÃ§Ã£o real (Maestro â†’ especialista) | âœ… |
| **Assistente de IA**: detecta runtime, CLIs e chaves do ambiente, e testa a conexÃ£o | âœ… |
| Interface simplificada: barra de Ã­cones + painÃ©is expansÃ­veis (arquivos sob demanda) | âœ… |
| Interface em **portuguÃªs, inglÃªs e espanhol** (detecta o navegador e troca na hora) | âœ… |
| PersonalizaÃ§Ã£o: apelido, tom divertido/sÃ©rio, avatares e cores por especialista | âœ… |
| `webuild-skills/` â€” 11 skills portÃ¡veis + prompt Ãºnico | âœ… |
| `kits/broadcast/` â€” arquitetura de estÃºdio de live | âœ… documentado |
| RevisÃ£o por IA no PR e gate remoto G4â€“G7 | â³ prÃ³ximo |
| Android / Tauri / release assinada | â³ prÃ³ximo |

## ComeÃ§ar

```sh
# build (Rust 1.75+; sem dependÃªncias externas; usa curl do sistema para HTTP)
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

# publicar no GitHub e abrir uma proposta (PR)
target/release/webuild publish --name meu-app
# ...edite o projeto...
target/release/webuild propose --title "FC-002: adiciona X"
```

A interface abre em `http://127.0.0.1:4317` (use `--port` se ocupado).

**No Windows, sem terminal:**
- duplo clique em **`dist\webuild-app.exe`** â†’ abre o **app desktop** (janela prÃ³pria, com splash e
  tÃ­tulo "webuild â€” rodando"; o servidor embutido para quando vocÃª fecha a janela);
- ou duplo clique em **`iniciar-webuild.bat`** â†’ o mesmo app, usando a pasta do repositÃ³rio como raiz
  de projetos;
- **`dist\webuild.exe`** continua sendo o CLI para terminal (`new`, `gate`, `ui`, ...).

Na primeira vez, o **assistente âœ¨** abre sozinho para configurar a sua IA (ver abaixo).

O `.exe` Ã© **estÃ¡tico** (nÃ£o depende de runtime VC++) e **nÃ£o Ã© assinado**: o SmartScreen pode pedir
"Mais informaÃ§Ãµes â†’ Executar assim mesmo". Para o link pÃºblico de colaboraÃ§Ã£o, o `cloudflared` precisa
estar no PATH ou em `%USERPROFILE%\.webuild\bin\`.

## App desktop

`dist\webuild-app.exe` Ã© o programa de verdade: janela nativa (WebView2), splash "Preparando seu
estÃºdioâ€¦", tÃ­tulo "webuild â€” rodando" e o servidor embutido â€” sem console e sem abrir navegador.
Ao fechar a janela, tudo encerra.

![App desktop do webuild](docs/ui-desktop.png)

Requisito: Windows 10/11 com o runtime **WebView2** (jÃ¡ vem com o Edge moderno). Se faltar, instale em
<https://developer.microsoft.com/microsoft-edge/webview2/>.

## Assistente de configuraÃ§Ã£o de IA

O webuild nÃ£o assume que vocÃª jÃ¡ tem tudo instalado. O assistente **âœ¨** (abre na primeira vez ou pelo
botÃ£o âœ¨) faz trÃªs coisas:

1. **Verifica o computador**: runtime do app, Git, curl, Node, cloudflared e agentes CLI (Claude Code,
   Codex, Gemini...), com dica de instalaÃ§Ã£o para o que faltar.
2. **Aproveita o que vocÃª jÃ¡ tem**: se existir `DEEPSEEK_API_KEY`, `OPENROUTER_API_KEY` ou
   `ANTHROPIC_API_KEY` no ambiente, o motor correspondente jÃ¡ fica pronto â€” sem colar chave de novo.
3. **Testa a conexÃ£o**: um pedido mÃ­nimo ao motor escolhido, mostrando "respondeu em X ms" ou o erro
   exato (chave invÃ¡lida, modelo errado, CLI ausente).

![Assistente de configuraÃ§Ã£o de IA](docs/ui-setup.png)

Sem nenhuma IA configurada, a interface continua funcionando em **modo manual** (gera o prompt para
colar no seu agente e depois rodar o gate).

## Interface

A interface Ã© um harness local (HTML/CSS/JS embutidos, servidos pelo binÃ¡rio Rust) desenhado para nÃ£o
assustar:

- **barra de Ã­cones** Ã  esquerda: projetos, arquivos, especificaÃ§Ãµes e equipe. Cada painel abre sÃ³
  quando vocÃª clica (e fecha de novo) â€” **os arquivos nÃ£o ficam Ã  mostra por padrÃ£o**;
- **chat** com o motor ativo, streaming de passos/ferramentas e delegaÃ§Ã£o para especialistas;
- **gate ao vivo** (lateral direita), com o detalhe de cada porta;
- **criar app** em formulÃ¡rio simples (nome + problema);
- **compartilhar** (sala + tÃºnel), **assistente de IA** âœ¨ e configuraÃ§Ãµes âš™ no topo.

## O gate em 30 segundos

```
âœ“ G1 Testes            â€” o comando de teste do projeto passa
âœ“ G2 Comportamento     â€” todo ID de spec tem teste com @spec:, e vice-versa
âœ“ G3 Prova do vermelho â€” os testes novos FALHAM na versÃ£o anterior
â€“ G4â€“G7                â€” deriva, revisÃ£o independente, seguranÃ§a e humano (no hub)
```

A prova do vermelho impede teste de fachada: o gate copia os testes novos para uma worktree do commit
anterior e roda. Se passarem sem a implementaÃ§Ã£o, a proposta Ã© reprovada.

## Motores de IA

ConfiguraÃ§Ã£o em **âš™ â†’ Motores de IA**. A chave fica sÃ³ neste computador
(`~/.webuild/settings.json`), nunca Ã© devolvida pela API (sÃ³ mascarada) e vai apenas para o prÃ³prio
provedor.

| Motor | Tipo | PadrÃ£o |
|---|---|---|
| DeepSeek | API OpenAI-compatÃ­vel | `https://api.deepseek.com`, `deepseek-chat` |
| OpenRouter | API OpenAI-compatÃ­vel | `https://openrouter.ai/api/v1` |
| Claude (Anthropic) | API Messages | `https://api.anthropic.com`, `claude-sonnet-4-5` |
| Claude Code / CLI | processo local | `claude -p "{prompt}"` (ou outro) |

O motor por API roda um **loop de ferramentas** dentro do projeto: listar arquivos, ler, escrever e
rodar o gate. O comportamento Ã© o mesmo do mÃ©todo: spec com ID, teste primeiro com `@spec:`, implementaÃ§Ã£o,
gate. O stream de progresso aparece no chat (passo, ferramenta usada, resultado do gate).

![Motores de IA](docs/ui-engines.png)

Sem chave configurada, a interface continua funcionando em **modo manual**: gera o prompt completo para
vocÃª colar no seu agente, e depois vocÃª roda o gate.

## Equipe de subagentes (com personalidade)

O webuild nÃ£o tem "um agente genÃ©rico": tem um time. Cada especialista tem Ã¡rea, emoji, cor e jeito
prÃ³prio â€” e o **Maestro** delega para quem entende do assunto.

| | Especialista | Ãrea | Jeito |
|---|---|---|---|
| ðŸŽ›ï¸ | **Maestro** | coordenaÃ§Ã£o | "Bora montar o time?" |
| ðŸ”§ | **Construtor** | implementaÃ§Ã£o | "Menos cÃ³digo, mais funcionando." |
| ðŸ§ª | **Testador** | testes e TDD | "Se nÃ£o falha antes, nÃ£o vale." |
| ðŸ§ | **CrÃ­tico** | revisÃ£o | "Eu nÃ£o vi a conversa. Prove." |
| ðŸ“ | **Arquiteto** | arquitetura e spec | "A menor estrutura que resolve." |
| ðŸŽ¨ | **Designer** | interface e experiÃªncia | "Se a pessoa precisa de manual, o design falhou." |
| ðŸ“¡ | **Streamer** | Ã¡udio, vÃ­deo e live | "LatÃªncia baixa, convidado feliz." |
| ðŸ“– | **Narrador** | documentaÃ§Ã£o e skills | "Se ninguÃ©m entende, nÃ£o estÃ¡ pronto." |
| ðŸ›¡ï¸ | **GuardiÃ£o** | seguranÃ§a e licenÃ§as | "Chave no cÃ³digo? Nem pensar." |

No chat, a barra de avatares escolhe com quem falar. O Maestro pode chamar `ask_specialist` e o
subagente aparece no stream (assumiu â†’ passos â†’ conclusÃ£o). Um especialista nÃ£o delega de novo, e cada
tarefa tem no mÃ¡ximo 3 delegaÃ§Ãµes.

![Equipe de especialistas](docs/ui-team.png)
![DelegaÃ§Ã£o do Maestro para o Testador](docs/ui-chat.png)

**PersonalizaÃ§Ã£o:** em **ðŸ‘¥ Equipe**, defina seu apelido e alterne entre **tom divertido** (humor leve e
emojis) e **sÃ©rio**. O TDD nÃ£o muda: spec, teste e gate continuam iguais â€” o que muda Ã© o jeito de
trabalhar com vocÃª.

## ColaboraÃ§Ã£o e link pÃºblico

O botÃ£o **Compartilhar** cria uma **sala pÃºblica temporÃ¡ria** e um tÃºnel Cloudflare sob demanda:

1. A sala mostra projeto, resumo, IDs de spec, mensagens e o status do gate.
2. Quem receber o link entra pelo navegador, escolhe um nome e conversa.
3. O anfitriÃ£o vÃª as mensagens na interface, pode levar o contexto da sala para o motor e rodar o gate.
4. Ao clicar **Encerrar link**, o tÃºnel Ã© derrubado â€” o link deixa de existir.

![Compartilhar](docs/ui-share.png)

**SeguranÃ§a do acesso externo:** visitantes do tÃºnel sÃ³ acessam `/room/<id>`, `/hub` e as rotas da
sala. ConfiguraÃ§Ãµes, chaves, projetos, arquivos, gate e agentes respondem `403` para quem vem de fora.
O servidor detecta o acesso externo por IP, cabeÃ§alhos de proxy e `Host`.

![Sala colaborativa](docs/ui-room.png)

Requisito: [`cloudflared`](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/downloads/)
no PATH ou em `~/.webuild/bin/`. Sem ele, a interface avisa e o resto continua funcionando.

## ColaboraÃ§Ã£o via GitHub

O caminho mais fÃ¡cil para colaboraÃ§Ã£o durÃ¡vel: **GitHub como forge**, com o gate obrigatÃ³rio no PR.

![GitHub no webuild](docs/ui-github.png)

```sh
webuild publish --name meu-app      # cria o repo, envia o cÃ³digo e gera o workflow
webuild propose --title "FC-002: adiciona X"   # roda o gate, abre o PR e liga o auto-merge
webuild prs                        # propostas abertas
webuild github                     # status: login, repo, branch, pendÃªncias
```

Como funciona:

1. **PR = proposta** â€” diff + spec citada + relatÃ³rio do gate local vÃ£o no corpo.
2. **GitHub Actions** roda `webuild gate --ci` (Windows runner, binÃ¡rio baixado de `webuild-bin`).
   O modo CI compara com o merge-base do PR e roda a prova do vermelho contra a versÃ£o anterior â€” teste
   de fachada nÃ£o passa.
3. O check se chama **`gate`** e Ã© obrigatÃ³rio pela branch protection.
4. **Auto-merge** squash entra sozinho quando o check fica verde.

SeguranÃ§a: o workflow tem sÃ³ leitura, nÃ£o usa suas chaves de IA e nÃ£o roda `pull_request_target`.
Suas chaves continuam locais, em `~/.webuild/settings.json`.

LimitaÃ§Ãµes honestas: CI roda em Windows (Linux/macOS depois); revisÃ£o por IA no PR e teste manual de
Ã¡reas sensÃ­veis viram checks no prÃ³ximo passo; conta GitHub Ã© necessÃ¡ria (as salas + tÃºnel continuam
para colaboraÃ§Ã£o ao vivo sem conta).

Exemplo real gerado por este fluxo:
[aloproducao2/webuild-github-demo](https://github.com/aloproducao2/webuild-github-demo) â€” PR #1 com
`gate` verde e auto-merge.

## Skills portÃ¡veis (`webuild-skills/`)

Habilidades para copiar e colar nas IAs:

- `webuild-builder` â€” criar e evoluir apps pelo mÃ©todo;
- `webuild-gate` â€” rodar e interpretar o gate;
- `webuild-broadcast` â€” arquitetura de live local-first;
- `webuild-engines` â€” configurar e usar motores por API/CLI;
- `webuild-team` â€” equipe de subagentes, delegaÃ§Ã£o e personalidade;
- `webuild-github` â€” publicar, propostas como PR, gate no CI e auto-merge;
- `webuild-hub` â€” salas colaborativas e link pÃºblico com tÃºnel;
- `webuild-skill-authoring` â€” criar skills baratas e testÃ¡veis;
- `webuild-release` / `webuild-public-mirror` â€” publicar sem vazar;
- `webuild-collab` â€” contribuir em projeto coletivo;
- `prompts/webuild-prompt-unico.md` â€” tudo em um prompt para IAs sem skills.

InstalaÃ§Ã£o em `webuild-skills/INSTALL.md`.

## Broadcast

`kits/broadcast/` traz a arquitetura herdada do CastDeck: estrela P2P sem SFU, compositor, mesa
PVW/PGM, saÃ­da RTMP/SRT, TURN e tÃºnel, retorno de convidado, legenda em worker separado, e2e e armadilhas.

## Estrutura do repositÃ³rio

```
crates/
  webuild-core/   manifesto, scaffold, specs, testes, JSON, relatÃ³rios
  webuild-gate/   testes, cobertura de spec, prova do vermelho
  webuild-desktop/ app nativo (janela + splash) que embute o servidor
  webuild-cli/    CLI + servidor + interface (ui/)
                  â”œâ”€â”€ agent.rs      agente CLI local
                  â”œâ”€â”€ engine.rs     loop de ferramentas (motores por API)
                  â”œâ”€â”€ providers.rs  OpenAI-compatÃ­vel e Anthropic
                  â”œâ”€â”€ forge.rs      GitHub: publish, propose, PRs
                  â”œâ”€â”€ team.rs       equipe de subagentes e delegaÃ§Ã£o
                  â”œâ”€â”€ http.rs       transporte HTTP via curl
                  â”œâ”€â”€ settings.rs   motores e chaves locais
                  â”œâ”€â”€ rooms.rs      salas colaborativas
                  â””â”€â”€ tunnel.rs     cloudflared / link pÃºblico
kits/broadcast/   arquitetura pronta de estÃºdio de live
examples/demo-app/ projeto de exemplo com gate passando
webuild-skills/   skills portÃ¡veis para IAs
scripts/          mock provider e captura de telas
PLANO.pt-BR (em `docs/PLANO.pt-BR.md`) â€” plano de produto e arquitetura (v0.2)
```

## Desenvolvimento

```sh
cargo test              # 32 testes: core, gate, http, providers, engine, delegaÃ§Ã£o, equipe, rooms, tÃºnel
cargo build             # binÃ¡rio em target/debug/webuild
webuild gate --dir examples/demo-app
node scripts/mock-provider.mjs 4331   # provedor OpenAI fake para testar o motor sem chave
```

Sem dependÃªncias externas no Rust: o build Ã© rÃ¡pido e funciona offline (HTTP usa `curl` do sistema).

## LicenÃ§a

MIT â€” veja `LICENSE`. O kit de broadcast referencia o CastDeck (AGPL-3.0-only com opÃ§Ã£o comercial);
cÃ³digo derivado deve respeitar a licenÃ§a de origem.

