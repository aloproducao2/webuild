# webuild

[English](README.md) · Português (Brasil)

**Estúdio de apps com TDD.** Uma pessoa descreve o problema, a IA constrói com testes, e o mundo
melhora o app — só sobe o que passa no gate.

> Status: **v0.7.0 — consentimento de analytics + AGPL por padrão nos apps gerados**. Interface, gate,
> assistente e prompts da IA em pt-BR/EN/ES; projetos criados nascem **AGPL-3.0-only** (dá para escolher
> outra licença com `--license`); analytics só depois do aceite (LGPD/GDPR).
> O próximo passo é revisão por IA no PR e o gate remoto G4–G7.

![Interface do webuild](docs/ui-pt.png)

## O que já funciona

| Recurso | Estado |
|---|---|
| **App desktop nativo** (`dist\webuild-app.exe`) — janela própria, splash e servidor embutido | ✅ |
| Executável Windows x64 estático (`dist\webuild.exe`, CLI) | ✅ |
| `webuild new` — cria projeto com spec, teste e docs | ✅ |
| `webuild gate` — G1 testes, G2 spec × testes, G3 prova do vermelho | ✅ |
| `webuild explain` — mapa do projeto | ✅ |
| `webuild ui` — interface local (chat + arquivos + gate) | ✅ |
| Motores por API: **DeepSeek**, **OpenRouter**, **Claude (Anthropic)** com loop de ferramentas | ✅ |
| Agente CLI local (Claude Code/Codex/...) via comando configurável | ✅ |
| Hub colaborativo: salas, chat, gate compartilhado | ✅ |
| Link público temporário por **túnel Cloudflare** | ✅ |
| **GitHub**: publicar, proposta = PR, check `gate` obrigatório e auto-merge | ✅ |
| Gate rodando no GitHub Actions com prova do vermelho contra a base do PR | ✅ |
| Acesso externo restrito (visitante só vê sala e hub) | ✅ |
| **Equipe de subagentes** por área, com delegação real (Maestro → especialista) | ✅ |
| **Assistente de IA**: detecta runtime, CLIs e chaves do ambiente, e testa a conexão | ✅ |
| Interface simplificada: barra de ícones + painéis expansíveis (arquivos sob demanda) | ✅ |
| Interface em **português, inglês e espanhol** (detecta o navegador e troca na hora) | ✅ |
| Personalização: apelido, tom divertido/sério, avatares e cores por especialista | ✅ |
| `webuild-skills/` — 11 skills portáveis + prompt único | ✅ |
| `kits/broadcast/` — arquitetura de estúdio de live | ✅ documentado |
| Revisão por IA no PR e gate remoto G4–G7 | ⏳ próximo |
| Android / Tauri / release assinada | ⏳ próximo |

## Começar

