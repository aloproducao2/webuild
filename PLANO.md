# webuild — plano de produto e arquitetura

> **Uma frase:** webuild é onde uma pessoa descreve um problema, a IA cria um app com testes,
> e o mundo inteiro melhora esse app — só sobe o que passa no TDD.
>
> Status: rascunho v0.2 · 2026-11-23 · Alvo: pessoas leigas em programação, artistas e produtores de conteúdo.
> O primeiro vertical é **broadcast ao vivo**, com estruturas prontas herdadas do CastDeck; serve para qualquer software.

---

## 1. Visão

Hoje, criar software exige três coisas que a maioria das pessoas não tem: tempo, dinheiro e
conhecimento técnico. A IA resolveu a parte de "escrever código", mas criou dois problemas novos:
código gerado sem garantia de que funciona, e colaboração que continua sendo um privilégio de quem
entende git, CI, revisão de código e governança de projeto.

webuild é uma **oficina compartilhada de software**:

- **Criar:** uma pessoa descreve o que quer em linguagem natural, escolhe um kit, e em minutos tem um
  app rodando — no computador dela, com testes automatizados.
- **Melhorar:** qualquer pessoa no mundo entra no projeto e contribui com a IA que já usa
  (Claude Code, Codex, DeepSeek Harness, modelo local etc.). A IA recebe as tarefas, as regras e os
  testes do projeto; a pessoa só decide o que importa.
- **Garantir:** nada entra na versão principal sem passar em TDD — e "passar em TDD" é verificado de
  forma que a IA não consegue burlar (detalhes na seção 7).
- **Entender:** todo projeto explica o próprio funcionamento em documentos vivos e skills, para que a
  próxima pessoa (ou IA) não precise de arqueologia (seção 12).
- **Escolher:** o projeto pode ser aberto (qualquer um contribui) ou fechado (só convidados), com a
  mesma qualidade obrigatória nos dois casos.
- **Rodar em qualquer lugar:** Windows, macOS, Linux, web e Android desde o dia 1; lançadores
  escritos em Rust, um único app que faz tudo.
- **Broadcast de primeira classe:** começa com um estúdio de live local-first já montado — convidados
  por WebRTC P2P, compositor, mesa de corte, saída RTMP/SRT, TURN e link externo — porque esse vertical
  prova o modelo no caso mais difícil (tempo real + mídia + rede) e atende artistas e produtores.

A tese central: **a qualidade do software colaborativo deve ser garantida por testes, não por
confiança, reputação ou revisão manual**. Isso é o que torna possível abrir a criação de software para
leigos — e é o que torna a contribuição de milhares de IAs simultâneas viável.

---

## 2. Princípios

1. **Simplicidade radical.** O usuário nunca vê git, YAML, terminal ou container. Um projeto tem no
   mínimo 3 coisas: um arquivo de configuração, uma pasta de especificação e testes. Uma contribuição
   tem 4 passos: pegar a tarefa, escrever o teste, implementar, propor.
2. **TDD é a lei, não o revisor.** O gate automático decide o que sobe. Nenhum ser humano, dono ou IA
   tem "merge de emergência" — se precisa, cria uma exceção registrada e visível.
3. **BYO-AI (traga sua IA).** O webuild não vende modelo nem obriga a usar um agente. Ele entrega
   *bibliotecas para IAs*: servidor MCP, CLI, schemas, skills e regras. Qualquer agente compatível
   contribui — inclusive modelos locais e baratos.
4. **Local-first.** Criar, testar e usar funciona offline. A nuvem é conveniência (colaboração, CI,
   descoberta), não pré-requisito. Em broadcast, isso é ainda mais forte: a mídia não sai do
   computador do apresentador, só para os destinos escolhidos.
5. **Texto é a fonte da verdade.** Especificação em Markdown, testes em código, decisões registradas
   no repositório. Nada de conhecimento tribal ou configuração escondida em painel.
6. **Multiplataforma de verdade.** Todo kit e toda ferramenta nascem com matriz de teste em pelo menos
   Windows, macOS, Linux, web (e Android, quando o vertical for de conteúdo). "Funciona no meu
   computador" é bug.
7. **Aberto por padrão, fechado possível.** Projeto público é o modo padrão e a maior parte do valor
   da rede. Projeto fechado paga o custo da infraestrutura privada, mas tem o mesmo rigor.
8. **Sem sequestrar o usuário.** O projeto é um repositório git comum: dá para sair do webuild a
   qualquer momento e levar todo o histórico. Sem lock-in, sem formato proprietário.
9. **Todo projeto explica a si mesmo.** Mapa, invariantes e armadilhas vivem no repositório e são
   mantidos em sincronia pelo gate — para que a próxima pessoa (ou IA) entenda o funcionamento sem
   arqueologia, e para que o leigo veja *por que* o app faz o que faz.

---

## 3. O que estudamos e o que aproveitamos

Quatro referências moldaram este plano. Nenhuma deve ser copiada inteira.

### 3.1 REA (Reverse-Engineer-Anything)

Engine de engenharia reversa com centenas de ferramentas expostas **ao mesmo tempo como CLI e como
servidor MCP**, que separa rigorosamente *observação*, *inferência* e *desconhecido*, e constrói
"ambientes de agente" (AgentEnv) a partir de aplicativos reais.

**Aproveitar:**
- **Uma engine, várias superfícies.** A mesma capacidade serve CLI (humano no terminal), MCP (qualquer
  IA) e GUI. A lógica mora no núcleo; a interface é descartável.
- **Evidência, não confiança.** Cada conclusão carrega a evidência que a sustenta e o que ficou
  desconhecido. O webuild aplica isso ao gate e ao recurso "explicar": cada resposta cita testes,
  spec e relatório.
- **Isolamento como cidadão de primeira classe.** Modo "sala limpa" que restringe o que o agente pode
  ver. No webuild, isso vira permissões declaradas de skills e sandbox de execução.
- **Estrutura de projeto explícita** (pasta gerada com `app/`, `checks/`, `inbox/`, registro de
  evidências): fácil de inspecionar e de retomar por outra IA.

**Não copiar:** o foco em engenharia reversa e o vocabulário de binário/disassembly. webuild não é
ferramenta de análise; é ferramenta de construção.

### 3.2 Craft Anything (ArtCraft)

Engine de código aberto, **100% Rust**, que faz "sala limpa" de sites, apps e jogos: o agente estuda o
original (capturas, comportamento, código quando autorizado), **cria** uma versão nova, **verifica**
comparando com o original, e **refina** até ficar pronto. Desktop em egui, CLI e MCP com as mesmas
ferramentas; adaptadores para Claude Code, Codex e agentes via ACP; UX com perguntas em linguagem
simples e cartões de autorização.

**Aproveitar:**
- **O ciclo Estudar → Criar → Verificar → Refinar.** É o mesmo ciclo que o webuild precisa para
  contribuições: entender a spec, implementar, rodar o gate, corrigir.
- **Engine única, superfícies múltiplas (desktop + CLI + MCP).** É o padrão de arquitetura que vamos
  seguir.
- **Agente-agnóstico.** O produto não depende de um único fornecedor de IA; adaptadores e MCP.
- **Verificação com evidência comparável** (similaridade, checks por etapa, perguntas pendentes).
- **UX para leigos:** modo simples com perguntas em linguagem natural, cartões de decisão, botão
  "Abrir" e "Pedir alteração".

**Não copiar:** a proposta de recriar software existente (o webuild cria software novo) e o modelo de
"caixa de ferramentas gigante" (no webuild, a superfície para leigos é mínima; o poder fica no MCP/CLI).

### 3.3 EGM (Elephant-Goldfish Model, Google)

Metodologia de **Spec-Driven Development** em plugin de agente: o "elefante" (contexto profundo) redige
a especificação; os "peixinhos dourados" (revisores em contexto virgem, sem a conversa anterior)
criticam; o humano decide os trade-offs. Inclui **revisão em cinco etapas**, relatório de **deriva**
(spec × código) e padrões de documento versionados.

**Aproveitar:**
- **Revisão com contexto virgem.** A IA que escreveu o código não é a que revisa. Revisores recebem
  apenas diff + spec + testes — mais barato e mais eficaz que um revisor com todo o histórico.
- **Spec vive no repositório e é monitorada contra deriva.** O gate G4 ("spec × comportamento") vem
  direto daqui, e agora também cobre o mapa do funcionamento.
- **Rubricas explícitas** (simplicidade/YAGNI, legibilidade, prontidão de implementação) em vez de
  "parece bom".
- **O humano aprova a spec, não o código.** Decisão de produto, não de sintaxe.
- **Artefatos em arquivo, não despejo no chat.**

**Não copiar:** o fluxo é pesado para projetos grandes e depende de um harness capaz de criar
subagentes. No webuild ele vira opcional e barato: 2 revisores por proposta, configurável.

### 3.4 CastDeck (a referência de broadcast)

O **CastDeck Local** é um estúdio de live 100% local que já funciona: servidor Node/Express +
WebSocket, UI web com compositor em canvas e WebAudio, launcher em Rust/Tauri, app Android nativo e
site público. É a prova de que o vertical de broadcast pode ser construído local-first, com convidados
por WebRTC P2P, saída RTMP via FFmpeg, TURN, túnel para link externo e legenda em worker separado.
As skills do projeto (`.agents/skills/castdeck-*`) são também o protótipo de como um projeto explica o
próprio funcionamento.

