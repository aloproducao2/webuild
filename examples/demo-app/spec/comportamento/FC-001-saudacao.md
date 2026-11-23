# FC-001 — Saudação

**ID:** FC-001
**Status:** ativo

## Comportamento
- `saudar(nome)` devolve `Olá, {nome}!` com o nome sem espaços nas pontas.
- Nome vazio ou só com espaços devolve `Olá!`.

## Critérios de aceite
- [ ] `tests/fc_001.rs` passa.
- [ ] O texto não fica vazio nem quebra com espaços.
