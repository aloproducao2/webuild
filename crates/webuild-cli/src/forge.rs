//! Integração com GitHub via `gh` CLI: publicar, propor (PR), listar e configurar o repo.
//!
//! O projeto continua local-first; o GitHub é o forge opcional para colaboração durável.

use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use webuild_core::json::{self, Json};
use webuild_core::util::run_args;
use webuild_core::{Error, Result};

pub const WORKFLOW_PATH: &str = ".github/workflows/webuild.yml";

const WORKFLOW: &str = r#"name: webuild gate

on:
  pull_request:
  push:
    branches: [main]

permissions:
  contents: read

jobs:
  gate:
    name: gate
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0

      - name: Instalar Rust
        uses: dtolnay/rust-toolchain@stable

      - name: Instalar webuild
        shell: pwsh
        run: |
          $url = "${{ vars.WEBUILD_CLI_URL }}"
          if ([string]::IsNullOrWhiteSpace($url)) {
            $url = "https://github.com/aloproducao2/webuild-bin/releases/latest/download/webuild.exe"
          }
          Invoke-WebRequest -Uri $url -OutFile "$env:RUNNER_TEMP\webuild.exe"
          Add-Content -Path $env:GITHUB_PATH -Value $env:RUNNER_TEMP

      - name: Rodar gate TDD (G1–G3)
        run: webuild gate --ci
"#;