**Aproveitar:**
- **Topologia validada:** o host compõe o programa num canvas e transmite por FFmpeg; cada convidado
  tem um `RTCPeerConnection` com o host (estrela P2P, sem SFU); retorno próprio por convidado;
  sinalização por WebSocket com "perfect negotiation".
- **Cadeia de rede real:** STUN → TURN do usuário → TURN oficial → relay público de reserva; coturn
  limitado por sessão; túnel (Cloudflare → localhost.run) só para página e sinalização.
- **Mesa de corte e operação:** PVW/PGM, corte/dissolve/T-bar, FTB, tally, câmera remota por QR, áudio
  separado do vídeo, legenda em worker separado, gravações e replay.
- **Disciplina de release e espelho público:** validar → compilar → publicar → conferir; espelho no
  GitHub por allowlist, com varredura de segredos e ZIP de fonte gerado do commit limpo.
- **As 5 skills do projeto** (contexto, mecanismo, operação, distribuição, conteúdo) — o molde do
  pacote de skills que todo kit webuild ganha.

**O que o webuild adiciona:** spec versionada, gate TDD multi-contribuidor, tarefas com claim, revisão
independente, mapa do funcionamento verificado e colaboração entre IAs. O CastDeck é excelente
software, mas hoje é um projeto de dono único; o webuild o transforma em projeto colaborativo.

**Licença:** o CastDeck é AGPL-3.0-only com opção comercial. Um BroadcastKit derivado mantém esse
duplo modelo (decisão 9, seção 19); a alternativa é reimplementação clean-room para um kit MIT.

### 3.5 Síntese: as 7 lições que entram no desenho

1. **Núcleo único, três superfícies** — app, CLI e MCP chamam a mesma engine.
2. **Toda aprovação tem evidência** — teste, spec e relatório ficam versionados.
3. **Quem escreve não revisa** — revisão por IA de contexto virgem, barata e independente.
4. **Spec e código são comparados continuamente** — deriva é detectada, não descoberta tarde.
5. **Linguagem simples na frente, rigor atrás** — o leigo vê "pronto/não pronto"; o gate vê matriz,
   red-proof e mutação.
6. **Um vertical concreto primeiro** — broadcast (já provado pelo CastDeck) paga as contas e prova o
   modelo; o genérico vem depois.
7. **O projeto explica a si mesmo** — mapa vivo, invariantes e armadilhas mantidos pelo gate.

---

## 4. Pessoas e jornadas

### 4.1 Personas

| Persona | Quem é | O que quer | O que o webuild entrega |
|---|---|---|---|
| **Criadora leiga** | Professora, produtora, artesã, dono de negócio pequeno | Resolver um problema do seu jeito, sem programar | Descrever em português → app rodando → publicar |
| **Colaborador com IA** | Dev amador ou experiente, usa Claude Code/Codex/DSH | Contribuir sem burocracia e sem medo de quebrar | Tarefa + spec + testes + gate local; proposta em 1 comando |
| **Artista / produtor de live** | Músico, podcaster, streamer, apresentador | Fazer uma live com convidados, local e sem mensalidade | BroadcastKit pronto: convidados, cenas, mesa, saída RTMP/SRT |
| **Mantenedor** | Quem começou o projeto | Qualidade sem virar gargalo | Gate automático + revisão por IA; só aprova spec, exceções e teste manual de áreas sensíveis |
| **Contribuidor de skills** | Quem empacota conhecimento para IA | Reutilização e reputação | Formato de skill testável, registry e métricas de uso |

### 4.2 Jornada de criação (15 minutos, sem terminal)

1. Abre o webuild, escolhe **"Criar um app"** (ou um kit: BroadcastKit, PodcastKit, JamRoom...).
2. Descreve o problema em linguagem natural e responde 2–3 perguntas de esclarecimento.
3. A IA propõe uma **spec curta** (o que o app faz, o que não faz, critérios de aceite) — a pessoa
   confirma ou ajusta em linguagem simples.
4. A IA gera o projeto: estrutura, testes que falham (TDD), implementação que faz os testes passarem.
5. O gate local roda e mostra em português: "Funcionando: gravar, cortar, exportar. Falta: publicar."
6. A pessoa clica **Rodar** e usa o app.
7. Opcional: **Publicar** → projeto ganha página, convite para colaboradores e botão "contribuir".
8. A IA cria as primeiras **skills do projeto** a partir do que aprendeu, para as próximas
   contribuições serem mais baratas.

### 4.3 Jornada de criação de uma live (10 minutos)

1. Abre o BroadcastKit e clica **"Criar estúdio"**.
2. O app já entra com câmera, microfone e uma cena "Palco".
3. Clica **"Convidar"** → copia o link (ou mostra o QR) e manda para o convidado.
4. O convidado abre o link no navegador/celular e entra — sem instalar nada.
5. Escolhe o destino (YouTube/Twitch/OBS/vMix ou "só gravar") e clica **"Transmitir"**.
6. O painel **"Como funciona"** mostra o pipeline ao vivo: quem está conectado, fps, bitrate, se está
   em TURN/relay e se o link externo está de pé.
7. O leigo entende o que está acontecendo — e, se algo falhar, vê onde.

### 4.4 Jornada de contribuição (com qualquer IA)

1. A pessoa encontra um projeto (ou recebe um convite) e clica **"Contribuir"**.
2. O webuild conecta a IA dela via MCP e entrega: spec, mapa do funcionamento, testes, tarefas abertas
   e regras.
3. A IA **pega uma tarefa** (claim com prazo), cria um branch e escreve o teste antes do código.
4. A IA implementa até o teste passar; roda `webuild gate` localmente.
5. **Propõe** a mudança: um diff pequeno + spec atualizada + evidência do gate.
6. O hub roda o gate completo e 2 revisores de IA independentes; o dono aprova se a spec mudou — e
   testa manualmente se a mudança toca em WebRTC/chamada.
7. Aprovado → entra na fila de merge, é rebaseado, o gate roda de novo e entra na versão principal.

O objetivo de UX: **a pessoa só vê três botões** — "Pegar tarefa", "Testar", "Propor". Tudo o resto é
consequência.

---

## 5. Arquitetura

### 5.1 Visão geral

```
                                        ┌─────────────────────────────────┐
                                        │        App webuild (Tauri)      │
                                        │  criar · rodar · testar · ver   │
                                        └───────────────┬─────────────────┘
                                                        │ mesma API
        ┌────────────────┐   ┌────────────────┐   ┌─────▼─────────┐   ┌──────────────────┐
        │  webuild CLI   │   │  webuild MCP   │   │ webuild-core  │   │   webuild-hub    │
        │  (terminal)    │   │ (qualquer IA)  │   │  (Rust lib)   │◄──│ (opcional, self- │
        └───────┬────────┘   └───────┬────────┘   └─────┬─────────┘   │  host ou webuild)│
                └────────────────────┴──────────────────┘             └────────┬─────────┘
                                              │                               │
                                     ┌────────▼────────┐              ┌───────▼─────────┐
                                     │ Projeto local   │              │ git + propostas │
                                     │ (git + testes)  │              │ + fila de merge │
                                     └────────┬────────┘              └───────┬─────────┘
                                              │                              │
                                     ┌────────▼────────┐              ┌──────▼──────────┐
                                     │ webuild-gate    │◄─────────────│ CI (matriz) +   │
                                     │ TDD + red-proof │              │ revisores de IA │
                                     └─────────────────┘              └─────────────────┘

  Projetos (kits) rodam sobre a plataforma:
  ┌──────────────────────────────────────────────────────────────────────────────┐
  │ BroadcastKit (CastDeck) · PodcastKit · JamRoom · ClipForge · ReleasePage ... │
  └──────────────────────────────────────────────────────────────────────────────┘
```

**Regra de ouro:** nenhuma lógica de produto dentro da interface. App, CLI e MCP são cascas finas
sobre `webuild-core`; se um dia a UI mudar (Tauri → web → outra), nada quebra.

### 5.2 Componentes

| Componente | Responsabilidade | Tecnologia |
|---|---|---|
| **webuild-core** | Modelo de projeto, manifesto, spec, skills, mapa do funcionamento, regras do gate, diff de contribuição | Rust (lib) |
| **webuild-cli** | `webuild new/run/test/gate/propose/join/publish/skill/explain` | Rust (clap) |
| **App webuild** | Criar, rodar, testar, ver relatório, publicar, contribuir | Tauri v2 + UI web |
| **webuild-gate** | Executor do gate: matriz, TDD, red-proof, mutação, deriva, teste manual | Rust + sandbox |
| **webuild-mcp** | Ferramentas para qualquer agente (stdio + HTTP) | Rust (MCP) |
| **webuild-hub** | Git hosting, propostas, fila de merge, registry de skills, CI | Rust (axum) |
| **webuild-media** | Núcleo de áudio/vídeo/WebRTC usado pelos kits | Rust (+ sidecar ffmpeg) |
| **webuild-sdk** | Tipos e cliente para integrar (Rust, TS; Python depois) | Rust + TS |
| **Kits** | Projetos prontos e completos (spec + testes + skills + launcher) | Por kit (ex.: CastDeck) |

