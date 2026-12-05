//! Manifesto `webuild.toml` — parser mínimo (sem dependências) e defaults.

use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

#[derive(Debug, Clone, Default)]
pub struct Project {
    pub name: String,
    pub summary: String,
    pub license: String,
    pub visibility: String,
    pub languages: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Gate {
    pub profile: String,
    pub matrix: Vec<String>,
    pub spec: String,
    pub manual: Vec<String>,
    pub test_default: String,
    pub test_web: Option<String>,
    pub test_e2e: Option<String>,
    pub red_proof: bool,
    pub mutation: String,
    pub require_spec_ids: bool,
    pub reviewers: u32,
    pub model_class: String,
    pub human_owner: bool,
}

impl Default for Gate {
    fn default() -> Self {
        Self {
            profile: "strict".to_string(),
            matrix: Vec::new(),
            spec: "spec".to_string(),
            manual: Vec::new(),
            test_default: "cargo test".to_string(),
            test_web: None,
            test_e2e: None,
            red_proof: true,
            mutation: "changed-files".to_string(),
            require_spec_ids: true,
            reviewers: 2,
            model_class: "cheap".to_string(),
            human_owner: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Kit {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone)]
pub struct Launcher {
    pub kind: String,
    pub targets: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Manifest {
    pub project: Project,
    pub gate: Gate,
    pub kit: Option<Kit>,
    pub launcher: Option<Launcher>,
}

impl Default for Manifest {
    fn default() -> Self {
        Self {
            project: Project {
                name: String::new(),
                summary: String::new(),
                license: "AGPL-3.0-only".to_string(),
                visibility: "public".to_string(),
                languages: Vec::new(),
            },
            gate: Gate::default(),
            kit: None,
            launcher: None,
        }
    }
}

impl Manifest {
    pub fn file(root: &Path) -> PathBuf {
        root.join("webuild.toml")
    }

    pub fn load(root: &Path) -> Result<Manifest> {
        let path = Self::file(root);
        let text = std::fs::read_to_string(&path)
            .map_err(|e| Error::new(format!("não consegui ler {}: {}", path.display(), e)))?;
        Self::parse(&text)
            .map_err(|e| Error::new(format!("{}: {}", path.display(), e.message)))
    }

    pub fn parse(text: &str) -> Result<Manifest> {
        let mut m = Manifest::default();
        let mut section: Vec<String> = Vec::new();

        for (lineno, raw) in text.lines().enumerate() {
            let line = strip_comment(raw).trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') {
                if let Some(end) = line.find(']') {
                    let inner = line[1..end].trim();
                    section = inner
                        .split('.')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    continue;
                }
                return Err(Error::new(format!("linha {}: seção inválida", lineno + 1)));
            }
            let (key, value_text) = match line.split_once('=') {
                Some(pair) => (pair.0.trim(), pair.1.trim()),
                None => {
                    return Err(Error::new(format!(
                        "linha {}: esperava `chave = valor`",
                        lineno + 1
                    )))
                }
            };
            let value = parse_value(value_text)
                .map_err(|e| Error::new(format!("linha {}: {}", lineno + 1, e.message)))?;
            let path = section.join(".");

            match (path.as_str(), key) {
                ("project", "name") => m.project.name = value.string()?,
                ("project", "summary") => m.project.summary = value.string()?,
                ("project", "license") => m.project.license = value.string()?,
                ("project", "visibility") => m.project.visibility = value.string()?,
                ("project", "languages") => m.project.languages = value.strings()?,

                ("gate", "profile") => m.gate.profile = value.string()?,
                ("gate", "matrix") => m.gate.matrix = value.strings()?,
                ("gate", "spec") => m.gate.spec = value.string()?,
                ("gate", "manual") => m.gate.manual = value.strings()?,
                ("gate.test", "default") => m.gate.test_default = value.string()?,
                ("gate.test", "web") => m.gate.test_web = Some(value.string()?),
                ("gate.test", "e2e") => m.gate.test_e2e = Some(value.string()?),
                ("gate.tdd", "red_proof") => m.gate.red_proof = value.boolean()?,
                ("gate.tdd", "mutation") => m.gate.mutation = value.string()?,
                ("gate.tdd", "require_spec_ids") => {
                    m.gate.require_spec_ids = value.boolean()?
                }
                ("gate.review", "reviewers") => m.gate.reviewers = value.uint()?,
                ("gate.review", "model_class") => m.gate.model_class = value.string()?,
                ("gate.review", "human_owner") => m.gate.human_owner = value.boolean()?,

                ("kit", "name") => m.kit_slot().name = value.string()?,
                ("kit", "version") => m.kit_slot().version = value.string()?,

                ("launcher", "kind") => m.launcher_slot().kind = value.string()?,
                ("launcher", "targets") => m.launcher_slot().targets = value.strings()?,

                // Chaves desconhecidas são ignoradas para permitir evolução do formato.
                _ => {}
            }
        }

        if m.project.name.trim().is_empty() {
            return Err(Error::new("campo obrigatório ausente: [project].name"));
        }
        if m.project.summary.is_empty() {
            m.project.summary = m.project.name.clone();
        }
        Ok(m)
    }

    fn kit_slot(&mut self) -> &mut Kit {
        if self.kit.is_none() {
            self.kit = Some(Kit {
                name: String::new(),
                version: "1".to_string(),
            });
        }
        self.kit.as_mut().expect("kit criado")
    }

    fn launcher_slot(&mut self) -> &mut Launcher {
        if self.launcher.is_none() {
            self.launcher = Some(Launcher {
                kind: "tauri".to_string(),
                targets: Vec::new(),
            });
        }
        self.launcher.as_mut().expect("launcher criado")
    }

    pub fn spec_dir(&self, root: &Path) -> PathBuf {
        root.join(&self.gate.spec)
    }

    pub fn is_public(&self) -> bool {
        self.project.visibility.eq_ignore_ascii_case("public")
    }
}

/// Nome de matriz da plataforma atual, ex.: `windows-x64`.
pub fn current_matrix() -> String {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    let arch = match arch {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        "x86" => "x86",
        other => other,
    };
    format!("{}-{}", os, arch)
}

fn strip_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_str = false;
    let mut escaped = false;
    for (i, b) in bytes.iter().enumerate() {
        if in_str {
            if escaped {
                escaped = false;
            } else if *b == b'\\' {
                escaped = true;
            } else if *b == b'"' {
                in_str = false;
            }
        } else if *b == b'"' {
            in_str = true;
        } else if *b == b'#' {
            return &line[..i];
        }
    }
    line
}

enum Val {
    Str(String),
    Bool(bool),
    Num(f64),
    Arr(Vec<Val>),
}

impl Val {
    fn string(&self) -> Result<String> {
        match self {
            Val::Str(s) => Ok(s.clone()),
            _ => Err(Error::new("esperava texto entre aspas")),
        }
    }

