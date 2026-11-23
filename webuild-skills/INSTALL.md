# Como instalar as skills webuild

Escolha o caminho do seu agente. As skills são arquivos `SKILL.md` autocontidos: frontmatter
(`name`, `description`) + instruções. O webuild usa o formato aberto de Agent Skills, com extensões
opcionais (`capabilities`, `tests`).

## 1. DeepSeek Harness (DSH)

```powershell
# skills globais (valem para todos os projetos)
Copy-Item -Recurse .\skills\* "$HOME\.agents\skills\"

# ou por projeto
New-Item -ItemType Directory -Force .\.agents\skills | Out-Null
Copy-Item -Recurse .\skills\* .\.agents\skills\
```

Recarregue a sessão. O DSH lê os `SKILL.md` da pasta e mostra o catálogo ao agente.

## 2. Claude Code

O Claude Code entende skills em `.claude/skills/` (por projeto) ou no diretório de skills do usuário:

```powershell
New-Item -ItemType Directory -Force .\.claude\skills | Out-Null
Copy-Item -Recurse .\skills\* .\.claude\skills\
```

Se sua versão usa outro diretório, consulte a documentação do agente — o formato do arquivo é o mesmo.

## 3. Codex, Gemini CLI, opencode, agentes locais

- Se aceitam **AGENTS.md/instruções de projeto**: cole o conteúdo de `prompts/webuild-prompt-unico.md`
  em `AGENTS.md` (ou equivalente).
- Se aceitam **MCP**: o webuild pode expor ferramentas via MCP em versões futuras; por enquanto use a CLI
  (`webuild gate`, `webuild explain`) como ferramenta de terminal.
- Se aceitam **plugins/skills** com formato próprio: converta o frontmatter; o corpo continua válido.

## 4. Sem suporte a nada disso

Cole `prompts/webuild-prompt-unico.md` no chat, antes do pedido. A IA passa a seguir o método webuild.

## Verificação

Peça ao agente:

> "Quais skills de webuild você tem? Resuma o que a skill webuild-gate manda fazer quando a prova do
> vermelho falha."

Se ele citar a prova do vermelho e a regra de "teste que passa sem o código", a instalação funcionou.

## Requisitos

- CLI `webuild` (ou repositório do webuild) para rodar o gate.
- Git no projeto: a prova do vermelho usa `git worktree`.
- Nenhum segredo, chave ou dado pessoal é necessário.