**O hub é opcional.** O contrato mínimo de um projeto é: repositório git + `webuild.toml` + gate. Isso
significa que GitHub, GitLab ou um hub self-hosted funcionam como host. O `webuild-hub` existe para dar
a experiência comunitária (descoberta, fila, revisores, skills) sem depender de terceiros — e nasce
depois do MVP.

### 5.3 Fluxo de dados de uma proposta

```
IA local ──► webuild-core (monta diff + evidência) ──► git remote (branch)
                                                          │
                    webuild-hub/CI ◄──────────────────────┘
                          │
        ┌─────────────────┼──────────────────┬─────────────────┐
        ▼                 ▼                  ▼                 ▼
   gate G1–G3        gate G4 deriva    revisores IA G5   segurança G6
   (matriz, TDD)     (spec × mapa)     (contexto virgem)  (deps/licença)
        └─────────────────┴──────────────────┴─────────────────┘
                          │
                    fila de merge ──► main (tag + release)
```

---

## 6. Anatomia de um projeto

### 6.1 Estrutura

```
meu-projeto/
├── webuild.toml            # tudo sobre o projeto (único arquivo de config)
├── COMO-FUNCIONA.md        # mapa do projeto (gerado, mantido pelo gate)
├── INVARIANTES.md          # o que nunca pode quebrar (cada um ligado a um teste)
├── ARMADILHAS.md           # sintoma → causa → correção
├── AGENTS.md               # como rodar/testar/contribuir (entrada para as IAs)
├── spec/
│   ├── VISAO.md            # problema, público, o que é e o que não é
│   └── comportamento/      # uma spec curta por funcionalidade, com IDs
│       ├── FC-001-gravar.md
│       └── FC-002-exportar.md
├── tests/                  # ou testes no lugar natural da stack (src/, e2e/)
├── skills/                 # skills do projeto (ver seção 10)
├── agents/                 # personas/instruções para as IAs (builder, tester, reviewer)
├── launchers/              # empacotamento por plataforma (gerado a partir de template)
├── .webuild/               # relatórios de gate, lockfiles, evidências (não versionar tudo)
└── skills.lock             # versões exatas das skills usadas
```

Não invente estrutura por stack: Rust testa em `cargo test`, JS em `pnpm test`, Python em `pytest`. O
manifesto aponta os comandos; a estrutura é a natural de cada linguagem.

### 6.2 Manifesto (`webuild.toml`)

```toml
[project]
name = "podcastkit"
summary = "Grave, edite por transcrição e publique podcasts"
license = "MIT"
visibility = "public"                 # public | private
languages = ["rust", "typescript"]

[kit]                                 # opcional: o projeto nasceu de um kit
name = "broadcast"
version = "1"

[gate]
profile = "strict"                    # strict (público) | light (privado)
matrix = ["windows-x64", "macos-arm64", "linux-x64", "web", "android"]
spec = "spec/"
manual = ["broadcast/chamada"]        # mudanças nessas áreas exigem teste manual do dono

[gate.test]
default = "cargo test --workspace"
web = "pnpm test"
e2e = "pnpm test:e2e"                 # ex.: guest/tunnel/TURN/switcher do BroadcastKit

[gate.tdd]
red_proof = true                      # prova do vermelho (seção 7.3)
mutation = "changed-files"            # none | changed-files | all
require_spec_ids = true               # todo teste novo cita um ID de spec

[gate.review]
reviewers = 2                         # revisores de contexto virgem
model_class = "cheap"                 # barato por padrão
human_owner = true                    # dono aprova mudança de spec

[skills]
lock = "skills.lock"

[launcher]
kind = "tauri"
targets = ["desktop", "web", "android"]
```

Campos são **opcionais com default** — um projeto mínimo pode ter só `name`, `summary` e os comandos
de teste. O template gera tudo preenchido; quem não entende não precisa editar.

---

## 7. TDD como lei: o gate

### 7.1 O ciclo de uma contribuição

```
tarefa ──► branch ──► teste que falha ──► implementação ──► gate local ──► proposta
                                                                              │
   main ◄── fila de merge ◄── reexecuta G1–G3 ◄── aprovado ◄── gate remoto (G1–G6)
```

Regras:
- **main é protegida.** Só o bot do gate faz merge. Nem o dono do projeto faz push direto.
- **Toda proposta é pequena.** Limite sugerido: 400 linhas de diff. Proposta grande é dividida.
- **Toda mudança de comportamento exige teste.** Se o diff muda comportamento e não toca em teste, o
  gate G2 reprova automaticamente.
- **Toda mudança de spec exige aprovação do dono** (G7). Mudança de implementação que não muda spec
  não precisa de humano — exceto nas áreas marcadas como sensíveis.

### 7.2 As sete portas

| Porta | O que verifica | Como | Custo | Bloqueia merge? |
|---|---|---|---|---|
| **G0 — pré-voo local** | Formatação, lint, testes unitários da área tocada, red-proof rápido | `webuild gate --fast` no computador do contribuidor | segundos–minutos | não (mas evita proposta ruim) |
| **G1 — matriz** | Build + testes em todas as plataformas do manifesto | Runners Linux/Windows/macOS + web (WASM/browser) + Android | minutos | sim |
| **G2 — comportamento** | Comportamento novo ou alterado tem teste; cada teste novo cita um ID de spec | Análise de diff + mapa spec→teste | segundos | sim |
| **G3 — prova do vermelho** | O teste novo **falha sem o código novo**; mutação nos arquivos alterados acima do limite | Aplica base sem a implementação em worktree limpo | minutos | sim |
| **G4 — deriva** | Spec, mapa do funcionamento e código não divergiram (o que está escrito continua verdade; funcionalidade sem spec é sinalizada) | Comparação assistida por IA + heurística de IDs | segundos | sim (com aviso para specs marcadas como rascunho) |
| **G5 — revisão independente** | Qualidade: simplicidade, YAGNI, legibilidade, riscos de implementação | 2 agentes de contexto virgem com rubricas; recebem só diff + spec + testes | ~10–30k tokens | sim (achados críticos) |
| **G6 — segurança/licença** | Dependências vulneráveis, licenças incompatíveis, segredos, SBOM | `cargo audit`/`npm audit`/`osv-scanner`, verificação de licença, gitleaks | segundos–minutos | sim |
| **G7 — humano** | Decisão de produto: mudança de spec, exceções, áreas sensíveis | Aprovação do dono na página da proposta | humano | sim |

**Teste manual obrigatório em áreas sensíveis.** O manifesto pode marcar áreas (ex.: `broadcast/chamada`)
que exigem teste manual do dono antes do merge — herança direta do CastDeck, onde mudanças na chamada
só sobem depois de autorização explícita. O gate bloqueia; o dono testa, assina e a assinatura fica no
histórico da proposta. É a única exceção ao "teste automático decide": quando o risco é de experiência
(e não de lógica), o humano valida o que a máquina não sente.

### 7.3 Por que a IA não consegue burlar

O risco real de "TDD com IA" é o teste falso: gerar um teste que sempre passa, ou testar o que o código
faz em vez do que a spec manda. O webuild combate isso em quatro camadas:

1. **IDs de spec.** Cada requisito tem ID (`FC-001`, `FC-002`). Todo teste novo cita o ID. O gate
   confirma que o ID existe na spec e que o teste exercita o comportamento descrito.
2. **Prova do vermelho (red-proof).** O gate pega o patch de código novo, aplica a versão **anterior**
   em um worktree limpo, e roda os testes novos. Se os testes passarem sem a implementação, eles não
   provam nada → reprovado. É a verificação mais poderosa e a mais barata de todas.
3. **Mutação em arquivos alterados.** Nos arquivos que a proposta toca, o gate introduz mutações
   pequenas (trocar `>` por `>=`, remover uma chamada) e exige que os testes matem a maioria delas.
   Se o app continua "passando" com o código quebrado, o teste é fraco.
4. **Revisão de contexto virgem.** O revisor não viu a conversa nem escreveu o código. Ele lê o diff
   como um estranho — exatamente como faria um mantenedor humano cansado.

Complementos: limite de propostas por conta (anti-spam de IA), detecção de diff vazio ou cosmético,
e revisão humana por amostragem em projetos públicos movimentados.

### 7.4 A fila de merge

- Toda proposta aprovada entra na fila, não direto na main.
- A fila **rebasa** a proposta sobre a main atual e reexecuta G1–G3 (rápido).
- Se o rebase quebrar testes, a proposta volta para o autor com o log.
- Merge é sempre **squash** com mensagem padronizada (`feat(FC-003): ...`), e cada merge gera tag e,
  se afetar o app, builds assinadas para todas as plataformas.
- Uma única proposta pode ser rejeitada sem drama: o sistema explica em português o que faltou.

### 7.5 Custo do gate

O gate é desenhado para ser **barato por proposta**:

| Etapa | Custo típico |
|---|---|
| G0 local | 0 (máquina do contribuidor) |
| G1 matriz (cacheada por hash de conteúdo) | 2–8 min de runner |
| G2 + G4 | segundos |
| G3 red-proof + mutação (só arquivos alterados) | 1–4 min |
| G5 revisores (2 × barato) | ~15k tokens |
| G6 | segundos |
| E2E de broadcast (guest/tunnel/TURN/switcher) | 2–5 min, só quando a mudança toca mídia |

