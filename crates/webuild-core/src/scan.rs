//! Leitura de specs (IDs) e de testes (anotações `@spec:`), sem dependências.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::manifest::Manifest;

pub const SKIP_DIRS: &[&str] = &[
    "target",
    "node_modules",
    ".git",
    ".webuild",
    "dist",
    "backups",
    "backup",
    "tmp",
    "build",
];

const CODE_EXTS: &[&str] = &[
    "rs", "py", "js", "mjs", "cjs", "ts", "tsx", "jsx", "go", "java", "kt", "swift", "cs", "rb",
    "php", "c", "h", "cpp", "hpp", "ex", "exs", "sh", "lua", "dart",
];

#[derive(Debug, Clone, Default)]
pub struct TestFile {
    pub file: String,
    pub refs: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct SpecIndex {
    /// ID -> arquivos onde aparece.
    pub ids: BTreeMap<String, Vec<String>>,
    /// Arquivos de teste e suas referências.
    pub tests: Vec<TestFile>,
}

impl SpecIndex {
    pub fn id_count(&self) -> usize {
        self.ids.len()
    }

    pub fn referenced_ids(&self) -> Vec<String> {
        let mut refs: Vec<String> = self
            .tests
            .iter()
            .flat_map(|t| t.refs.iter().cloned())
            .collect();
        refs.sort();
        refs.dedup();
        refs
    }

    /// IDs da spec que nenhum teste cita.
    pub fn missing_in_tests(&self) -> Vec<String> {
        let referenced: std::collections::BTreeSet<String> =
            self.referenced_ids().into_iter().collect();
        self.ids
            .keys()
            .filter(|id| !referenced.contains(*id))
            .cloned()
            .collect()
    }

    /// Referências a IDs que não existem na spec.
    pub fn unknown_refs(&self) -> Vec<String> {
        let known: std::collections::BTreeSet<&String> = self.ids.keys().collect();
        let mut unknown: Vec<String> = self
            .referenced_ids()
            .into_iter()
            .filter(|id| !known.contains(id))
            .collect();
        unknown.sort();
        unknown.dedup();
        unknown
    }

