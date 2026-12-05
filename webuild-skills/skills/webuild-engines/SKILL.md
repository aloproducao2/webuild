---
name: webuild-engines
description: Use ao configurar, escolher ou depurar os motores de IA do webuild na interface (DeepSeek, OpenRouter, Claude/Anthropic API e agentes CLI como Claude Code). Cobre o assistente de configuração, chaves locais e do ambiente, teste de conexão, loop de ferramentas (ler/escrever/rodar gate), custo, erros HTTP e modo manual sem chave.
license: AGPL-3.0-only
version: 0.4.1
---

# webuild engines — motores de IA da interface

O webuild funciona com **BYO-AI**: você conecta o motor que quiser. Há dois tipos:

| Tipo | Como funciona | Exemplos |
|---|---|---|
| **API** | O webuild chama o provedor e executa as ferramentas | DeepSeek, OpenRouter, Claude (Anthropic) |
| **CLI** | O webuild executa um agente local já autenticado | Claude Code, Codex, Gemini CLI |

## Assistente de configuração (✨)

Abra pelo botão **✨** (ou ele abre sozinho quando nenhum motor está pronto). O assistente:

1. **Diagnostica o PC** — app desktop (WebView2), Git, curl, Node, cloudflared e agentes CLI.
2. **Detecta chaves no ambiente** — `DEEPSEEK_API_KEY`, `OPENROUTER_API_KEY`,
   `ANTHROPIC_API_KEY`. Se existirem, o motor correspondente já fica pronto sem colar nada.
3. **Testa a conexão** — cada motor tem "Testar conexão"; o resultado mostra latência ou o erro exato
   (chave inválida, modelo errado, CLI ausente).

```http
GET  /api/setup
POST /api/engines/test       { "id": "deepseek" }
POST /api/engines/test       { "id": "deepseek", "api_key": "...", "model": "...", "base_url": "..." }
```

O segundo formato testa **antes de salvar**. O teste não guarda a chave.

## Onde configurar

Interface → **⚙ Motores de IA** → *(opcional)* **✨ Configurar com assistente**. Também dá para
configurar pela API local:

```http
GET  /api/settings
POST /api/settings
{ "active": "deepseek",
  "engines": [{ "id": "deepseek", "base_url": "https://api.deepseek.com",
                "model": "deepseek-chat", "api_key": "sk-..." }] }
```

- **Chave vazia mantém a chave salva.** Use `"clear_key": true` para apagar.
- A API **nunca devolve a chave**: só `has_key` e `key_hint` (últimos 4 caracteres).
- As chaves ficam em `~/.webuild/settings.json`, no computador do usuário.
- Chaves de variáveis de ambiente são usadas em memória quando não há chave salva.

## Endpoints usados

- **OpenAI-compatível** (DeepSeek, OpenRouter, outros): `POST {base_url}/chat/completions`, header
  `Authorization: Bearer <chave>`.
- **Anthropic**: `POST {base_url}/v1/messages`, headers `x-api-key` e `anthropic-version: 2023-06-01`.

Modelos que costumam funcionar (ajuste conforme o catálogo do provedor):

- DeepSeek: `deepseek-chat` (barato, bom para loop de ferramentas).
- OpenRouter: `deepseek/deepseek-chat-v3.1`, `anthropic/claude-...`, `openai/gpt-...`.
- Anthropic: `claude-sonnet-4-5` (equilíbrio) ou modelos menores para tarefas simples.

## O loop de ferramentas

Para cada mensagem, o motor pode chamar (no máximo 16 passos):

| Ferramenta | O que faz | Cuidado |
|---|---|---|
| `list_files` | lista arquivos do projeto | ignora pastas de build |
| `read_file` | lê um arquivo | limite de tamanho |
| `write_file` | cria/sobrescreve arquivo | bloqueado em `.git/`, `target/`, `.webuild/`; caminho relativo |
| `run_gate` | roda o gate TDD | pode demorar; retorna o relatório |

O webuild faz **um passo por requisição**: manda o histórico, recebe texto/chamadas, executa, devolve o
resultado e repete. Ao terminar, o webuild roda o gate automaticamente.

## Custo e escolha

- Loop de ferramentas ≈ 3–8 chamadas por tarefa pequena; use modelo barato por padrão.
- Diff pequeno = menos tokens. O system prompt já pede ≤ 400 linhas.
- Não use modelo de raciocínio caro para tarefas triviais; troque no seletor do topo.

## Erros comuns

| Sintoma | Causa | Correção |
|---|---|---|
| `HTTP 401` | chave inválida/ausente | configurar a chave de novo |
| `HTTP 403` | chave sem permissão, região bloqueada | conferir painel do provedor |
| `HTTP 404` | base URL ou modelo errado | conferir `base_url` e `model` |
| `HTTP 429` | limite de uso | esperar ou trocar de modelo |
| resposta sem `choices`/`content` | formato diferente do esperado | usar endpoint compatível com OpenAI/Anthropic |
| timeout | prompt/arquivo grande | dividir a tarefa; reduzir contexto |
| motor "configurar" | falta chave ou base/modelo | preencher e salvar |

## Testar sem gastar chave

O repositório tem um provedor OpenAI simulado:

```sh
node scripts/mock-provider.mjs 4331
```

Aponte DeepSeek para `http://127.0.0.1:4331`, modelo `mock-model`, chave `sk-mock`, e peça uma mudança.
O mock escreve teste + implementação + spec, roda o gate e devolve o resumo.

## Modo manual

Sem chave, a interface gera um prompt completo com contexto do projeto. A pessoa cola no agente dela,
deixa o agente editar a pasta e clica **Rodar gate**. O método continua o mesmo.