Onde dá para economizar: cache de build, cache de gate por hash, rodar G3/G5 apenas no que mudou,
revisores com modelo barato por padrão (modelo forte é opção do dono), e BYO-AI na etapa local (o
contribuidor paga a IA dele; o hub só paga revisão e CI).

### 7.6 Mensagens para leigos

O relatório do gate é traduzido para linguagem simples. Exemplo real de saída:

```text
Seu app ainda não está pronto para entrar.

✔ 14 testes passaram no Windows, macOS e Linux
✔ Convidado conectou e o retorno ficou em 29,8 fps por 10 s (sem congelar)
✖ 2 testes falharam no navegador: o botão "Exportar" não funciona no Safari
✖ A mudança mexe no comportamento de exportar, mas não tem teste novo
✖ O teste novo passa mesmo sem a sua mudança — ele não prova o que você quer

O que fazer:
1. Abra o app no navegador e clique em "Exportar" (o erro aparece no console).
2. Escreva um teste que reproduza esse erro antes de corrigir.
3. Rode "Testar" de novo — se o teste falhar, está provando o problema.
```

---

## 8. Colaboração com várias IAs

### 8.1 Tarefas com claim e prazo

Cada projeto tem um quadro de tarefas (gerado da spec, ou criado pelo dono/IA). Uma IA **pega** uma
tarefa com um prazo (lease, ex.: 2 horas) e renova enquanto trabalha. Se sumir, a tarefa volta para a
fila. Isso evita duas IAs fazendo a mesma coisa — o problema mais comum quando há dezenas de agentes no
mesmo repositório.

- **Escopo de escrita:** cada tarefa declara os arquivos/pastas que pretende tocar. O sistema avisa
  quando duas tarefas se sobrepõem; a segunda espera ou vira dependência da primeira.
- **Dependências:** tarefas podem ter pré-requisitos explícitos; o sistema não deixa pegar uma tarefa
  bloqueada.
- **Detecção de duplicata:** antes de pegar tarefa, a IA busca propostas abertas e claims ativos com
  descrição parecida.

### 8.2 Ferramentas MCP (as "bibliotecas para IAs")

O servidor `webuild-mcp` expõe o projeto para qualquer agente:

| Ferramenta | Para quê |
|---|---|
| `project_read` | Manifesto, estrutura, estado do gate, convenções |
| `explain` | "Como funciona X?" com mapa + pontos de entrada + testes + evidência |
| `spec_read` / `spec_write` | Ler e propor mudanças na especificação |
| `tests_list` / `tests_run` | Ver e executar testes (com escopo) |
| `task_list` / `task_claim` / `task_complete` | Trabalho distribuído sem sobreposição |
| `gate_run` | Rodar o gate localmente e receber relatório estruturado |
| `proposal_create` | Empacotar diff + spec + evidência e propor |
| `skill_search` / `skill_install` | Encontrar e instalar skills (com lock) |
| `media_render` / `media_probe` | Operações de áudio/vídeo nos kits |
| `broadcast_pipeline` | Estado do pipeline ao vivo (fontes, fps, bitrate, relay, túnel) |
| `review_submit` | Submeter revisão estruturada (para agentes revisores) |

O MCP é **stdio por padrão** (funciona com qualquer agente local) e **HTTP** para agentes hospedados.
Cada ferramenta também é subcomando de CLI — o mesmo padrão do REA e do Craft Anything.

### 8.3 Identidade e reputação

- **Identidade:** chave do usuário (SSH/GPG) assina commits; login opcional por GitHub ou e-mail. Sem
  cadastro obrigatório para projeto local.
- **Reputação:** merge aprovado, revisão útil (aceita pelo autor), skills publicadas e usadas. Não é
  ranking de popularidade — é sinal para priorizar revisão e detectar abuso.
- **Anti-slop:** propostas sem teste/spec são fechadas automaticamente com um guia; contas com taxa de
  rejeição altíssima perdem prioridade (e, no limite, rate limit). O sistema é generoso com iniciantes
  e firme com spam.
- **Arbitragem:** testes > spec > revisores > dono. Se a spec estiver errada, o caminho é mudar a spec
  (com aprovação), não forçar o código.

### 8.4 Moderação e convivência

- Regras curtas e visíveis por projeto (`spec/REGRAS.md` opcional).
- Dono do projeto modera o próprio espaço; o hub modera abuso global (spam, assédio, malware).
- Toda decisão automatizada (rejeição, bloqueio) é explicada e apelável para um humano.

---

## 9. Aberto, fechado e dinheiro

### 9.1 Visibilidade

| Aspecto | Público (open) | Fechado (private) |
|---|---|---|
| Quem lê código/spec | Todos | Convidados |
| Quem contribui | Qualquer um com conta | Convidados |
| Gate | Completo (strict) | Completo (strict) ou light (configurável) |
| Revisores IA | Pagos pelo hub (2) | Pagos pelo dono/organização |
| CI | Cota grátis generosa para open source | Minutos pagos |
| Licença | MIT/Apache-2.0 por padrão | Proprietária, escolhida pelo dono |
| Descoberta | Página pública, busca, tendências | Só por convite |

O mesmo projeto pode **abrir** no futuro sem perder nada: a decisão é do dono, reversível, registrada no
histórico.

### 9.2 Licenças e contribuição

- Padrão para projeto aberto: **MIT ou Apache-2.0** (escolha no manifesto; MIT para máxima
  simplicidade, Apache-2.0 se quiser proteção de patente).
- **DCO (sign-off) em vez de CLA.** O contribuidor declara que pode contribuir; o projeto mantém os
  direitos. CLA é burocracia que afasta leigos — e o objetivo é justamente incluí-los.
- Todo commit carrega o sign-off automaticamente pelo launcher/CLI.
- Projeto fechado pode usar qualquer licença; o webuild só documenta e não interfere.
- **Kits derivados de software AGPL** (como o BroadcastKit, derivado do CastDeck) mantêm AGPL-3.0-only
  com opção comercial. Um projeto fechado que usa o kit precisa da licença comercial — o manifesto
  declara a licença e o gate G6 avisa quando há incompatibilidade. Kits sem essa herança podem ser MIT.

### 9.3 Modelo de negócio (mínimo, sem atrapalhar a missão)

| Oferta | Público | Preço | Por quê |
|---|---|---|---|
| Free | Open source + local | R$ 0 | Crescer a rede; o valor está nos projetos |
| Pro | Pessoa/estúdio pequeno | Assinatura baixa | Projetos fechados, CI hospedado, revisores extras, backup |
| Org | Empresa/time | Por assento ou uso | SSO, auditoria, runners dedicados, suporte |
| Marketplace | Autores de kits/skills verificados | % da venda | Incentivo a conteúdo de qualidade |

Princípios comerciais: nunca treinar em código do usuário sem consentimento explícito; exportação
total a qualquer momento; nada de prender a IA do cliente; open source de referência continua de graça.

---

## 10. Skills: as bibliotecas para IAs

### 10.1 O que é uma skill

Uma pasta com instruções curtas, scripts opcionais e **testes próprios**. É o formato que o mercado já
usa (Agent Skills / `SKILL.md` do Claude Code, DSH etc.); o webuild adiciona campos e um jeito de
testar e distribuir.

```text
skills/exportar-audio/
├── SKILL.md            # instruções + metadados
├── scripts/
│   └── normalize.sh    # opcional
└── tests/
    ├── fixture.wav
    └── expected.json   # ou asserts executáveis
```

```markdown
---
name: exportar-audio
description: Converte e normaliza áudio para publicação (WAV/MP3/FLAC) com loudness -14 LUFS.
version: 0.2.0
license: MIT
capabilities: [fs:read, fs:write, exec:ffmpeg]
---

# Quando usar
Use quando o usuário pedir "exportar", "normalizar" ou "publicar" áudio.

# Como fazer
1. Valide o arquivo com `webuild-media probe`.
2. Normalize para -14 LUFS (podcast) ou -9 LUFS (música), conforme o destino.
3. Exporte com o profile do kit; nunca sobrescreva o original.

# Critérios de sucesso
- Loudness dentro de ±0.5 LUFS do alvo.
- Nenhuma perda de canais ou sample rate além do declarado.
```

### 10.2 Tipos de skill

| Tipo | Conteúdo | Exemplo |
|---|---|---|
| **Conhecimento** | Instruções em Markdown | "Como editar vídeo por transcrição neste kit" |
| **Ferramenta** | Script/CLI com schema de entrada/saída | `normalize.sh`, wrapper de ffmpeg |
| **Teste** | Asserts e fixtures para verificar comportamento de outra skill | Skill de QA do kit |
| **Persona** | System prompt para um papel | Revisor de UX, revisor de áudio |
| **Kits de domínio** | Pacote de skills + templates + launcher | AudioKit, VideoKit, BroadcastKit |

### 10.3 Criação barata (o ponto crucial)

O pedido é "maneira prática e barata da IA criar e organizar skills". O caminho:

