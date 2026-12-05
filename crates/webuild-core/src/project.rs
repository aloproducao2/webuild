//! Operações de projeto: descoberta, caminhos seguros, leitura e git.

use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::manifest::Manifest;
use crate::util::{run_command, CmdResult};
use crate::json::Json;

/// Sobe a partir de `start` até encontrar um `webuild.toml`.
pub fn find_root(start: &Path) -> Result<PathBuf> {
    let mut dir = start
        .canonicalize()
        .map_err(|e| Error::new(format!("caminho inválido {}: {}", start.display(), e)))?;
    if dir.is_file() {
        if let Some(parent) = dir.parent() {
            dir = parent.to_path_buf();
        }
    }
    loop {
        if dir.join("webuild.toml").is_file() {
            return Ok(dir);
        }
        match dir.parent() {
            Some(parent) => dir = parent.to_path_buf(),
            None => {
                return Err(Error::new(format!(
                    "nenhum webuild.toml encontrado a partir de {}",
                    start.display()
                )))
            }
        }
    }
}

pub fn is_project(dir: &Path) -> bool {
    dir.join("webuild.toml").is_file()
}

/// Junta um caminho relativo ao projeto, rejeitando `..` e caminhos absolutos.
pub fn safe_join(root: &Path, rel: &str) -> Result<PathBuf> {
    let candidate = Path::new(rel);
    if candidate.is_absolute() {
        return Err(Error::new("caminho absoluto não é permitido"));
    }
    let mut out = PathBuf::new();
    for component in candidate.components() {
        match component {
            std::path::Component::Normal(part) => out.push(part),
            std::path::Component::CurDir => {}
            _ => return Err(Error::new(format!("caminho inválido: {}", rel))),
        }
    }
    if out.as_os_str().is_empty() {
        return Err(Error::new("caminho vazio"));
    }
    Ok(root.join(out))
}

/// Lê um arquivo de texto com limite de tamanho.
pub fn read_text(path: &Path, max_bytes: u64) -> Result<String> {
    let meta = std::fs::metadata(path)
        .map_err(|e| Error::new(format!("não consegui ler {}: {}", path.display(), e)))?;
    if meta.is_dir() {
        return Err(Error::new("o caminho é uma pasta, não um arquivo"));
    }
    if meta.len() > max_bytes {
        return Err(Error::new(format!(
            "arquivo grande demais ({} bytes) para exibir",
            meta.len()
        )));
    }
    std::fs::read_to_string(path)
        .map_err(|e| Error::new(format!("não consegui ler {}: {}", path.display(), e)))
}

/// Inicializa git e cria o commit inicial (necessário para a prova do vermelho).
pub fn init_git(root: &Path) -> Result<String> {
    let steps = [
        "git init -q",
        "git add -A",
        "git commit -q -m \"chore: projeto criado pelo webuild\"",
    ];
    for step in steps {
        let result: CmdResult = run_command(step, root, std::time::Duration::from_secs(60))?;
        if !result.success {
            let detail = if result.stderr.trim().is_empty() {
                result.stdout.clone()
            } else {
                result.stderr.clone()
            };
            return Err(Error::new(format!(
                "`{}` falhou: {}",
                step,
                detail.trim()
            )));
        }
    }
    Ok("git inicializado com o commit inicial".to_string())
}

/// Lista projetos webuild sob uma raiz (até `max`).
pub fn find_projects(root: &Path, max: usize) -> Vec<ProjectEntry> {
    let mut out = Vec::new();
    find_projects_inner(root, 0, &mut out, max);
    out.sort_by(|a, b| a.path.to_lowercase().cmp(&b.path.to_lowercase()));
    out.truncate(max);
    out
}

fn find_projects_inner(dir: &Path, depth: usize, out: &mut Vec<ProjectEntry>, max: usize) {
    if depth > 3 || out.len() >= max {
        return;
    }
    if dir.join("webuild.toml").is_file() {
        if let Ok(manifest) = Manifest::load(dir) {
            out.push(ProjectEntry {
                name: manifest.project.name,
                path: crate::util::display_path(dir),
                summary: manifest.project.summary,
                kit: manifest.kit.as_ref().map(|k| k.name.clone()),
                license: manifest.project.license,
            });
        }
        // Não desce para dentro de um projeto já encontrado.
        return;
    }
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if !is_dir {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || crate::scan::SKIP_DIRS.contains(&name.as_str()) {
            continue;
        }
        find_projects_inner(&path, depth + 1, out, max);
    }
}

#[derive(Debug, Clone)]
pub struct ProjectEntry {
    pub name: String,
    pub path: String,
    pub summary: String,
    pub kit: Option<String>,
    pub license: String,
}

impl ProjectEntry {
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("name", Json::str(self.name.clone())),
            ("path", Json::str(self.path.clone())),
            ("summary", Json::str(self.summary.clone())),
            (
                "kit",
                match &self.kit {
                    Some(k) => Json::str(k.clone()),
                    None => Json::Null,
                },
            ),
            ("license", Json::str(self.license.clone())),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejeita_travessia_de_caminho() {
        let root = Path::new("C:/proj");
        assert!(safe_join(root, "../fora").is_err());
        let absolute = if cfg!(windows) { "C:/Windows" } else { "/etc/passwd" };
        assert!(safe_join(root, absolute).is_err());
        assert!(safe_join(root, "a/b.txt").is_ok());
    }

    #[test]
    fn acha_raiz_do_projeto() {
        let dir = std::env::temp_dir().join(format!("webuild-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(dir.join("sub"));
        std::fs::write(dir.join("webuild.toml"), "[project]\nname = \"x\"\n").unwrap();
        let found = find_root(&dir.join("sub")).expect("raiz");
        assert_eq!(found, dir.canonicalize().unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
