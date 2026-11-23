//! Scaffold de um projeto webuild: arquivos iniciais de spec, teste e documentação.

use std::path::Path;

use crate::error::Result;

const WEBUILD_TOML: &str = r##"# webuild — configuração do projeto
# O padrão funciona. Edite só se souber o que está fazendo.

[project]
name = "{name}"
summary = "{summary}"
license = "{license}"
visibility = "public"
languages = ["rust"]

[gate]
profile = "strict"
matrix = ["{matrix}"]
spec = "spec"
manual = []

[gate.test]
default = "cargo test --quiet"

[gate.tdd]
red_proof = true
mutation = "changed-files"
require_spec_ids = true

[gate.review]
reviewers = 2
model_class = "cheap"
human_owner = true

[skills]
lock = "skills.lock"

[launcher]
kind = "tauri"
targets = ["desktop", "web"]
"##;

const CARGO_TOML: &str = r##"[package]
name = "{crate_name}"
version = "0.1.0"
edition = "2021"
license = "{license}"
description = "{summary}"

# Projeto independente: não herda o workspace de quem o contém.
[workspace]

[dependencies]
"##;

const SRC_LIB: &str = r##"//! {name} — criado com webuild.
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
"##;

const TESTS_FC_001: &str = r##"// @spec: FC-001
use {crate_name}::saudar;

#[test]
fn saudacao_com_nome() {
    assert_eq!(saudar("Maria"), "Olá, Maria!");
}

#[test]
fn saudacao_vazia() {
    assert_eq!(saudar("   "), "Olá!");
}
"##;

const SPEC_VISAO: &str = r##"# Visão — {name}

## Problema
{summary}

## Público
Quem sofre com o problema e vai usar o app no dia a dia.

## O que é
- Uma descrição curta do que o app faz.
- Os comportamentos principais (cada um vira uma spec com ID).

## O que não é (ainda)
- Lista do que fica de fora para manter o escopo pequeno.

## Critérios de sucesso
- A pessoa consegue resolver o problema sem pedir ajuda.
- Todos os comportamentos têm teste e passam no gate.
"##;

const SPEC_FC_001: &str = r##"# FC-001 — Saudação

**ID:** FC-001
**Status:** ativo

## Comportamento
- `saudar(nome)` devolve `Olá, {nome}!` com o nome sem espaços nas pontas.
- Nome vazio ou só com espaços devolve `Olá!`.

## Critérios de aceite
- [ ] `tests/fc_001.rs` passa.
- [ ] O texto não fica vazio nem quebra com espaços.
"##;

const COMO_FUNCIONA: &str = r##"# Como funciona — {name}

## Em uma frase
{summary}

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
"##;

const INVARIANTES: &str = r##"# Invariantes — {name}

Regras que nunca podem quebrar. Cada uma deve ter pelo menos um teste.

1. `saudar` nunca entra em pânico e nunca devolve string vazia.
   - Teste: `tests/fc_001.rs`.
2. Toda mudança de comportamento tem um teste novo citando `@spec: FC-00X`.
3. O projeto compila e roda os testes em todas as plataformas da matriz.
"##;

const ARMADILHAS: &str = r##"# Armadilhas — {name}

Formato: sintoma → causa → correção.

## Exemplo
- **Sintoma:** `cargo test` não encontra a crate.
- **Causa:** testes em `tests/` importam o nome do pacote (`[package] name`), não o nome da pasta.
- **Correção:** confira o `Cargo.toml`.

## Conhecidas
- (adicione aqui quando descobrir uma)
"##;

const AGENTS_MD: &str = r##"# Instruções para agentes de IA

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
"##;

const README: &str = r##"# {name}

{summary}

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
"##;

const GITIGNORE: &str = r##"/target
/Cargo.lock
.webuild/
*.log
"##;

pub fn crate_name(display_name: &str) -> String {
    let mut out = String::new();
    for c in display_name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    let out = out.trim_matches('_').to_string();
    if out.is_empty() {
        "app".to_string()
    } else if out.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
        format!("app_{}", out)
    } else {
        out
    }
}

fn clean(text: &str) -> String {
    text.replace('"', "'")
        .replace('\\', "/")
        .replace(['\r', '\n'], " ")
        .trim()
        .to_string()
}

/// Cria os arquivos iniciais do projeto. Retorna os caminhos relativos criados.
pub fn scaffold(root: &Path, name: &str, summary: &str, license: &str) -> Result<Vec<String>> {
    let display_name = clean(name);
    let summary = clean(summary);
    let license = clean(license);
    let crate_name = crate_name(&display_name);
    let matrix = crate::manifest::current_matrix();

    let files: Vec<(&str, String)> = vec![
        (
            "webuild.toml",
            render(
                WEBUILD_TOML,
                &display_name,
                &summary,
                &license,
                &crate_name,
                &matrix,
            ),
        ),
        (
            "Cargo.toml",
            render(CARGO_TOML, &display_name, &summary, &license, &crate_name, &matrix),
        ),
        (
            "src/lib.rs",
            render(SRC_LIB, &display_name, &summary, &license, &crate_name, &matrix),
        ),
        (
            "tests/fc_001.rs",
            render(TESTS_FC_001, &display_name, &summary, &license, &crate_name, &matrix),
        ),
        (
            "spec/VISAO.md",
            render(SPEC_VISAO, &display_name, &summary, &license, &crate_name, &matrix),
        ),
        (
            "spec/comportamento/FC-001-saudacao.md",
            render(SPEC_FC_001, &display_name, &summary, &license, &crate_name, &matrix),
        ),
        (
            "COMO-FUNCIONA.md",
            render(COMO_FUNCIONA, &display_name, &summary, &license, &crate_name, &matrix),
        ),
        (
            "INVARIANTES.md",
            render(INVARIANTES, &display_name, &summary, &license, &crate_name, &matrix),
        ),
        (
            "ARMADILHAS.md",
            render(ARMADILHAS, &display_name, &summary, &license, &crate_name, &matrix),
        ),
        (
            "AGENTS.md",
            render(AGENTS_MD, &display_name, &summary, &license, &crate_name, &matrix),
        ),
        (
            "README.md",
            render(README, &display_name, &summary, &license, &crate_name, &matrix),
        ),
        (
            ".gitignore",
            render(GITIGNORE, &display_name, &summary, &license, &crate_name, &matrix),
        ),
    ];

    let mut created = Vec::new();
    for (rel, content) in files {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, content)?;
        created.push(rel.to_string());
    }
    Ok(created)
}

fn render(
    template: &str,
    name: &str,
    summary: &str,
    license: &str,
    crate_name: &str,
    matrix: &str,
) -> String {
    // `summary` por último para não reintroduzir placeholders.
    template
        .replace("{crate_name}", crate_name)
        .replace("{matrix}", matrix)
        .replace("{license}", license)
        .replace("{name}", name)
        .replace("{summary}", summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normaliza_nome_de_crate() {
        assert_eq!(crate_name("Meu App Legal"), "meu_app_legal");
        assert_eq!(crate_name("  --  "), "app");
        assert_eq!(crate_name("1app"), "app_1app");
    }

    #[test]
    fn clean_remove_aspas_do_resumo() {
        assert_eq!(clean("diz \"oi\""), "diz 'oi'");
        let out = render(
            CARGO_TOML,
            "x",
            &clean("diz \"oi\""),
            "MIT",
            "x",
            "windows-x64",
        );
        assert!(out.contains("description = \"diz 'oi'\""));
    }
}