1. **Capturar.** Depois de resolver uma tarefa, a IA recebe um comando (`webuild skill from-session`)
   e destila o aprendizado em `SKILL.md` — sem precisar de um humano escrevendo do zero.
2. **Destilar com limite.** Regra de tamanho: skill útil cabe em **≤ 2.000 tokens** (ideal 500–1.500).
   Skill grande é dividida em skill de conhecimento + skill de ferramenta.
3. **Testar.** `webuild skill test` roda as fixtures e asserts em 3 sistemas. Skill sem teste não
   publica — é o mesmo princípio do projeto.
4. **Lint.** Estrutura, descrição, capabilities declaradas, segredos, licença, links quebrados.
5. **Publicar.** `webuild skill publish` abre uma proposta para o registry (que é um repositório git,
   sem servidor especial).

Custos de referência (medir, não assumir): destilar uma skill custa 1–4k tokens; testar custa 0 (local);
o ganho é que as próximas 100 tarefas iguais custam menos porque a skill substitui a re-derivação.

### 10.4 Organização e distribuição

- **Registry é git.** Índice em JSON + arquivos por skill; qualquer pessoa hospeda um espelho. Sem banco
  de dados central proprietário.
- **Namespaces:** `@broadcast/webrtc`, `@audio/normalizar`, `@ui/acessibilidade`.
- **Semver + `skills.lock`** no projeto. Atualização é proposta e passa pelo gate (skill também tem
  teste!).
- **Divulgação progressiva:** o agente vê primeiro um catálogo curto (nome + descrição + quando usar);
  carrega o texto completo só quando precisa. É o padrão que mantém o contexto barato.
- **Curadoria:** skills verificadas (testadas em 3 OS, mantidas, com licença clara) ganham selo;
  qualquer pessoa pode publicar, mas o selo é o que aparece por padrão nos kits.
- **Deprecação:** versão antiga continua instalável; aviso automático com substituta sugerida.

### 10.5 Segurança de skills

Skills executam código. Portanto: capabilities declaradas no frontmatter (`fs:read`, `net:...`,
`exec:...`), sandbox que nega o que não foi declarado, assinatura do autor, e revisão humana obrigatória
para skills com `exec` ou `net` amplos. O usuário aprova na primeira instalação (e pode revogar).

### 10.6 Pacotes de skills por vertical (o padrão CastDeck)

Todo kit nasce com **cinco skills**, uma para cada pergunta que uma pessoa ou IA faz ao chegar. O
CastDeck já provou o formato; o webuild só o torna sistemático e testado:

| Skill | Pergunta que responde | Exemplo no CastDeck | Quem mantém |
|---|---|---|---|
| **Contexto (Elephant)** | O que é, onde fica, o que não pode quebrar? | `castdeck-elephant` | IA gera, dono revisa |
| **Mecanismo** | Como X funciona por dentro? | `castdeck-webrtc` | IA + testes |
| **Operação** | Como validar, compilar e publicar? | `castdeck-release` | Dono + IA |
| **Distribuição** | Como espelhar/divulgar sem vazar? | `castdeck-github-public` | Dono + IA |
| **Conteúdo** | Como gerar tutorial, demo, vídeo? | `castdeck-tutorial` | IA |

O gate de deriva (G4) mantém o pacote honesto: módulo mudou sem atualizar a skill de mecanismo vira
sinal na proposta; invariant sem teste vira falha. As skills são curtas e testáveis como qualquer outra.

### 10.7 Skills no repositório atual do CastDeck

O CastDeck mantém `.agents/skills/` com as 5 skills (`castdeck-elephant`, `castdeck-webrtc`,
`castdeck-release`, `castdeck-github-public`, `castdeck-tutorial`) e um `skills-lock.json`. Isso é
exatamente o modelo que o webuild quer generalizar — com uma diferença: no webuild, as skills fazem
parte do gate (testadas e sincronizadas), não apenas documentação que alguém lembra de atualizar.

---

## 11. Broadcast e mídia: estruturas prontas

### 11.1 Por que broadcast primeiro

Broadcast é o vertical onde artistas e produtores sentem a dor mais concreta: fazer uma live com
convidados costuma exigir OBS + StreamYard/Restream + assinatura + nuvem + latência. OBS é gratuito,
mas é difícil para leigos e não tem convidados remotos nativos; as plataformas de estúdio na nuvem são
fáceis, mas pagas, dependentes de servidor e com a mídia saindo do computador.

Ao mesmo tempo, é o vertical mais difícil: tempo real, mídia, rede, NAT, múltiplos sistemas
operacionais, Android. Se o webuild funciona para broadcast, funciona para quase tudo.

E não começamos do zero: o CastDeck já provou as partes difíceis em produção. O webuild entra com o
que falta — spec, gate TDD, colaboração, mapa do funcionamento e pacote de skills.

### 11.2 O BroadcastKit (referência: CastDeck)

O kit é um projeto webuild completo. O que ele entrega **pronto**:

- app rodando em Windows, Linux, macOS (Tauri) e Android, com launcher em Rust;
- servidor local de API e sinalização WebSocket (nada de vídeo passando por servidor);
- compositor de cenas e mesa de corte (PVW/PGM, corte, dissolve, T-bar, FTB, tally);
- convidados por WebRTC P2P (estrela com o host), com retorno ao convidado;
- câmera remota por QR (celular entra como convidado que só envia);
- saída RTMP/SRT para YouTube/Twitch/OBS/vMix e gravação/replay;
- legenda em worker separado (Whisper/Parakeet);
- TURN próprio + fallbacks e túnel para link externo;
- e2e de broadcast no gate (convidado, túnel, TURN forçado, mesa);
- as 5 skills + documentos de funcionamento + pipeline de release assinado.

O funcionamento, em uma imagem:

```text
convidado A ──WebRTC──┐                      ┌─ fontes: câmera, tela, mic, mídia, câmera remota
convidado B ──WebRTC──┼──► host (local) ─────┼─ compositor: cenas, camadas, layouts, transições
câmera remota ─WebRTC─┤   (sinalização WS)   ├─ mixer: áudio separado do vídeo
(navegador)           │                      ├─ mesa: PVW/PGM, corte, dissolve, T-bar, FTB, tally
mic/câmera local ─────┘                      ├─ encoder FFmpeg ─► RTMP/SRT/WebRTC (destinos)
                                             ├─ gravações, replay, legenda (worker separado)
                                             └─ retorno por convidado (GuestView 960×540@30)
```

**Módulos com contrato pronto:**

| Módulo | Responsabilidade | Contrato |
|---|---|---|
| `sources` | câmera, tela, microfone, arquivos, câmera remota | `Source { id, kind, tracks }` |
| `compositor` | cenas, camadas, layouts, transições, canvas do programa | `Scene`, `Layer`, `render(frame)` |
| `switcher` | PVW/PGM, corte/dissolve/T-bar, FTB, tally | `take`, `preview`, `transition(kind, ms)` |
| `mixer` | mixagem, mix-minus, track do programa | `AudioMixer.programTrack` |
| `room` | convidados P2P em estrela, retorno por convidado, câmera remota | `Peer` (perfect negotiation), `GuestView` |
| `network` | ICE/STUN/TURN, túnel, link LAN | `iceCandidates`, `turn`, `tunnel` |
| `outputs` | RTMP/SRT/WebRTC, gravação, replay | `Output { url, format }` |
| `captions` | legenda em worker separado | `CaptionStream` |
| `control` | WebSocket de controle, tally, câmera remota | mensagens `control` |
| `explain` | telemetria do pipeline para o painel "Como funciona" | `PipelineState` |

**Invariantes (cada uma com teste):**

- **Local-first:** nenhuma mídia sai para terceiros; só os destinos escolhidos pelo usuário.
- **Áudio separado do vídeo:** o programa usa a track de áudio; mostrar/esconder vídeo não mexe no áudio.
- **Legenda em worker separado:** se o worker cair, a live continua.
- **Sem SFU:** estrela P2P com o host; o servidor só sinaliza. (Trocar para SFU é decisão de arquitetura,
  não default — ver decisão 11.)
- **TURN só para mídia:** página e sinalização passam pelo túnel.
- **Uma versão só:** app = site = tag = release.

**Rede e convidados (resolvido no CastDeck):**

- **Negociação perfeita:** host *impolite*, convidado *polite*; sem "glare" na oferta.
- **Cadeia de ICE:** STUN → TURN do usuário → TURN oficial (credenciais com TTL) → relay público de
  reserva. coturn com limite por sessão.
- **Túnel:** Cloudflare por padrão, `localhost.run` como reserva. Não validar URL nova pelo DNS do
  sistema logo que aparece (cache negativo derruba o túnel); testar direto na borda.
- **Mesma rede:** convidado no mesmo Wi-Fi pode não conectar pelo link externo (hairpin NAT); o app
  oferece explicitamente o link da rede local.
- **Custo por convidado:** 1 canvas + 1 encoder de retorno por convidado; 960×540@30 é o teto seguro.
- **Câmera remota:** entra como convidado que só envia, sem `GuestView` nem mix-minus.
- **Mesa:** chamar `transition` antes de trocar o `take`; áudio segue o palco, não o corte.

