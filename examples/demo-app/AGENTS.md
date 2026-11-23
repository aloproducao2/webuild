# Instruções para agentes de IA

Este projeto segue o método **webuild**: spec → teste → implementação → gate.

## Antes de mexer
1. Leia `COMO-FUNCIONA.md`, `INVARIANTES.md` e a spec da área.
2. Identifique o ID de spec (`FC-00X`) do comportamento que vai mudar.

## Regras
- Toda mudança de comportamento exige teste novo citando `@spec: FC-00X`.
- Escreva o teste primeiro; rode e veja falhar; depois implemente.
- Não edite a spec sem aprovação do dono do projeto.
- Rode `cargo test` e `webuild gate` antes de propor.
- Diff pequeno: até 400 linhas.

## Comandos
```sh
cargo test
webuild gate
```
