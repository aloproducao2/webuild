---
name: webuild-github
description: Use para colaborar em um projeto webuild via GitHub: publicar o projeto, abrir propostas como Pull Requests, rodar o gate obrigatório no GitHub Actions, configurar auto-merge e revisar contribuições. Use quando o usuário falar em GitHub, PR, proposta, publicar repositório ou "colaborar com outra pessoa".
license: AGPL-3.0-only
version: 0.6.1
---

# webuild github — colaboração durável com PR + gate

O projeto continua local-first. O GitHub é o **forge opcional** quando você quer que outras pessoas
(ou IAs) contribuam de verdade, com histórico, revisão e testes obrigatórios.

## O modelo

```
projeto local ──publish──► repositório no GitHub
                              │
mudança + gate local ─propose─► Pull Request (proposta)
                              │
                    GitHub Actions roda `webuild gate --ci`
                              │
                    check `gate` verde ─auto-merge─► main
```

- **PR = proposta.** O diff, a spec citada e o relatório do gate vão no PR.
- **Gate remoto:** o workflow baixa o binário do webuild e roda `webuild gate --ci`; o check se chama
  `gate` e é obrigatório (branch protection).
- **Auto-merge:** habilitado no repositório; entra sozinho quando o check passa.
- **Prova do vermelho no CI:** o gate em modo CI compara com o merge-base do PR (`GITHUB_BASE_REF`) e
  roda os testes novos contra a versão anterior — não dá para burlar com teste vazio.
- **Mudanças de spec/áreas sensíveis:** continuam exigindo aprovação humana (futuro: label de aprovação).

## Comandos

```sh
webuild github                 # status: login, repo, branch, sujeira, PRs
webuild publish [--name repo] [--private]
webuild propose [--title "Título"] [--message "Resumo"]
webuild prs                    # propostas abertas
webuild gate --ci              # o mesmo que o CI roda
```

Na interface, o botão 🐙 abre o painel GitHub: publicar, propor (roda o gate antes) e ver propostas.

## O que o `publish` faz

1. Verifica `gh` instalado e logado (`gh auth login`).
2. Gera e commita `.github/workflows/webuild.yml`.
3. Cria o repositório (`gh repo create --source . --push`) se ainda não houver remote; ou faz push.
4. Habilita auto-merge/squash e configura a branch protection exigindo o check `gate`.
5. Imprime URL e avisos (ex.: proteção não aplicada em plano/repo incompatível).

## O workflow gerado

- roda em `windows-latest` (o gate precisa de Windows por enquanto);
- baixa `webuild.exe` do release mais recente do webuild (ou da variável `WEBUILD_CLI_URL` do repo);
- instala Rust e roda `webuild gate --ci`;
- `fetch-depth: 0` para o gate enxergar a base do PR.

## Segurança

- O workflow usa **somente leitura** do repositório e não recebe segredos de IA.
- Nunca use `pull_request_target` para rodar código de PR.
- O gate executa o código do PR no runner efêmero — sem suas chaves.
- Chaves de IA ficam na sua máquina (`~/.webuild/settings.json`), não no GitHub.

## Problemas comuns

| Sintoma | Causa | Correção |
|---|---|---|
| `gh` não encontrado | GitHub CLI ausente | instale em cli.github.com |
| sem login | `gh auth login` pendente | rode no terminal |
| proteção não aplicada | repo privado/plano | deixe público ou habilite manualmente o check `gate` |
| check nunca aparece | workflow ausente | rode `webuild publish` de novo |
| PR aberto mas não mergeia | auto-merge desligado | `gh pr merge <n> --auto --squash` |
| auto-merge não espera | sem check obrigatório | configure branch protection com `gate` |
| CI falha no download | release/binário ausente | publique um release do webuild ou defina `WEBUILD_CLI_URL` |
| CI falha no gate | teste/spec de verdade falhou | corrija e rode `webuild gate` local |

## Limitações atuais

- Workflow roda em Windows (Linux/macOS ainda não).
- Sem revisão automática por IA no PR (próximo passo: `webuild review` no Actions).
- Teste manual de áreas sensíveis ainda não vira check.
- Conta GitHub é necessária; as salas + túnel continuam para colaboração ao vivo sem conta.