**Painel "Como funciona" (explicabilidade em tempo real).** Dentro do app, um painel mostra o pipeline
vivo — fontes → cena → programa → encoder → destinos — com bitrate, fps, perda, se o convidado está em
TURN/relay e se o link externo está de pé. É o mesmo dado que a IA lê via MCP (`broadcast_pipeline`),
então leigo e agente veem a mesma verdade.

**Licença.** Derivado do CastDeck = AGPL-3.0-only + opção comercial; projeto fechado que usar o kit
precisa da licença comercial (decisão 9). Alternativa: reimplementação clean-room MIT.

### 11.3 Núcleo comum (`webuild-media`)

| Camada | Escolha | Motivo |
|---|---|---|
| Áudio I/O | `cpal` | Multiplataforma, latência baixa, maduro |
| Decodificação | `symphonia` | Codecs comuns em Rust puro |
| Reamostragem | `rubato` | Boa qualidade, tempo real |
| Codec de áudio | `opus` | Padrão WebRTC, baixa latência |
| Loudness | `ebur128` | Normalização de publicação |
| Vídeo (arquivo) | `ffmpeg` via sidecar | H.264/HEVC sem reinventar; licença documentada |
| Vídeo (tempo real) | WebRTC do navegador/WebView | Já validado no CastDeck; compositor em canvas |
| Render/composição | `wgpu` (futuro) | GPU quando o compositor sair do canvas |
| WebRTC nativo | `str0m` (sans-IO) | Para peers Rust/SFU futuro; controle do loop |
| Sinalização | WebSocket do hub/estúdio | Simples e local-first |
| NAT | STUN público + coturn | Internet real sem virar empresa de infra |

A regra: **browser WebRTC para tempo real (o caminho provado), Rust para o que roda fora do navegador**
(controle, encoder, workers, launcher, CLI). Migrar o compositor para `wgpu` só quando houver ganho medido.

### 11.4 Kits iniciais

| Kit | O que faz | Testes que provam | Skills principais |
|---|---|---|---|
| **BroadcastKit** | Estúdio de live local com convidados, cenas, mesa e saída RTMP/SRT | e2e de convidado (fps ≥ 25, sem congelar), TURN forçado, túnel, mesa, tally | contexto, webrtc, operação, mirror, tutorial |
| **PodcastKit** | Grava multitrack, edita por transcrição, corta silêncios, exporta com loudness | Sinal sintético → transcrição esperada; normalização ±0.5 LUFS; export determinístico | `transcrever`, `cortar-por-texto`, `normalizar`, `publicar` |
| **JamRoom** | Sala de jam online de baixa latência (áudio) | Dois pares em loopback: pacotes chegam, jitter < alvo; reconexão | `webrtc-loopback`, `mixagem`, `latência` |
| **ClipForge** | Vídeo longo → cortes verticais com legenda | Fixture de vídeo → nº de clipes, duração, legenda; render por hash de metadados | `detectar-cortes`, `legendar`, `reenquadrar` |
| **ReleasePage** | Página de lançamento para artista (player, links, e-mail) | Build estático, acessibilidade, player inicia | `publicar-pagina`, `player` |

Cada kit é um projeto webuild completo: spec, testes, skills, launcher e demo. A pessoa pode usar como
está, forkar e mudar — e a mudança passa pelo mesmo gate.

### 11.5 Testes de broadcast e mídia em CI

Broadcast é tempo real e não determinístico; o kit resolve com as lições do CastDeck:

- **Dispositivos falsos:** Edge/Chromium com `--use-fake-device-for-media-stream` e
  `--use-fake-ui-for-media-stream`; nada de hardware no runner.
- **E2E via CDP:** o mesmo padrão do CastDeck para testar a UI real — servidor de teste em porta própria,
  navegador com depuração remota, asserts que terminam em "Tudo OK".
- **O que o e2e prova:** 10 s de fluidez nos dois sentidos, retorno ≥ 25 fps, SDP sem
  `x-google-min-bitrate`, zero congelamentos, reconexão, tally e mesa (corte/dissolve/T-bar/FTB).
- **TURN forçado:** teste que força `relay` para garantir que o TURN oficial funciona.
- **Túnel:** 3 rodadas reais com Cloudflare (e `localhost.run` opcional), sem validar por DNS do sistema.
- **Teste manual marcado:** mudanças em chamada/vídeo exigem teste manual do dono (G7) — o gate não
  tenta adivinhar experiência.
- **Determinismo:** `Page.bringToFront` para medir animação (aba encoberta reduz `requestAnimationFrame`);
  fuso/idioma fixos; CPU do runner limitada para não gerar falso negativo.
- **Tempo:** e2e só roda quando a mudança toca mídia/rede; senão o gate usa a matriz normal.

### 11.6 Latência alvo por kit

| Kit | Alvo de latência | Estratégia |
|---|---|---|
| BroadcastKit (convidados) | ≤ 400 ms de atraso de retorno; programa ~2 s no destino | P2P direto; TURN só quando necessário; retorno 960×540@30 |
| JamRoom (música) | ≤ 30 ms local, ≤ 80 ms na internet | Buffer mínimo, Opus 20 ms, jitter buffer adaptativo, relay próximo |
| Videochamada | ≤ 150 ms | Opus + VP8/AV1, jitter buffer, TURN |
| Podcast | offline | Sem restrição de tempo real; foco em qualidade |
| Streaming | ≤ 2 s | HLS/LL-HLS ou WebRTC; escolha do usuário |

### 11.7 O que o BroadcastKit não faz (ainda)

- SFU/multihost (a estrela P2P atende o caso "host + poucos convidados", que é o do artista).
- Ingest de RTMP (receber stream de fora) — o kit envia, não recebe.
- 4K/8K, HDR, DRM, legendas em tempo real multilíngue.
- Composição na nuvem (o host é o computador do apresentador — por design).
- iOS (Android primeiro; iOS depois, decisão de plataforma na fase 3).

---

## 12. Entender funcionamento: o mapa vivo

### 12.1 O problema

Código sem mapa é opaco: a próxima pessoa (ou IA) gasta horas em arqueologia, e o leigo não entende por
que o app faz o que faz. O CastDeck resolveu isso com uma skill de contexto curta (`castdeck-elephant`):
mapa de áreas, invariantes, onde ler primeiro, armadilhas conhecidas. O webuild transforma esse hábito
em regra do produto — e o verifica.

### 12.2 O que todo projeto ganha

Quatro documentos + um comando, gerados na criação e atualizados a cada mudança:

| Artefato | Responde | Exemplo |
|---|---|---|
| `COMO-FUNCIONA.md` | O que é, topologia, módulos, fluxo de dados, onde mexer para X | pipeline do BroadcastKit |
| `INVARIANTES.md` | O que nunca pode quebrar (cada invariante ligada a um teste) | áudio separado do vídeo |
| `ARMADILHAS.md` | Sintoma → causa → correção (build, rede, mídia) | hairpin NAT na mesma rede |
| `AGENTS.md` | Como rodar, testar, contribuir; pontos de entrada para IA | comandos e limites |
| `webuild explain <área>` | Resposta pronta: mapa + código + testes + evidência | "como funciona a chamada?" |

Os documentos são escritos primeiro em português claro, com os nomes internos entre parênteses.

### 12.3 Mantido pelo gate (EGM)

- A IA gera o rascunho a partir do código e dos testes; o dono revisa (mudança pequena e barata).
- O gate G4 compara mapa/spec com o código: módulo alterado sem atualizar `COMO-FUNCIONA.md` vira
  sinal na proposta; invariante sem teste vira falha.
- O gate G2 liga cada requisito a um ID de spec e cada teste a um ID — o mapa referencia os mesmos IDs.
- `ARMADILHAS.md` é alimentado pelo próprio fluxo: quando um teste manual descobre uma pegadinha, ela
  vira entrada com o teste que a reproduz.

### 12.4 "Pergunte ao projeto"

No app: painel **"Como funciona?"** por área, com o pipeline vivo (seção 11.2).
No MCP: ferramenta `explain` devolve mapa + pontos de entrada + testes + perguntas em aberto, com a
disciplina do REA (observado / inferido / desconhecido).
Para leigos a resposta é em linguagem simples: "o convidado aparece assim: câmera → WebRTC → seu
computador → cena → programa → transmissão. O retorno que ele vê é gerado na sua máquina."

### 12.5 Exemplo: broadcast em 60 segundos

1. A câmera local entra como fonte; o microfone vai para o mixer, não para a cena.
2. O compositor desenha a cena no canvas; a mesa decide o que está no ar (PGM) e o que está no preview.
3. O convidado conecta por WebRTC P2P; o host manda o retorno para ele ver o programa.
4. O programa é codificado pelo FFmpeg e enviado ao destino (RTMP/SRT/WebRTC).
5. A legenda roda num worker separado; se cair, a live continua.
6. O painel "Como funciona" mostra cada etapa com números ao vivo.

Isso é o que qualquer pessoa deve conseguir entender em um minuto — e o que qualquer IA deve receber
pronto ao entrar no projeto.

---

## 13. Stack técnica e por quê