```sh
# build (Rust 1.75+; sem dependências externas; usa curl do sistema para HTTP)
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
- duplo clique em **`dist\webuild-app.exe`** → abre o **app desktop** (janela própria, com splash e
  título "webuild — rodando"; o servidor embutido para quando você fecha a janela);
- ou duplo clique em **`iniciar-webuild.bat`** → o mesmo app, usando a pasta do repositório como raiz
  de projetos;
- **`dist\webuild.exe`** continua sendo o CLI para terminal (`new`, `gate`, `ui`, ...).

Na primeira vez, o **assistente ✨** abre sozinho para configurar a sua IA (ver abaixo).

O `.exe` é **estático** (não depende de runtime VC++) e **não é assinado**: o SmartScreen pode pedir
"Mais informações → Executar assim mesmo". Para o link público de colaboração, o `cloudflared` precisa
estar no PATH ou em `%USERPROFILE%\.webuild\bin\`.

## App desktop

`dist\webuild-app.exe` é o programa de verdade: janela nativa (WebView2), splash "Preparando seu
estúdio…", título "webuild — rodando" e o servidor embutido — sem console e sem abrir navegador.
Ao fechar a janela, tudo encerra.

![App desktop do webuild](docs/ui-desktop.png)

Requisito: Windows 10/11 com o runtime **WebView2** (já vem com o Edge moderno). Se faltar, instale em
<https://developer.microsoft.com/microsoft-edge/webview2/>.

## Assistente de configuração de IA

O webuild não assume que você já tem tudo instalado. O assistente **✨** (abre na primeira vez ou pelo
botão ✨) faz três coisas:

1. **Verifica o computador**: runtime do app, Git, curl, Node, cloudflared e agentes CLI (Claude Code,
   Codex, Gemini...), com dica de instalação para o que faltar.
2. **Aproveita o que você já tem**: se existir `DEEPSEEK_API_KEY`, `OPENROUTER_API_KEY` ou
   `ANTHROPIC_API_KEY` no ambiente, o motor correspondente já fica pronto — sem colar chave de novo.
3. **Testa a conexão**: um pedido mínimo ao motor escolhido, mostrando "respondeu em X ms" ou o erro
   exato (chave inválida, modelo errado, CLI ausente).

![Assistente de configuração de IA](docs/ui-setup.png)

Sem nenhuma IA configurada, a interface continua funcionando em **modo manual** (gera o prompt para
colar no seu agente e depois rodar o gate).

## Interface

A interface é um harness local (HTML/CSS/JS embutidos, servidos pelo binário Rust) desenhado para não
assustar:

- **barra de ícones** à esquerda: projetos, arquivos, especificações e equipe. Cada painel abre só
  quando você clica (e fecha de novo) — **os arquivos não ficam à mostra por padrão**;
- **chat** com o motor ativo, streaming de passos/ferramentas e delegação para especialistas;
- **gate ao vivo** (lateral direita), com o detalhe de cada porta;
- **criar app** em formulário simples (nome + problema);
- **compartilhar** (sala + túnel), **assistente de IA** ✨ e configurações ⚙ no topo.

## O gate em 30 segundos

```
✓ G1 Testes            — o comando de teste do projeto passa
✓ G2 Comportamento     — todo ID de spec tem teste com @spec:, e vice-versa
✓ G3 Prova do vermelho — os testes novos FALHAM na versão anterior
– G4–G7                — deriva, revisão independente, segurança e humano (no hub)
```

A prova do vermelho impede teste de fachada: o gate copia os testes novos para uma worktree do commit
anterior e roda. Se passarem sem a implementação, a proposta é reprovada.

## Motores de IA

Configuração em **⚙ → Motores de IA**. A chave fica só neste computador
(`~/.webuild/settings.json`), nunca é devolvida pela API (só mascarada) e vai apenas para o próprio
provedor.

| Motor | Tipo | Padrão |
|---|---|---|
| DeepSeek | API OpenAI-compatível | `https://api.deepseek.com`, `deepseek-chat` |
| OpenRouter | API OpenAI-compatível | `https://openrouter.ai/api/v1` |
| Claude (Anthropic) | API Messages | `https://api.anthropic.com`, `claude-sonnet-4-5` |
| Claude Code / CLI | processo local | `claude -p "{prompt}"` (ou outro) |

O motor por API roda um **loop de ferramentas** dentro do projeto: listar arquivos, ler, escrever e
rodar o gate. O comportamento é o mesmo do método: spec com ID, teste primeiro com `@spec:`, implementação,
gate. O stream de progresso aparece no chat (passo, ferramenta usada, resultado do gate).

![Motores de IA](docs/ui-engines.png)

Sem chave configurada, a interface continua funcionando em **modo manual**: gera o prompt completo para
você colar no seu agente, e depois você roda o gate.

## Equipe de subagentes (com personalidade)

O webuild não tem "um agente genérico": tem um time. Cada especialista tem área, emoji, cor e jeito
próprio — e o **Maestro** delega para quem entende do assunto.

