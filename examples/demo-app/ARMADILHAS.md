# Armadilhas — Demo App

Formato: sintoma → causa → correção.

## Exemplo
- **Sintoma:** `cargo test` não encontra a crate.
- **Causa:** testes em `tests/` importam o nome do pacote (`[package] name`), não o nome da pasta.
- **Correção:** confira o `Cargo.toml`.

## Conhecidas
- (adicione aqui quando descobrir uma)