    fn boolean(&self) -> Result<bool> {
        match self {
            Val::Bool(b) => Ok(*b),
            _ => Err(Error::new("esperava true ou false")),
        }
    }

    fn uint(&self) -> Result<u32> {
        match self {
            Val::Num(n) if *n >= 0.0 => Ok(*n as u32),
            _ => Err(Error::new("esperava um número inteiro positivo")),
        }
    }

    fn strings(&self) -> Result<Vec<String>> {
        match self {
            Val::Arr(items) => items.iter().map(|item| item.string()).collect(),
            _ => Err(Error::new("esperava uma lista, ex.: [\"a\", \"b\"]")),
        }
    }
}

fn parse_value(text: &str) -> Result<Val> {
    let text = text.trim();
    if text.is_empty() {
        return Err(Error::new("valor vazio"));
    }
    if text.starts_with('"') {
        if !text.ends_with('"') || text.len() < 2 {
            return Err(Error::new("texto sem aspas de fechamento"));
        }
        return Ok(Val::Str(unescape(&text[1..text.len() - 1])));
    }
    if text.starts_with('[') {
        if !text.ends_with(']') {
            return Err(Error::new("lista sem ']'"));
        }
        let inner = &text[1..text.len() - 1];
        let mut items = Vec::new();
        for part in split_outside_quotes(inner) {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            items.push(parse_value(part)?);
        }
        return Ok(Val::Arr(items));
    }
    match text {
        "true" => Ok(Val::Bool(true)),
        "false" => Ok(Val::Bool(false)),
        _ => text
            .parse::<f64>()
            .map(Val::Num)
            .map_err(|_| Error::new(format!("valor inválido: {}", text))),
    }
}

fn split_outside_quotes(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut in_str = false;
    let mut escaped = false;
    let mut start = 0;
    for (i, b) in text.bytes().enumerate() {
        if in_str {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_str = false;
            }
        } else if b == b'"' {
            in_str = true;
        } else if b == b',' {
            parts.push(&text[start..i]);
            start = i + 1;
        }
    }
    parts.push(&text[start..]);
    parts
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_manifesto_completo() {
        let text = r#"
# comentário
[project]
name = "demo-app"
summary = "Um app de exemplo"
license = "MIT"
visibility = "public"
languages = ["rust"]

[gate]
profile = "strict"
matrix = ["windows-x64"]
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

[kit]
name = "broadcast"
version = "1"

[launcher]
kind = "tauri"
targets = ["desktop", "web"]
"#;
        let m = Manifest::parse(text).expect("manifesto");
        assert_eq!(m.project.name, "demo-app");
        assert_eq!(m.gate.test_default, "cargo test --quiet");
        assert!(m.gate.red_proof);
        assert!(m.gate.manual.is_empty());
        assert_eq!(m.kit.as_ref().map(|k| k.name.as_str()), Some("broadcast"));
        assert_eq!(
            m.launcher.as_ref().map(|l| l.kind.as_str()),
            Some("tauri")
        );
    }

    #[test]
    fn aplica_defaults() {
        let m = Manifest::parse("[project]\nname = \"x\"\n").expect("manifesto");
        assert_eq!(m.project.license, "AGPL-3.0-only");
        assert_eq!(m.gate.test_default, "cargo test");
        assert!(m.gate.require_spec_ids);
        assert!(m.gate.red_proof);
    }

    #[test]
    fn exige_nome() {
        assert!(Manifest::parse("[project]\nsummary = \"x\"\n").is_err());
    }

    #[test]
    fn respeita_cerquilha_em_string() {
        let m = Manifest::parse("[project]\nname = \"a # b\"\n").expect("manifesto");
        assert_eq!(m.project.name, "a # b");
    }
}
