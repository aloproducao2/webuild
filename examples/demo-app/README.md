# Demo App

Um app de demonstração do fluxo TDD do webuild.

Criado com **webuild**: TDD com IDs de spec, gate automático e documentação viva.

## Começar
```sh
cargo test
webuild gate
```

## Estrutura
- `spec/` — o que o app deve fazer (com IDs)
- `tests/` — a prova (cada teste cita `@spec: FC-00X`)
- `src/` — a implementação
- `COMO-FUNCIONA.md`, `INVARIANTES.md`, `ARMADILHAS.md` — o mapa do projeto