| | Especialista | Área | Jeito |
|---|---|---|---|
| 🎛️ | **Maestro** | coordenação | "Bora montar o time?" |
| 🔧 | **Construtor** | implementação | "Menos código, mais funcionando." |
| 🧪 | **Testador** | testes e TDD | "Se não falha antes, não vale." |
| 🧐 | **Crítico** | revisão | "Eu não vi a conversa. Prove." |
| 📐 | **Arquiteto** | arquitetura e spec | "A menor estrutura que resolve." |
| 🎨 | **Designer** | interface e experiência | "Se a pessoa precisa de manual, o design falhou." |
| 📡 | **Streamer** | áudio, vídeo e live | "Latência baixa, convidado feliz." |
| 📖 | **Narrador** | documentação e skills | "Se ninguém entende, não está pronto." |
| 🛡️ | **Guardião** | segurança e licenças | "Chave no código? Nem pensar." |

No chat, a barra de avatares escolhe com quem falar. O Maestro pode chamar `ask_specialist` e o
subagente aparece no stream (assumiu → passos → conclusão). Um especialista não delega de novo, e cada
tarefa tem no máximo 3 delegações.

![Equipe de especialistas](docs/ui-team.png)
![Delegação do Maestro para o Testador](docs/ui-chat.png)

**Personalização:** em **👥 Equipe**, defina seu apelido e alterne entre **tom divertido** (humor leve e
emojis) e **sério**. O TDD não muda: spec, teste e gate continuam iguais — o que muda é o jeito de
trabalhar com você.

## Colaboração e link público

O botão **Compartilhar** cria uma **sala pública temporária** e um túnel Cloudflare sob demanda:

1. A sala mostra projeto, resumo, IDs de spec, mensagens e o status do gate.
2. Quem receber o link entra pelo navegador, escolhe um nome e conversa.
3. O anfitrião vê as mensagens na interface, pode levar o contexto da sala para o motor e rodar o gate.
4. Ao clicar **Encerrar link**, o túnel é derrubado — o link deixa de existir.

![Compartilhar](docs/ui-share.png)

**Segurança do acesso externo:** visitantes do túnel só acessam `/room/<id>`, `/hub` e as rotas da
sala. Configurações, chaves, projetos, arquivos, gate e agentes respondem `403` para quem vem de fora.
O servidor detecta o acesso externo por IP, cabeçalhos de proxy e `Host`.

![Sala colaborativa](docs/ui-room.png)

Requisito: [`cloudflared`](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/downloads/)
no PATH ou em `~/.webuild/bin/`. Sem ele, a interface avisa e o resto continua funcionando.

## Colaboração via GitHub

O caminho mais fácil para colaboração durável: **GitHub como forge**, com o gate obrigatório no PR.

![GitHub no webuild](docs/ui-github.png)

```sh
webuild publish --name meu-app      # cria o repo, envia o código e gera o workflow
webuild propose --title "FC-002: adiciona X"   # roda o gate, abre o PR e liga o auto-merge
webuild prs                        # propostas abertas
webuild github                     # status: login, repo, branch, pendências
```

Como funciona:

1. **PR = proposta** — diff + spec citada + relatório do gate local vão no corpo.
2. **GitHub Actions** roda `webuild gate --ci` (Windows runner, binário baixado do release mais recente
   do webuild; `WEBUILD_CLI_URL` pode sobrescrever).
   O modo CI compara com o merge-base do PR e roda a prova do vermelho contra a versão anterior — teste
   de fachada não passa.
3. O check se chama **`gate`** e é obrigatório pela branch protection.
4. **Auto-merge** squash entra sozinho quando o check fica verde.

Segurança: o workflow tem só leitura, não usa suas chaves de IA e não roda `pull_request_target`.
Suas chaves continuam locais, em `~/.webuild/settings.json`.

Limitações honestas: CI roda em Windows (Linux/macOS depois); revisão por IA no PR e teste manual de
áreas sensíveis viram checks no próximo passo; conta GitHub é necessária (as salas + túnel continuam
para colaboração ao vivo sem conta).

