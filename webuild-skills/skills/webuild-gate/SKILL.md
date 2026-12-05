---
name: webuild-gate
description: Use para rodar, entender ou depurar o gate TDD do webuild (webuild gate): portas G1–G7, prova do vermelho, cobertura de spec por IDs e mensagens de erro. Use quando um teste falhar, quando a prova do vermelho reprovar, ou antes de propor uma mudança.
license: AGPL-3.0-only
version: 0.1.0
---

# webuild gate — como decidir o que está pronto

O gate é a autoridade do projeto. Nem humano nem IA decidem "está pronto": o gate decide.

## Rodar

```sh
webuild gate            # completo (testes + spec + prova do vermelho)
webuild gate --fast     # sem prova do vermelho (iteração rápida)
webuild gate --json     # relatório para máquina
webuild test            # só o comando de teste
```

Código de saída: `0` = passou; `1` = não passou.

## As portas

| Porta | Verifica | Como falhar |
|---|---|---|
| G1 | Testes do projeto | comando de teste com saída ≠ 0 |
| G2 | Comportamento × spec | ID sem teste, `@spec:` desconhecido ou arquivo de teste sem `@spec:` |
| G3 | Prova do vermelho | teste novo passa sem a implementação |
| G4 | Deriva spec × código | executado no hub (IA revisora) |
| G5 | Revisão independente | executado no hub (2 agentes de contexto virgem) |
| G6 | Segurança e licença | executado no hub |
| G7 | Aprovação humana | dono aprova spec e áreas sensíveis |

## A prova do vermelho (G3) — o coração do método

1. O gate lê os testes novos/alterados na árvore de trabalho (`git status`).
2. Cria uma worktree temporária no **commit anterior** (HEAD).
3. Copia para ela apenas os testes novos.
4. Roda o comando de teste na base.
5. Se os testes **falham** → prova ok (eles provam a mudança).
6. Se os testes **passam** → reprovado: o teste é placebo (passaria sem o código).

Consequências:

- O projeto precisa estar em git com pelo menos um commit.
- Teste que só repete comportamento existente é reprovado — de propósito.
- Teste que depende de função nova falha na base (erro de compilação/import) → prova ok.

## Interpretando as falhas

### G1 — testes
Leia a saída. Corrija o teste ou a implementação. Não desabilite teste.

### G2 — cobertura de spec
Mensagens comuns:

- `IDs da spec sem teste` → escreva um teste com `// @spec: FC-00X` e faça-o falhar antes.
- `testes citam IDs que não existem na spec` → crie a spec com esse ID ou corrija a anotação.
- `arquivos de teste sem @spec:` → adicione a anotação no arquivo (ex.: no topo).
- `nenhum ID de spec encontrado` → crie `spec/comportamento/FC-001-....md` com `**ID:** FC-001`.

### G3 — prova do vermelho
`os testes passam mesmo sem a implementação`:
- O teste precisa afirmar algo que **ainda não existe** ou mudou. Se o comportamento já existia, o ID
  provavelmente já existia — então não há mudança de comportamento para provar.
- Escreva um teste que reproduza o problema/requisito e rode na base: ele deve falhar.

### Fora do gate local
G4–G7 rodam no hub. Não invente que passaram: relate "pendente de hub".

## Antes de dizer "pronto"

- [ ] `webuild gate` = PRONTO (ou pelo menos G1–G3 ok e o resto explicitamente pendente).
- [ ] Todo comportamento citado tem ID de spec e teste.
- [ ] Diff pequeno e focado.
- [ ] Resumo em português com IDs e resultado do gate.