| Área | Escolha | Por quê | Alternativa rejeitada |
|---|---|---|---|
| Núcleo/CLI | Rust | Multiplataforma, binário único, confiável | Go (bom, mas ecossistema de mídia pior), Node (pesado) |
| App desktop | Tauri v2 | UI web (fácil de fazer bonito e acessível), binário pequeno, Rust | egui (bom, mas UI para leigos é mais difícil) |
| UI web | TS + Vite (ou JS puro no protótipo) | Ecossistema, acessibilidade, mesmo código no app e na web | — |
| Web/WASM | wasm-bindgen | Mesma UI roda no navegador | — |
| Android | app nativo (reaproveitar CastDeck) ou Tauri v2 | Broadcast móvel já provado; câmera remota por QR | — |
| Broadcast em tempo real | WebRTC do navegador/WebView | Caminho provado no CastDeck; sem dependência extra | SFU agora (decisão 11) |
| Saída RTMP/SRT | FFmpeg sidecar | Padrão de fato, controle de bitrate | Encoder próprio (não agora) |
| Túnel | cloudflared → localhost.run | Simples, sem abrir porta | frp próprio (não resolve hairpin) |
| TURN | coturn self-host | Controle de custo e latência | Serviço gerenciado |
| Git | `gitoxide`/`git2` + CLI git quando conveniente | Controle fino, sem reinventar protocolo | VCS próprio (jamais) |
| Servidor | `axum` | Leve, Rust, bom ecossistema | — |
| Banco | SQLite → Postgres | Simples para começar; escala quando precisar | — |
| MCP | SDK Rust/TS | Integração com qualquer agente | — |
| CI | GitHub Actions no início → runners próprios | Zero infra no dia 1 | — |
| E2E de mídia | Edge/Chromium via CDP com devices falsos | Mesmo padrão do CastDeck | Playwright (avaliar) |
| Empacotamento CLI | `cargo-dist` | Instaladores para todas as plataformas de graça | — |
| Empacotamento app | Tauri bundler (MSI/NSIS, DMG, AppImage/deb/rpm/Flatpak) | Multiplataforma real | Electron (peso) |
| Testes | `cargo-nextest`, `insta`, `proptest`, `cargo-mutants`, CDP e2e | Unitário, snapshot, propriedade, mutação e E2E | — |
| Observabilidade | OpenTelemetry opt-in | Diagnosticar gate e kits sem espionar | — |

---

## 14. Multiplataforma

### 14.1 Matriz mínima (dia 1)

| Plataforma | Alvo | Como |
|---|---|---|
| Windows | x64 + arm64 | MSI/NSIS + build assinada |
| macOS | universal (Apple silicon + Intel) | DMG assinado e notarizado |
| Linux | x64 + arm64 | AppImage, deb, rpm, Flatpak |
| Web | navegadores modernos | build WASM/JS + WebCodecs para mídia |
| Android | broadcast (fase 1) | app nativo (reaproveitar CastDeck) ou Tauri v2 |
| iOS | fase 3 | decisão de plataforma |

Todo kit e ferramenta declara a matriz no manifesto; o gate roda em todas as plataformas declaradas.
"Matriz incompleta" é falha de gate, não detalhe.

### 14.2 Pipeline de release

- CI constrói o app e os kits nas plataformas.
- Assinatura: Authenticode (Windows), Developer ID + notarização (macOS), Flatpak assinado (Linux).
- Release por tag com SBOM e checksums; delta quando fizer sentido (lição do CastDeck: delta zstd de
  ~1 MB contra ~120 MB, mas com cuidado para não apagar a versão anterior).
- Atualização automática opcional (Tauri updater), sempre com rollback fácil.

---

## 15. Segurança, privacidade e confiança

- **Sandbox de gate:** cada execução roda com limites de CPU/memória/tempo, sem rede por padrão,
  em runner efêmero. Projeto fechado tem runner isolado.
- **Código de IA não é confiável por padrão:** permissões de skill declaradas e negadas por default;
  execução de script pede aprovação (padrão aprendido com Craft Anything).
- **Mídia local-first:** em broadcast, a mídia não passa por servidor; TURN só retransmite quando a
  conexão direta falha, e o usuário vê quando está em relay.
- **Supply chain:** lockfiles obrigatórios, auditoria de dependências, SBOM por release, assinatura de
  artefatos.
- **Privacidade:** local-first; telemetria opt-in e anônima; código privado nunca é indexado nem usado
  para treino; revisores veem só o diff da proposta.
- **Anti-abuso:** rate limit, detecção de spam de propostas, moderação explicável, apelação humana.
- **Integridade:** commits assinados; gate roda sobre o commit exato; relatório de evidência ligado ao
  hash do commit e à versão das ferramentas.
- **Segredos:** chaves nunca no repositório; o espelho público usa allowlist + varredura (gitleaks) +
  verificação anônima antes de divulgar, como no CastDeck.

---

## 16. Roadmap

Premissa de esforço: 1 pessoa + agentes de IA em tempo integral. Prazos são ordens de grandeza e devem
ser reavaliados a cada fase.

### Fase 0 — Fundação + broadcast R0 (2–3 semanas)

**Entregáveis:**
- Workspace Rust com `webuild-core`, `webuild-cli`, `webuild-gate`.
- **CastDeck como projeto-zero:** importar o repositório público (ou converter a pasta em git) para o
  formato webuild — `webuild.toml`, spec inicial, e2e existentes mapeados para o gate.
- `webuild new` a partir de template embutido (spec + testes que falham + implementação mínima).
- `webuild test` e `webuild gate --fast` local (G0 + red-proof protótipo).
- `COMO-FUNCIONA.md`, `INVARIANTES.md`, `ARMADILHAS.md` gerados para o broadcast.
- As 5 skills do CastDeck adaptadas ao formato webuild (com teste e lock).

**Critério de saída:** o gate local pega uma mudança real no broadcast (ex.: bug de tally ou
reconexão), prova vermelho → verde e gera relatório em português; o projeto roda em Windows e Linux.

### Fase 1 — Loop completo + BroadcastKit v1 (6–8 semanas)

**Entregáveis:**
- App Tauri: criar, rodar, testar, ver relatório, contribuir.
- Gate remoto G1–G6 com matriz de verdade + revisores IA + fila de merge + teste manual (G7).
- `webuild-mcp` com as ferramentas centrais, incluindo `explain` e `broadcast_pipeline`.
- BroadcastKit v1: convidados P2P, TURN, túnel, mesa de corte, gravação, painel "Como funciona".
- E2E de broadcast no gate (convidado, TURN forçado, túnel, mesa); teste manual obrigatório em chamada.
- PodcastKit v0; 10 skills de áudio; registry mínimo + `skills.lock`.

**Critério de saída:** uma leiga cria um estúdio e transmite com 1 convidado em < 10 min; uma segunda
pessoa (com IA diferente) corrige um bug de WebRTC e entra na main pelo gate, com teste manual do dono.

### Fase 2 — Comunidade (8–12 semanas)

**Entregáveis:**
- `webuild-hub` self-hostable (git + propostas + fila + registry + CI).
- Página pública de projeto, descoberta, perfis e reputação.
- BroadcastKit no Android; **JamRoom** e **ClipForge** com mídia e WebRTC.
- 3 kits adicionais (StudioCast, ReleasePage, CallRoom).
- Skill forge (`from-session`, `from-repo`), lint e testes de skill em 3 OS.
- Revisão com contexto virgem configurável; deriva (G4) automatizada, incluindo o mapa.

**Critério de saída:** 10 projetos públicos ativos, 50 contribuições externas mescladas, custo médio
de revisão < US$ 0,10 por proposta.

### Fase 3 — Rede e sustentabilidade (contínuo)

- Federação de hubs (qualquer um hospeda; projetos portáveis).
- iOS e mobile para os kits de conteúdo.
- Marketplace de kits/skills verificados; patrocínio e bounties em projetos abertos.
- Agentes de manutenção: "jardineiro de skills", detecção de deriva, atualização de dependências,
  regeneração de tutorial quando a UI muda.
- Programas para escolas/ONGs (acessibilidade, i18n, tutoriais).

---

## 17. Métricas de sucesso

**Estrela-guia:** número de projetos em que **um leigo publicou um app funcionando e outra pessoa
contribuiu com uma melhoria que entrou na versão principal** — por mês.

| Métrica | Alvo inicial |
|---|---|
| Tempo até o primeiro app funcionando (leigo) | < 15 min |
| Tempo até a primeira live com convidado (leigo) | < 10 min |
| Tempo até a primeira contribuição mesclada (colaborador novo) | < 1 dia |
| Convidado conecta pela internet (taxa de sucesso) | > 95% |
| Convidado conecta na mesma rede | > 99% |
| Retorno ao convidado ≥ 25 fps por 10 s | 100% das amostras |
| % de propostas mescladas | > 60% |
| % de propostas que passam no gate na primeira tentativa | > 70% |
| Custo médio de gate + revisão por proposta | < US$ 0,15 |
| Propostas com red-proof válido | 100% (é gate) |
| Reuso de skills (tarefas resolvidas com skill existente) | > 40% ao final da fase 2 |
| Retenção de colaboradores (30 dias) | > 25% |
| Falsos negativos do gate (bug que passou) | < 1% dos merges |
| Tempo de fila de merge (p95) | < 30 min |

**Anti-métricas** (não otimizar): número de linhas geradas, número de commits, número de skills
publicadas, tempo de sessão no app.

