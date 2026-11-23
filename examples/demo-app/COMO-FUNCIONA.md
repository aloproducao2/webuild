# Como funciona — Demo App

## Em uma frase
Um app de demonstração do fluxo TDD do webuild.

## Mapa rápido

| Área | Onde | Papel |
|---|---|---|
| Lógica do app | `src/lib.rs` | funções que fazem o trabalho |
| Comportamento esperado | `spec/comportamento/` | requisitos com IDs (`FC-00X`) |
| Prova | `tests/` | testes que citam `@spec: FC-00X` |
| Regras inquebráveis | `INVARIANTES.md` | o que nunca pode quebrar |
| Armadilhas | `ARMADILHAS.md` | sintoma → causa → correção |

## Fluxo
spec (FC-00X) → teste (`@spec: FC-00X`) → implementação → gate → pronto.

## Onde mexer para...
- **adicionar comportamento:** crie uma spec com ID novo, um teste que cita o ID e implemente.
- **corrigir bug:** escreva o teste que reproduz o bug (citando o ID da spec), veja falhar, corrija.
- **mudar o jeito de rodar:** edite `[gate.test]` no `webuild.toml`.
