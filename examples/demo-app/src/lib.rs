//! Demo App — criado com webuild.
//!
//! Regra do projeto: comportamento novo = teste novo que cita um ID de spec
//! (veja `spec/` e `tests/`). Rode `webuild gate` antes de propor mudanças.

/// Retorna uma saudação curta para o nome informado.
///
/// @spec: FC-001
pub fn saudar(nome: &str) -> String {
    let nome = nome.trim();
    if nome.is_empty() {
        "Olá!".to_string()
    } else {
        format!("Olá, {nome}!")
    }
}