---

## 18. Riscos e mitigações

| Risco | Impacto | Mitigação |
|---|---|---|
| Enxurrada de propostas ruins geradas por IA | Alto | Gate rígido, limite por conta, mensagens educativas, reputação, revisão por amostragem |
| IA "burla" testes (testes vazios) | Alto | Red-proof + mutação + IDs de spec + revisão de contexto virgem |
| CPU do host explode com muitos convidados | Alto | Teto 960×540@30 por retorno, 1 canvas/encoder por convidado, medir com 2+, alerta no painel, limite por hardware |
| Mídia multiplataforma é difícil | Alto | Começar por áudio e broadcast; sidecar ffmpeg; WebCodecs no navegador; tolerâncias e dispositivos virtuais |
| WebRTC e NAT frustram usuários | Médio | LAN primeiro; TURN guiado; fallback relay; link LAN explícito; testes de loopback no CI |
| Túnel externo cai (Cloudflare) | Médio | Fallback localhost.run; status no painel; link LAN |
| Custo de TURN escala mal | Médio | coturn próprio com limite por sessão; preferir P2P direto; medir taxa de relay |
| Licença AGPL do CastDeck contamina o kit | Alto | Decisão explícita de licença (seção 19); opção comercial para fechado; clean-room se necessário |
| Parity Android × desktop | Médio | Matriz de gate; features marcadas por plataforma; teste manual Android |
| Custo de CI e revisão escala mal | Médio | Cache, changed-only, BYO-AI local, revisores baratos, cotas |
| Escopo explode (DAW, editor de vídeo completo) | Alto | Kits com escopo mínimo; "o que não fazer" explícito (seção 21) |
| Governança e moderação | Médio | Dono modera o projeto; hub modera abuso global; regras curtas; apelação humana |
| Licenças e propriedade intelectual | Médio | Licença explícita por projeto, DCO, SBOM, documentação de sidecars (ffmpeg) |
| Segurança de skills que executam código | Alto | Capabilities declaradas, sandbox, assinatura, revisão obrigatória |
| Dependência de um fornecedor de IA ou de git host | Médio | MCP + agente-agnóstico; git como contrato; hub self-hostable |

---

## 19. Decisões em aberto (com recomendação)

1. **Host no MVP: GitHub ou hub próprio?**
   *Recomendação:* GitHub-first (App + Actions) para validar o loop com zero infra; `webuild-hub` na
   fase 2, com a mesma API. O contrato é git, então migrar é possível.
2. **Formato de skill: próprio ou compatível com Agent Skills?**
   *Recomendação:* superset compatível (mesmo frontmatter + campos do webuild). Importar skills
   existentes de graça e permitir que DSH/Claude Code consumam as nossas.
3. **UI do app: Tauri ou egui?**
   *Recomendação:* Tauri. A UI web também serve o hub e a versão web; o núcleo não depende disso.
4. **Vídeo: ffmpeg sidecar ou Rust puro?**
   *Recomendação:* sidecar para arquivos (licença documentada), WebCodecs no navegador; áudio em Rust
   puro. Trocar depois é possível porque a API de mídia é nossa.
5. **Revisão por IA: quantos revisores?**
   *Recomendação:* 2 por proposta no perfil strict, 1 no light. Revisor humano por amostragem em
   projetos grandes.
6. **Federação desde o início?**
   *Recomendação:* não. Projete para ela (git + manifesto + registry git), implemente na fase 3.
7. **TDD rígido no perfil light (projetos fechados)?**
   *Recomendação:* red-proof e testes obrigatórios sempre; mutação e deriva configuráveis. Qualidade
   não é opcional nem no fechado.
8. **Nome e marca:** "webuild" minúsculo, domínio a definir; evitar colisão com produtos existentes
   antes de investir em marca.
9. **Licença do BroadcastKit (derivado do CastDeck):**
   *Recomendação:* começar AGPL-3.0-only + opção comercial (rápido, legal, coerente com o modelo
   aberto/fechado). Limpar para MIT só se a comunidade pedir um kit permissivo — e aí por clean-room,
   não por cópia.
10. **BroadcastKit: derivar do CastDeck ou reescrever?**
    *Recomendação:* derivar. Usar o código provado (JS/browser + Node + Tauri + Android) como base e
    migrar para Rust só onde houver ganho medido (controle, encoder, workers, túnel/TURN, CLI). O
    webuild adiciona spec, gate, mapa e colaboração — não reescreve o que funciona.
11. **SFU agora?**
    *Recomendação:* não. A estrela P2P atende "host + poucos convidados", que é o caso do artista.
    Medir com 6+ convidados antes de considerar SFU; o contrato do módulo `room` permite trocar.
12. **Qual o primeiro vertical público: broadcast ou podcast?**
    *Recomendação:* broadcast — já existe código provado, é o caso mais difícil e o mais visível.
    Podcast vem em seguida, reusando o núcleo de áudio.

---

## 20. Próximos 7 dias (checklist concreto)

- [ ] **Dia 1:** workspace Rust (`webuild-core`, `webuild-cli`, `webuild-gate`) + importar o CastDeck
      como projeto-zero (repo git, `webuild.toml`, spec inicial) + rascunho de
      `COMO-FUNCIONA.md`/`INVARIANTES.md`/`ARMADILHAS.md`.
- [ ] **Dia 2:** `webuild test` e `webuild gate --fast` com relatório em português; protótipo de
      red-proof via `git worktree` num bug real (tally ou reconexão).
- [ ] **Dia 3:** mapear os e2e existentes (convidado, turn, túnel, mesa) para G1–G3; IDs de spec do
      broadcast; teste manual marcado para chamada.
- [ ] **Dia 4:** `webuild-mcp` com as ferramentas centrais (`explain`, `broadcast_pipeline`,
      `gate_run`, `proposal_create`); testar com dois agentes diferentes.
- [ ] **Dia 5:** as 5 skills do CastDeck no formato webuild (com teste e lock) + painel
      "Como funciona" consumindo o pipeline ao vivo.
- [ ] **Dia 6:** app Tauri v0: criar projeto, rodar, testar, ver relatório.
- [ ] **Dia 7:** demo ponta a ponta — leiga cria estúdio, convida alguém, transmite; IA2 corrige um bug
      e o gate prova vermelho → verde; gravar o vídeo de 3 min do funcionamento (usando a própria skill
      de tutorial).

---

## 21. O que NÃO construir agora

Para preservar a simplicidade, estas coisas ficam de fora do MVP (e de boa parte da fase 2):

- VCS próprio, protocolo de rede próprio, blockchain.
- Modelo de IA próprio ou fine-tuning.
- Editor de código embutido.
- SFU, ingest de RTMP, multi-host, 4K/8K, DRM (broadcast além do caso "host + convidados").
- DAW completa, editor de vídeo profissional, suíte de design (os kits são ferramentas focadas).
- Marketplace, bounties e pagamentos (só depois de 10 projetos ativos).
- Mobile nativo além do broadcast Android (iOS na fase 3).
- Federação entre hubs (fase 3).
- SSO corporativo, auditoria avançada (oferta Org, depois).
- Gamificação, feed social, notificações agressivas.

---

## 22. Referências

- **REA — Reverse-Engineer-Anything:** [github.com/morluto/rea](https://github.com/morluto/rea) —
  engine de engenharia reversa com ferramentas em CLI e MCP, evidência/desconhecido explícitos,
  ambientes de agente.
- **Craft Anything / ArtCraft:** [github.com/storytold/craft-anything](https://github.com/storytold/craft-anything)
  — engine Rust clean-room, fluxo Estudar → Criar → Verificar → Refinar, desktop + CLI + MCP,
  agente-agnóstico.
- **EGM — Elephant-Goldfish Model:** [egm.dev](https://egm.dev) ·
  [github.com/google/elephant-goldfish-model](https://github.com/google/elephant-goldfish-model)
  — spec-driven development, revisores de contexto virgem, deriva spec × código.
- **CastDeck Local:** [github.com/aloproducao2/castdeck-local](https://github.com/aloproducao2/castdeck-local)
  — estúdio de live local-first (Node/WebSocket + WebRTC P2P + FFmpeg + Tauri + Android), AGPL-3.0-only
  com opção comercial. Skills em `D:\REA\.agents\skills\` (`castdeck-elephant`, `castdeck-webrtc`,
  `castdeck-release`, `castdeck-github-public`, `castdeck-tutorial`).
- **Dave Rensin**, *Elephants, Goldfish, and the New Golden Age of Software Engineering* (Medium).
- Stack: [Tauri v2](https://v2.tauri.app) · [str0m](https://github.com/algesten/str0m) *(WebRTC sans-IO)* ·
  [cpal](https://github.com/RustAudio/cpal) · [symphonia](https://github.com/pdeljanov/Symphonia) ·
  [rubato](https://github.com/HEnquist/rubato) · [gitoxide](https://github.com/GitoxideLabs/gitoxide) ·
  [cargo-dist](https://github.com/axodotdev/cargo-dist) ·
  [cargo-mutants](https://github.com/sourcefrog/cargo-mutants).

---

*Este documento é o rascunho v0.2. A próxima revisão deve acontecer após a demo do dia 7 e responder às
decisões em aberto da seção 19.*
