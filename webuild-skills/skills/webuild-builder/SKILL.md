---
name: webuild-builder
description: Use quando o usuário pedir para criar um app, adicionar uma funcionalidade ou corrigir um bug usando o método webuild (spec + teste antes do código + gate TDD). Também use ao abrir um projeto que tenha webuild.toml.
license: AGPL-3.0-only
version: 0.1.0
---

# webuild — construir e evoluir apps

## Quando usar

Quando o pedido for "criar um app", "adicionar X", "corrigir Y", "melhorar o projeto" ou quando a pasta
tiver `webuild.toml`. Este método vale tanto para leigos quanto para devs.

## Passo 0 — onde estou

```sh
# procura webuild.toml na pasta atual e nas acima
webuild explain
```

- Se **não existir projeto**: crie um.

```sh
webuild new nome-do-app --name "Nome do App" --summary "Problema que ele resolve em uma frase"
cd nome-do-app
webuild gate
```

- Se **existir**: leia, nesta ordem:
  1. `AGENTS.md` — regras do projeto e comandos;
  2. `COMO-FUNCIONA.md` — mapa: onde fica cada coisa;
  3. `INVARIANTES.md` — o que nunca pode quebrar;
  4. `spec/` — o comportamento esperado (arquivos com IDs `FC-00X`);
  5. `ARMADILHAS.md` — se algo parecer já resolvido antes.

## O ciclo obrigatório

1. **Spec antes de teste.** Crie ou atualize `spec/comportamento/FC-00X-nome.md` com `**ID:** FC-00X`,
   o comportamento e critérios de aceite. Comportamento novo = ID novo. Bug = reutilize o ID existente.
2. **Teste antes do código.** Escreva o teste citando o ID:

   ```rust
   // @spec: FC-002
   #[test]
   fn soma_simples() {
       assert_eq!(somar(2, 3), 5);
   }
   ```

3. **Veja falhar.** Rode o comando de teste (`webuild test` ou o do projeto) e confirme que o teste novo
   falha. Se ele passar sem o código, ele não prova nada.
4. **Implemente o mínimo** para o teste passar, sem quebrar os existentes.
5. **Rode o gate.** `webuild gate` — só prossiga quando aparecer `PRONTO`.
6. **Resuma** em português: o que mudou, IDs citados, resultado do gate e o que ficou pendente.

## Regras que não se quebram

- **Nunca** desabilite, apague ou "conserte" um teste para passar. Se o teste está errado, explique e
  peça decisão.
- **Nunca** faça teste que passa sem a implementação: a prova do vermelho reprova.
- **Diff pequeno**: até ~400 linhas. Divida em propostas menores.
- **Não edite a spec sem explicar**; mudança de spec precisa de aprovação do dono.
- **Respeite os invariantes** — cada um deve continuar com teste passando.
- **Não invente caminhos**: use o mapa do `COMO-FUNCIONA.md`.

## Comandos úteis

| Comando | O que faz |
|---|---|
| `webuild new <pasta> --name "..." --summary "..."` | cria projeto com spec, teste e docs |
| `webuild test` | roda o comando de teste do manifesto |
| `webuild gate` | testes + cobertura de spec + prova do vermelho |
| `webuild gate --fast` | só testes + spec (mais rápido) |
| `webuild gate --json` | relatório estruturado |
| `webuild explain` | mapa do projeto, specs, testes e docs |
| `webuild ui` | abre a interface local |

## Se der errado

- `G1 falhou` → conserte os testes; leia a saída.
- `G2 falhou` → faltou `@spec:` em arquivo de teste, ID inexistente ou ID sem teste.
- `G3 falhou` → seu teste passa sem a mudança: reescreva-o para falhar de verdade.
- `não é um projeto webuild` → rode `webuild new`.