#[derive(Debug, Clone)]
pub struct PublishResult {
    pub url: String,
    pub repo: String,
    pub created: bool,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ProposalResult {
    pub url: String,
    pub number: Option<u64>,
    pub auto_merge: bool,
    pub warnings: Vec<String>,
}

fn run(root: &Path, args: &[&str], timeout_secs: u64) -> Result<webuild_core::util::CmdResult> {
    let owned: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
    run_args(&owned, root, Duration::from_secs(timeout_secs))
}

fn run_ok(root: &Path, args: &[&str], timeout_secs: u64) -> Result<String> {
    let result = run(root, args, timeout_secs)?;
    if result.success {
        Ok(result.stdout.trim().to_string())
    } else {
        Err(Error::new(format!(
            "`{}` falhou: {}",
            args.join(" "),
            result.stderr.trim()
        )))
    }
}

pub fn gh_available() -> bool {
    std::process::Command::new("gh")
        .arg("--version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

pub fn gh_login() -> Option<String> {
    let result = run(Path::new("."), &["gh", "api", "user", "--jq", ".login"], 30).ok()?;
    if result.success {
        let login = result.stdout.trim().to_string();
        if login.is_empty() {
            None
        } else {
            Some(login)
        }
    } else {
        None
    }
}

fn git_remote(root: &Path) -> Option<String> {
    let result = run(root, &["git", "remote", "get-url", "origin"], 20).ok()?;
    if result.success {
        let url = result.stdout.trim().to_string();
        if url.is_empty() {
            None
        } else {
            Some(url)
        }
    } else {
        None
    }
}

fn current_branch(root: &Path) -> Result<String> {
    run_ok(root, &["git", "rev-parse", "--abbrev-ref", "HEAD"], 20)
}

fn dirty_count(root: &Path) -> usize {
    run(root, &["git", "status", "--porcelain"], 20)
        .map(|result| {
            if result.success {
                result.stdout.lines().filter(|line| !line.trim().is_empty()).count()
            } else {
                0
            }
        })
        .unwrap_or(0)
}

fn repo_info(root: &Path) -> Option<(String, String, String)> {
    // (nameWithOwner, url, default_branch)
    let result = run(
        root,
        &[
            "gh",
            "repo",
            "view",
            "--json",
            "nameWithOwner,url,defaultBranchRef,visibility",
        ],
        40,
    )
    .ok()?;
    if !result.success {
        return None;
    }
    let value = json::parse(&result.stdout).ok()?;
    let name = value.get("nameWithOwner").and_then(|v| v.as_str())?.to_string();
    let url = value.get("url").and_then(|v| v.as_str())?.to_string();
    let default_branch = value
        .get("defaultBranchRef")
        .and_then(|v| v.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or("main")
        .to_string();
    Some((name, url, default_branch))
}

fn visibility(root: &Path) -> Option<String> {
    let result = run(root, &["gh", "repo", "view", "--json", "visibility"], 30).ok()?;
    if !result.success {
        return None;
    }
    let value = json::parse(&result.stdout).ok()?;
    value.get("visibility").and_then(|v| v.as_str()).map(|v| v.to_string())
}

pub fn workflow_exists(root: &Path) -> bool {
    root.join(WORKFLOW_PATH).is_file()
}

fn ensure_workflow(root: &Path) -> Result<bool> {
    let path = root.join(WORKFLOW_PATH);
    if path.is_file() {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| Error::new(format!("não consegui criar {}: {}", parent.display(), e)))?;
    }
    std::fs::write(&path, WORKFLOW)
        .map_err(|e| Error::new(format!("não consegui escrever o workflow: {}", e)))?;
    let _ = run(root, &["git", "add", WORKFLOW_PATH], 30);
    let commit = run(
        root,
        &["git", "commit", "-m", "chore: adiciona workflow do webuild"],
        60,
    );
    if let Ok(result) = &commit {
        if !result.success {
            // Já pode estar commitado ou não há identidade; não é fatal.
        }
    }
    Ok(true)
}

fn sanitize_repo_name(name: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() {
        "meu-app".to_string()
    } else {
        out
    }
}

pub fn status(root: &Path) -> Json {
    let gh = gh_available();
    let login = if gh { gh_login() } else { None };
    let remote = git_remote(root);
    let info = if remote.is_some() { repo_info(root) } else { None };
    let branch = current_branch(root).unwrap_or_else(|_| "?".to_string());
    let (repo, url, default_branch) = match info {
        Some((repo, url, default_branch)) => (Some(repo), Some(url), default_branch),
        None => (
            None,
            None,
            "main".to_string(),
        ),
    };
    let open_prs = if repo.is_some() {
        run(
            root,
            &[
                "gh",
                "pr",
                "list",
                "--json",
                "number",
                "--limit",
                "100",
            ],
            40,
        )
        .ok()
        .filter(|result| result.success)
        .and_then(|result| json::parse(&result.stdout).ok())
        .and_then(|value| match value {
            Json::Arr(items) => Some(items.len()),
            _ => None,
        })
        .unwrap_or(0)
    } else {
        0
    };
    let dirty = dirty_count(root);
    Json::obj(vec![
        ("gh_available", Json::Bool(gh)),
        (
            "gh_login",
            match login {
                Some(login) => Json::str(login),
                None => Json::Null,
            },
        ),
        ("has_remote", Json::Bool(remote.is_some())),
        (
            "remote",
            match remote {
                Some(url) => Json::str(url),
                None => Json::Null,
            },
        ),
        (
            "repo",
            match repo {
                Some(repo) => Json::str(repo),
                None => Json::Null,
            },
        ),
        (
            "repo_url",
            match url {
                Some(url) => Json::str(url),
                None => Json::Null,
            },
        ),
        ("branch", Json::str(branch)),
        ("default_branch", Json::str(default_branch)),
        (
            "visibility",
            match visibility(root) {
                Some(value) => Json::str(value),
                None => Json::Null,
            },
        ),
        ("dirty", Json::num(dirty as f64)),
        ("open_prs", Json::num(open_prs as f64)),
        ("workflow", Json::Bool(workflow_exists(root))),
    ])
}

pub fn publish(root: &Path, name: &str, private: bool) -> Result<PublishResult> {
    if !gh_available() {
        return Err(Error::new(
            "GitHub CLI (gh) não encontrado. Instale em https://cli.github.com/ e rode `gh auth login`.",
        ));
    }
    if gh_login().is_none() {
        return Err(Error::new(
            "Você não está logado no GitHub. Rode `gh auth login` no terminal e tente de novo.",
        ));
    }
    if !root.join(".git").exists() {
        return Err(Error::new("o projeto não é um repositório git"));
    }

    let mut warnings = Vec::new();
    let workflow_created = ensure_workflow(root)?;

    // Garante um branch principal chamado main para o workflow e a proteção.
    let branch = current_branch(root).unwrap_or_else(|_| "main".to_string());
    let mut created = false;

    if git_remote(root).is_none() {
        if branch != "main" {
            let _ = run(root, &["git", "branch", "-M", "main"], 30);
        }
        let repo_name = sanitize_repo_name(name);
        let visibility = if private { "--private" } else { "--public" };
        let result = run(
            root,
            &[
                "gh",
                "repo",
                "create",
                &repo_name,
                visibility,
                "--source",
                ".",
                "--remote",
                "origin",
                "--push",
                "--description",
                "Projeto construído com webuild (TDD + gate).",
            ],
            240,
        )?;
        if !result.success {
            return Err(Error::new(format!(
                "não consegui criar o repositório: {}",
                result.stderr.trim()
            )));
        }
        created = true;
    } else {
        let push = run(root, &["git", "push", "-u", "origin", "HEAD"], 240)?;
        if !push.success {
            // Pode ser branch sem upstream; tenta novamente no branch atual.
            let push = run(root, &["git", "push", "-u", "origin", &current_branch(root)?], 240)?;
            if !push.success {
                warnings.push(format!("push falhou: {}", push.stderr.trim()));
            }
        }
    }

    let info = repo_info(root)
        .ok_or_else(|| Error::new("repositório criado, mas não consegui ler os dados dele"))?;
    let (repo, url, default_branch) = info;

    // Habilita auto-merge e squash.
    let auto = run(
        root,
        &[
            "gh",
            "api",
            "-X",
            "PATCH",
            &format!("repos/{}", repo),
            "-F",
            "allow_auto_merge=true",
            "-F",
            "allow_squash_merge=true",
            "-F",
            "delete_branch_on_merge=true",
        ],
        60,
    );
    if !auto.map(|result| result.success).unwrap_or(false) {
        warnings.push("não consegui habilitar auto-merge; o merge será manual".to_string());
    }

    // Proteção de branch: exige o check "gate".
    let protection = serde_free_protection_json();
    let temp = std::env::temp_dir().join(format!(
        "webuild-protection-{}.json",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    ));
    std::fs::write(&temp, protection.render()).ok();
    let prot = run(
        root,
        &[
            "gh",
            "api",
            "-X",
            "PUT",
            &format!("repos/{}/branches/{}/protection", repo, default_branch),
            "--input",
            &temp.display().to_string(),
        ],
        60,
    );
    let _ = std::fs::remove_file(&temp);
    match prot {
        Ok(result) if result.success => {}
        Ok(result) => warnings.push(format!(
            "proteção de branch não aplicada (pode exigir repositório público ou plano maior): {}",
            result.stderr.lines().next().unwrap_or("erro")
        )),
        Err(e) => warnings.push(format!("proteção de branch não aplicada: {}", e.message)),
    }

    if workflow_created {
        warnings.push("workflow do gate criado e commitado".to_string());
    }

    Ok(PublishResult {
        url,
        repo,
        created,
        warnings,
    })
}

fn serde_free_protection_json() -> Json {
    Json::obj(vec![
        (
            "required_status_checks",
            Json::obj(vec![
                ("strict", Json::Bool(true)),
                (
                    "contexts",
                    Json::Arr(vec![Json::str("gate")]),
                ),
            ]),
        ),
        ("enforce_admins", Json::Bool(false)),
        ("required_pull_request_reviews", Json::Null),
        ("restrictions", Json::Null),
        ("allow_force_pushes", Json::Bool(false)),
        ("allow_deletions", Json::Bool(false)),
        ("required_conversation_resolution", Json::Bool(false)),
    ])
}

pub fn propose(root: &Path, title: &str, body: &str) -> Result<ProposalResult> {
    if !gh_available() || gh_login().is_none() {
        return Err(Error::new(
            "GitHub não configurado. Rode `gh auth login` e publique o projeto primeiro.",
        ));
    }
    let (repo, _url, default_branch) =
        repo_info(root).ok_or_else(|| Error::new("projeto sem repositório no GitHub; rode `webuild publish`"))?;
    let mut warnings = Vec::new();
    let _ = ensure_workflow(root);

    let head = current_branch(root)?;
    if head == default_branch || head == "HEAD" {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let branch = format!("webuild/proposta-{}", stamp);
        run_ok(root, &["git", "checkout", "-b", &branch], 30)?;
    }

    let head = current_branch(root)?;

    let add = run(root, &["git", "add", "-A"], 60)?;
    if !add.success {
        return Err(Error::new(format!("git add falhou: {}", add.stderr.trim())));
    }
    let commit = run(root, &["git", "commit", "-m", title], 90)?;
    if !commit.success {
        let ahead = run(
            root,
            &["git", "rev-list", "--count", &format!("origin/{}..HEAD", default_branch)],
            30,
        )?;
        let count: u64 = ahead.stdout.trim().parse().unwrap_or(0);
        if count == 0 {
            return Err(Error::new(
                "não há mudanças para propor. Edite o projeto e rode de novo.",
            ));
        }
    }

    let push = run(root, &["git", "push", "-u", "origin", &head], 240)?;
    if !push.success {
        return Err(Error::new(format!(
            "git push falhou: {}",
            push.stderr.trim()
        )));
    }

    let body_path = std::env::temp_dir().join(format!(
        "webuild-proposal-{}.md",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    ));
    std::fs::write(&body_path, body).map_err(|e| Error::new(e.to_string()))?;

    let create = run(
        root,
        &[
            "gh",
            "pr",
            "create",
            "--repo",
            &repo,
            "--title",
            title,
            "--body-file",
            &body_path.display().to_string(),
            "--base",
            &default_branch,
            "--head",
            &head,
        ],
        180,
    );
    let _ = std::fs::remove_file(&body_path);
    let create = create?;
    if !create.success {
        return Err(Error::new(format!(
            "não consegui abrir o PR: {}",
            create.stderr.trim()
        )));
    }
    let url = create
        .stdout
        .lines()
        .find(|line| line.contains("/pull/"))
        .map(|line| line.trim().to_string())
        .ok_or_else(|| Error::new("PR criado, mas não encontrei a URL na saída do gh"))?;
    let number = url
        .rsplit('/')
        .next()
        .and_then(|value| value.parse::<u64>().ok());

    let mut auto_merge = false;
    if let Some(number) = number {
        let merge = run(
            root,
            &[
                "gh",
                "pr",
                "merge",
                &number.to_string(),
                "--repo",
                &repo,
                "--auto",
                "--squash",
            ],
            90,
        );
        match merge {
            Ok(result) if result.success => auto_merge = true,
            Ok(result) => warnings.push(format!(
                "auto-merge não habilitado: {}",
                result.stderr.lines().next().unwrap_or("")
            )),
            Err(e) => warnings.push(format!("auto-merge não habilitado: {}", e.message)),
        }
    }

    Ok(ProposalResult {
        url,
        number,
        auto_merge,
        warnings,
    })
}

pub fn list_prs(root: &Path) -> Result<Json> {
    let (repo, _, _) = repo_info(root)
        .ok_or_else(|| Error::new("projeto sem repositório no GitHub"))?;
    let result = run(
        root,
        &[
            "gh",
            "pr",
            "list",
            "--repo",
            &repo,
            "--json",
            "number,title,url,state,isDraft,headRefName,mergeStateStatus,author",
            "--limit",
            "30",
        ],
        60,
    )?;
    if !result.success {
        return Err(Error::new(format!(
            "gh pr list falhou: {}",
            result.stderr.trim()
        )));
    }
    json::parse(&result.stdout).map_err(|e| Error::new(format!("saída inválida do gh: {}", e)))
}

/// Corpo padrão de uma proposta, com a evidência do gate.
pub fn proposal_body(summary: &str, gate_report: &str) -> String {
    format!(
        "{}\n\n## Evidência do gate (local)\n\n```text\n{}\n```\n\n---\nGerado pelo webuild. O merge só entra quando o check `gate` passar no CI.\n",
        summary.trim(),
        gate_report.trim()
    )
}