    /// Arquivos de teste que não citam nenhum ID.
    pub fn untagged_tests(&self) -> Vec<String> {
        self.tests
            .iter()
            .filter(|t| t.refs.is_empty())
            .map(|t| t.file.clone())
            .collect()
    }
}

pub fn walk(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    walk_inner(root, root, &mut out, 0);
    out.sort();
    out
}

fn walk_inner(root: &Path, dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    if depth > 24 || out.len() > 5000 {
        return;
    }
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = entry.file_name().to_string_lossy().to_string();
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if is_dir {
            if SKIP_DIRS.contains(&file_name.as_str()) || file_name.starts_with('.') {
                continue;
            }
            walk_inner(root, &path, out, depth + 1);
        } else {
            out.push(path);
        }
        let _ = root;
    }
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn ext_of(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

fn is_code_file(path: &Path) -> bool {
    CODE_EXTS.contains(&ext_of(path).as_str())
}

/// Verifica se o texto contém marcadores de teste comuns.
pub fn has_test_marker(text: &str) -> bool {
    const MARKERS: &[&str] = &[
        "#[test]",
        "#[tokio::test]",
        "#[async_std::test]",
        "#[rstest]",
        "def test_",
        "func Test",
        "@Test",
        "describe(",
        "it(",
        "test(",
        "#[cfg(test)]",
    ];
    MARKERS.iter().any(|m| text.contains(m))
}

/// Extrai IDs de spec de um texto (ex.: `FC-001`), na ordem e sem duplicatas.
pub fn find_ids(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_uppercase() {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_uppercase() || bytes[i].is_ascii_digit()) {
                i += 1;
            }
            let head = &text[start..i];
            if i < bytes.len() && bytes[i] == b'-' && (2..=5).contains(&head.len()) {
                let mut j = i + 1;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
                let digits = j - (i + 1);
                let before_ok = start == 0 || !is_word_byte(bytes[start - 1]);
                let after_ok = j == bytes.len() || !is_word_byte(bytes[j]);
                // Evita confundir datas (ex.: DATA-2026-01-02) com IDs de spec.
                let looks_like_date =
                    j + 1 < bytes.len() && bytes[j] == b'-' && bytes[j + 1].is_ascii_digit();
                if digits >= 2 && before_ok && after_ok && !looks_like_date {
                    let id = text[start..j].to_string();
                    if !out.contains(&id) {
                        out.push(id);
                    }
                    i = j;
                    continue;
                }
            }
            i = i.max(start + 1);
        } else {
            i += 1;
        }
    }
    out
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Extrai referências `@spec: FC-001` (aceita `@spec FC-001` e `@spec:FC-001`).
pub fn find_spec_refs(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    let mut out = Vec::new();
    let mut search = 0;
    while let Some(pos) = lower[search..].find("@spec") {
        let mut i = search + pos + "@spec".len();
        while i < text.len() && (text.as_bytes()[i] == b':' || text.as_bytes()[i].is_ascii_whitespace())
        {
            i += 1;
        }
        let rest = &text[i..];
        if let Some(id) = find_ids(rest).into_iter().next() {
            // Só aceita se o ID começa exatamente na posição (evita pegar ID depois de texto).
            if rest.starts_with(&id) && !out.contains(&id) {
                out.push(id);
            }
        }
        search = i.min(text.len());
        if search <= pos + 1 {
            search = pos + 1;
        }
    }
    out
}

/// Indexa specs e testes do projeto.
pub fn index(root: &Path, manifest: &Manifest) -> Result<SpecIndex> {
    let spec_dir = manifest.spec_dir(root);
    if !spec_dir.exists() {
        return Err(Error::new(format!(
            "pasta de specs não encontrada: {}",
            spec_dir.display()
        )));
    }

    let mut index = SpecIndex::default();

    for path in walk(&spec_dir) {
        if path.extension().map(|e| e == "md").unwrap_or(false) {
            if let Ok(text) = std::fs::read_to_string(&path) {
                for id in find_ids(&text) {
                    index
                        .ids
                        .entry(id)
                        .or_default()
                        .push(relative(root, &path));
                }
            }
        }
    }

    let spec_dir_canon = spec_dir.canonicalize().ok();
    for path in walk(root) {
        let rel = relative(root, &path);
        if rel == "webuild.toml" {
            continue;
        }
        if let Some(canon) = spec_dir_canon.as_ref() {
            if path
                .canonicalize()
                .map(|p| p.starts_with(canon))
                .unwrap_or(false)
            {
                continue;
            }
        }
        if !is_code_file(&path) {
            continue;
        }
        let text = match std::fs::read_to_string(&path) {
            Ok(t) if t.len() <= 2_000_000 => t,
            _ => continue,
        };
        if !has_test_marker(&text) {
            continue;
        }
        index.tests.push(TestFile {
            file: rel,
            refs: find_spec_refs(&text),
        });
    }

    index.tests.sort_by(|a, b| a.file.cmp(&b.file));
    Ok(index)
}

/// Lista os arquivos do projeto (relativos, com `/`), para a interface e o `explain`.
pub fn list_project_files(root: &Path) -> Vec<String> {
    walk(root)
        .into_iter()
        .map(|p| relative(root, &p))
        .filter(|rel| !rel.starts_with(".webuild/"))
        .take(3000)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encontra_ids() {
        let text = "# FC-001 — saudação\n\n**ID:** FC-123\nsem id aqui, mas DATA-2026-01-02 não conta.";
        assert_eq!(find_ids(text), vec!["FC-001", "FC-123"]);
    }

    #[test]
    fn encontra_refs() {
        let text = "// @spec: FC-001\n// @spec FC-002\n// @spec:FC-003\n// @spec: NADA";
        assert_eq!(find_spec_refs(text), vec!["FC-001", "FC-002", "FC-003"]);
    }

    #[test]
    fn detecta_marcador() {
        assert!(has_test_marker("#[test]\nfn x() {}"));
        assert!(has_test_marker("def test_x():"));
        assert!(!has_test_marker("fn x() {}"));
    }
}