## Skills portáveis (`webuild-skills/`)

Habilidades para copiar e colar nas IAs:

- `webuild-builder` — criar e evoluir apps pelo método;
- `webuild-gate` — rodar e interpretar o gate;
- `webuild-broadcast` — arquitetura de live local-first;
- `webuild-engines` — configurar e usar motores por API/CLI;
- `webuild-team` — equipe de subagentes, delegação e personalidade;
- `webuild-github` — publicar, propostas como PR, gate no CI e auto-merge;
- `webuild-hub` — salas colaborativas e link público com túnel;
- `webuild-skill-authoring` — criar skills baratas e testáveis;
- `webuild-release` / `webuild-public-mirror` — publicar sem vazar;
- `webuild-collab` — contribuir em projeto coletivo;
- `prompts/webuild-prompt-unico.md` — tudo em um prompt para IAs sem skills.

Instalação em `webuild-skills/INSTALL.md`.

## Broadcast

`kits/broadcast/` traz a arquitetura herdada do CastDeck: estrela P2P sem SFU, compositor, mesa
PVW/PGM, saída RTMP/SRT, TURN e túnel, retorno de convidado, legenda em worker separado, e2e e armadilhas.

## Estrutura do repositório

```
crates/
  webuild-core/   manifesto, scaffold, specs, testes, JSON, relatórios
  webuild-gate/   testes, cobertura de spec, prova do vermelho
  webuild-desktop/ app nativo (janela + splash) que embute o servidor
  webuild-cli/    CLI + servidor + interface (ui/)
                  ├── agent.rs      agente CLI local
                  ├── engine.rs     loop de ferramentas (motores por API)
                  ├── providers.rs  OpenAI-compatível e Anthropic
                  ├── forge.rs      GitHub: publish, propose, PRs
                  ├── team.rs       equipe de subagentes e delegação
                  ├── http.rs       transporte HTTP via curl
                  ├── settings.rs   motores e chaves locais
                  ├── rooms.rs      salas colaborativas
                  └── tunnel.rs     cloudflared / link público
kits/broadcast/   arquitetura pronta de estúdio de live
examples/demo-app/ projeto de exemplo com gate passando
webuild-skills/   skills portáveis para IAs
scripts/          mock provider e captura de telas
PLANO.pt-BR (em `docs/PLANO.pt-BR.md`) — plano de produto e arquitetura (v0.2)
```

## Desenvolvimento

```sh
cargo test              # 32 testes: core, gate, http, providers, engine, delegação, equipe, rooms, túnel
cargo build             # binário em target/debug/webuild
webuild gate --dir examples/demo-app
node scripts/mock-provider.mjs 4331   # provedor OpenAI fake para testar o motor sem chave
```

Sem dependências externas no Rust: o build é rápido e funciona offline (HTTP usa `curl` do sistema).

## Privacidade e analytics

Na primeira execução o webuild pergunta se pode enviar **dados de uso anônimos** (Google Analytics 4,
ID `G-6B798YQVS1`, o mesmo do CastDeck). **Nada é enviado antes do aceite.** Eventos: abertura do app,
gate, criação de projeto e publicar/propor; nunca nomes de projeto, arquivos, prompts ou chaves.

- Mude a escolha em **Configurações → Compartilhar dados de uso** (vale na hora).
- Detalhes em `docs/PRIVACY.md`.

## Licença

**GNU Affero General Public License v3.0 (AGPL-3.0-only)** — veja `LICENSE`, a mesma licença do
CastDeck. Se você rodar uma versão modificada do webuild como serviço de rede, a AGPL exige oferecer o
código-fonte correspondente aos usuários.

**Projetos gerados pelo webuild nascem AGPL-3.0-only por padrão**; use `--license MIT` (ou outra) para
escolher. O kit de broadcast referencia o CastDeck (AGPL-3.0-only com opção comercial); código derivado
deve respeitar a licença de origem.
