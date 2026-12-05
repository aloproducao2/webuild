//! Gate local do webuild.
//!
//! Portas implementadas nesta versão:
//! - G1: testes (`[gate.test].default`).
//! - G2: cobertura de spec (IDs ↔ anotações `@spec:`).
//! - G3: prova do vermelho (red-proof) com git worktree.
//! - G4–G7: executados no hub (marcados como não executados aqui).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use webuild_core::lang::{tr, Lang};
use webuild_core::manifest::Manifest;
use webuild_core::report::{GateReport, Stage, Status};
use webuild_core::util::{combined_output, run_command, truncate, CmdResult};
use webuild_core::{Error, Result};

macro_rules! tfmt {
    ($lang:expr, $pt:literal, $en:literal, $es:literal $(, $arg:expr)*) => {{
        match $lang {
            Lang::PtBr => format!($pt $(, $arg)*),
            Lang::En => format!($en $(, $arg)*),
            Lang::Es => format!($es $(, $arg)*),
        }
    }};
}

pub struct GateOptions {
    pub fast: bool,
    /// Modo CI: compara com a base do PR e prova o vermelho contra o merge-base.
    pub ci: bool,
    /// Idioma do relatório.
    pub lang: Lang,
}

impl Default for GateOptions {
    fn default() -> Self {
        Self {
            fast: false,
            ci: false,
            lang: Lang::PtBr,
        }
    }
}

pub fn run(root: &Path, options: &GateOptions) -> Result<GateReport> {
    let started = Instant::now();
    let lang = options.lang;
    let manifest = Manifest::load(root)?;
    let mut stages: Vec<Stage> = Vec::new();
    let mut spec_ids: Vec<String> = Vec::new();
    let mut test_files: Vec<String> = Vec::new();

    // G1 — testes
    let test_result = run_tests(root, &manifest);
    let tests_ok = test_result.as_ref().map(|r| r.success).unwrap_or(false);
    stages.push(match &test_result {
        Ok(result) => {
            let title = tr(lang, "Testes", "Tests", "Pruebas");
            let mut stage = if result.success {
                Stage::new(
                    "G1",
                    title,
                    Status::Pass,
                    tfmt!(
                        lang,
                        "`{}` passou em {} ms",
                        "`{}` passed in {} ms",
                        "`{}` pasó en {} ms",
                        manifest.gate.test_default,
                        result.duration_ms
                    ),
                )
            } else if result.timed_out {
                Stage::new(
                    "G1",
                    title,
                    Status::Fail,
                    tfmt!(
                        lang,
                        "`{}` estourou o tempo limite",
                        "`{}` timed out",
                        "`{}` superó el tiempo límite",
                        manifest.gate.test_default
                    ),
                )
            } else {
                Stage::new(
                    "G1",
                    title,
                    Status::Fail,
                    tfmt!(
                        lang,
                        "`{}` falhou (código de saída {})",
                        "`{}` failed (exit code {})",
                        "`{}` falló (código de salida {})",
                        manifest.gate.test_default,
                        format!("{:?}", result.code)
                    ),
                )
            };
            stage.output = combined_output(result, 12_000);
            stage
        }
        Err(e) => Stage::new(
            "G1",
            tr(lang, "Testes", "Tests", "Pruebas"),
            Status::Fail,
            e.message.clone(),
        ),
    });

    let behavior_title = tr(
        lang,
        "Comportamento × spec",
        "Behavior × spec",
        "Comportamiento × spec",
    );

    // G2 — spec ↔ testes
    match webuild_core::scan::index(root, &manifest) {
        Ok(index) => {
            spec_ids = index.ids.keys().cloned().collect();
            test_files = index.tests.iter().map(|t| t.file.clone()).collect();
            let missing = index.missing_in_tests();
            let unknown = index.unknown_refs();
            let untagged = index.untagged_tests();

            let mut problems: Vec<String> = Vec::new();
            if index.ids.is_empty() {
                problems.push(
                    tr(
                        lang,
                        "nenhum ID de spec encontrado (use IDs como `FC-001` na pasta de spec)",
                        "no spec ID found (use IDs like `FC-001` in the spec folder)",
                        "no se encontró ningún ID de spec (usa IDs como `FC-001` en la carpeta de spec)",
                    )
                    .to_string(),
                );
            }
            if !missing.is_empty() {
                problems.push(tfmt!(
                    lang,
                    "IDs da spec sem teste: {}",
                    "spec IDs without a test: {}",
                    "IDs de spec sin prueba: {}",
                    missing.join(", ")
                ));
            }
            if !unknown.is_empty() {
                problems.push(tfmt!(
                    lang,
                    "testes citam IDs que não existem na spec: {}",
                    "tests reference IDs that do not exist in the spec: {}",
                    "las pruebas citan IDs que no existen en la spec: {}",
                    unknown.join(", ")
                ));
            }
            if !untagged.is_empty() {
                problems.push(tfmt!(
                    lang,
                    "arquivos de teste sem `@spec:`: {}",
                    "test files without `@spec:`: {}",
                    "archivos de prueba sin `@spec:`: {}",
                    untagged.join(", ")
                ));
            }

            let detail = tfmt!(
                lang,
                "{} ID(s) de spec, {} arquivo(s) de teste",
                "{} spec ID(s), {} test file(s)",
                "{} ID(s) de spec, {} archivo(s) de prueba",
                index.id_count(),
                index.tests.len()
            );
            let stage = if problems.is_empty() {
                Stage::new("G2", behavior_title, Status::Pass, detail)
            } else if manifest.gate.require_spec_ids {
                Stage::new(
                    "G2",
                    behavior_title,
                    Status::Fail,
                    format!("{}\n{}", detail, problemas_em_linhas(&problems)),
                )
            } else {
                Stage::new(
                    "G2",
                    behavior_title,
                    Status::Warn,
                    format!("{}\n{}", detail, problemas_em_linhas(&problems)),
                )
            };
            stages.push(stage);
        }
        Err(e) => stages.push(Stage::new(
            "G2",
            behavior_title,
            Status::Fail,
            e.message,
        )),
    }

    let red_title = tr(lang, "Prova do vermelho", "Red-proof", "Prueba del rojo");
    // G3 — prova do vermelho
    if options.fast {
        stages.push(Stage::new(
            "G3",
            red_title,
            Status::Skip,
            tr(
                lang,
                "modo --fast: red-proof não executado",
                "--fast mode: red-proof not run",
                "modo --fast: red-proof no ejecutado",
            ),
        ));
    } else if !manifest.gate.red_proof {
        stages.push(Stage::new(
            "G3",
            red_title,
            Status::Skip,
            tr(
                lang,
                "desativada no manifesto (`red_proof = false`)",
                "disabled in the manifest (`red_proof = false`)",
                "desactivada en el manifiesto (`red_proof = false`)",
            ),
        ));
    } else if !tests_ok {
        stages.push(Stage::new(
            "G3",
            red_title,
            Status::Skip,
            tr(
                lang,
                "testes ainda não passam; corrija G1 primeiro para provar o vermelho",
                "tests are not passing yet; fix G1 first to prove red",
                "las pruebas aún no pasan; corrige G1 primero para probar el rojo",
            ),
        ));
    } else {
        stages.push(red_proof(root, &manifest, options.ci, lang));
    }

    // Portas do hub — não executadas localmente.
    stages.push(Stage::new(
        "G4",
        tr(
            lang,
            "Deriva spec × código",
            "Spec × code drift",
            "Deriva spec × código",
        ),
        Status::Skip,
        tr(
            lang,
            "executado no hub (revisão assistida por IA)",
            "runs in the hub (AI-assisted review)",
            "se ejecuta en el hub (revisión asistida por IA)",
        ),
    ));
    stages.push(Stage::new(
        "G5",
        tr(
            lang,
            "Revisão independente",
            "Independent review",
            "Revisión independiente",
        ),
        Status::Skip,
        tr(
            lang,
            "executado no hub (2 revisores de contexto virgem)",
            "runs in the hub (2 fresh-context reviewers)",
            "se ejecuta en el hub (2 revisores de contexto virgen)",
        ),
    ));
    stages.push(Stage::new(
        "G6",
        tr(
            lang,
            "Segurança e licença",
            "Security and license",
            "Seguridad y licencia",
        ),
        Status::Skip,
        tr(
            lang,
            "executado no hub (dependências, segredos, SBOM)",
            "runs in the hub (dependencies, secrets, SBOM)",
            "se ejecuta en el hub (dependencias, secretos, SBOM)",
        ),
    ));
    stages.push(Stage::new(
        "G7",
        tr(lang, "Aprovação humana", "Human approval", "Aprobación humana"),
        Status::Skip,
        tr(
            lang,
            "executado no hub (dono aprova spec e áreas sensíveis)",
            "runs in the hub (owner approves spec and sensitive areas)",
            "se ejecuta en el hub (el dueño aprueba spec y áreas sensibles)",
        ),
    ));

    let passed = stages.iter().all(|s| s.status != Status::Fail);
    Ok(GateReport {
        project_name: manifest.project.name.clone(),
        root: webuild_core::util::display_path(root),
        passed,
        duration_ms: started.elapsed().as_millis(),
        stages,
        spec_ids,
        test_files,
        lang,
    })
}

fn problemas_em_linhas(problems: &[String]) -> String {
    problems
        .iter()
        .map(|p| format!("• {}", p))
        .collect::<Vec<_>>()
        .join("\n")
}

fn run_tests(root: &Path, manifest: &Manifest) -> Result<CmdResult> {
    run_command(
        &manifest.gate.test_default,
        root,
        Duration::from_secs(900),
    )
}

fn red_proof(root: &Path, manifest: &Manifest, ci: bool, lang: Lang) -> Stage {
    let id = "G3";
    let title = tr(lang, "Prova do vermelho", "Red-proof", "Prueba del rojo");

    let head = match run_command("git rev-parse --verify HEAD", root, Duration::from_secs(30)) {
        Ok(r) => r,
        Err(e) => {
            return Stage::new(
                id,
                title,
                Status::Warn,
                tfmt!(
                    lang,
                    "git indisponível: {}",
                    "git unavailable: {}",
                    "git no disponible: {}",
                    e.message
                ),
            )
        }
    };
    if !head.success {
        return Stage::new(
            id,
            title,
            Status::Warn,
            tr(
                lang,
                "sem commit inicial no git; rode `git init` e um commit para usar a prova do vermelho",
                "no initial git commit; run `git init` and commit to use red-proof",
                "sin commit inicial en git; ejecuta `git init` y un commit para usar la prueba del rojo",
            ),
        );
    }

    // No CI, a base é o merge-base do PR; localmente, comparamos com a árvore de trabalho.
    let base_ref = if ci {
        std::env::var("GITHUB_BASE_REF")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
    } else {
        None
    };
    let base_commit = match &base_ref {
        Some(base) => {
            let remote = format!("origin/{}", base);
            let merge_base = run_command(
                &format!("git merge-base HEAD {}", remote),
                root,
                Duration::from_secs(60),
            );
            match merge_base {
                Ok(result) if result.success && !result.stdout.trim().is_empty() => {
                    result.stdout.trim().to_string()
                }
                _ => match run_command(
                    &format!("git rev-parse {}", remote),
                    root,
                    Duration::from_secs(30),
                ) {
                    Ok(result) if result.success && !result.stdout.trim().is_empty() => {
                        result.stdout.trim().to_string()
                    }
                    _ => "HEAD".to_string(),
                },
            }
        }
        None => "HEAD".to_string(),
    };

    let changed = if base_ref.is_some() && base_commit != "HEAD" {
        match diff_files(root, &base_commit) {
            Ok(files) => files,
            Err(e) => return Stage::new(id, title, Status::Warn, e.message),
        }
    } else {
        match changed_files(root) {
            Ok(files) => files,
            Err(e) => return Stage::new(id, title, Status::Warn, e.message),
        }
    };

    let test_like: Vec<String> = changed
        .into_iter()
        .filter(|rel| is_test_like(root, rel))
        .collect();

    if test_like.is_empty() {
        return Stage::new(
            id,
            title,
            Status::Skip,
            if base_ref.is_some() {
                tr(
                    lang,
                    "nenhum teste novo ou alterado em relação à base do PR; nada a provar",
                    "no new or changed test relative to the PR base; nothing to prove",
                    "ninguna prueba nueva o modificada respecto a la base del PR; nada que probar",
                )
            } else {
                tr(
                    lang,
                    "nenhum teste novo ou alterado na árvore de trabalho; nada a provar",
                    "no new or changed test in the working tree; nothing to prove",
                    "ninguna prueba nueva o modificada en el árbol de trabajo; nada que probar",
                )
            },
        );
    }

    let worktree = red_worktree_path();
    let add = run_args(
        &[
            "git".to_string(),
            "-C".to_string(),
            root.to_string_lossy().to_string(),
            "worktree".to_string(),
            "add".to_string(),
            "--detach".to_string(),
            worktree.to_string_lossy().to_string(),
            base_commit.clone(),
        ],
        root,
        Duration::from_secs(120),
    );
    match add {
        Ok(r) if r.success => {}
        Ok(r) => {
            return Stage::new(
                id,
                title,
                Status::Warn,
                tfmt!(
                    lang,
                    "não consegui criar worktree temporária: {}",
                    "could not create a temporary worktree: {}",
                    "no pude crear la worktree temporal: {}",
                    truncate(r.stderr.trim(), 500)
                ),
            )
        }
        Err(e) => return Stage::new(id, title, Status::Warn, e.message),
    }

    let mut copied = 0usize;
    for rel in &test_like {
        let src = root.join(rel);
        if !src.is_file() {
            continue;
        }
        let dest = worktree.join(rel);
        if let Some(parent) = dest.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if std::fs::copy(&src, &dest).is_ok() {
            copied += 1;
        }
    }

    let base_result = run_command(
        &manifest.gate.test_default,
        &worktree,
        Duration::from_secs(900),
    );

    cleanup_worktree(root, &worktree);

    match base_result {
        Err(e) => Stage::new(
            id,
            title,
            Status::Warn,
            tfmt!(
                lang,
                "erro ao rodar a base: {}",
                "error running the base: {}",
                "error al ejecutar la base: {}",
                e.message
            ),
        ),
        Ok(result) if result.timed_out => Stage::new(
            id,
            title,
            Status::Fail,
            tfmt!(
                lang,
                "a base estourou o tempo limite ({} teste(s) copiado(s))",
                "the base timed out ({} test(s) copied)",
                "la base superó el tiempo límite ({} prueba(s) copiada(s))",
                copied
            ),
        ),
        Ok(result) if result.code == Some(0) => Stage::with_output(
            Stage::new(
                id,
                title,
                Status::Fail,
                tfmt!(
                    lang,
                    "os {} teste(s) novo(s) passam mesmo sem a implementação — eles não provam a mudança. Escreva um teste que falhe sem o seu código.",
                    "the {} new test(s) pass even without the implementation — they do not prove the change. Write a test that fails without your code.",
                    "las {} prueba(s) nueva(s) pasan incluso sin la implementación — no prueban el cambio. Escribe una prueba que falle sin tu código.",
                    copied
                ),
            ),
            combined_output(&result, 4_000),
        ),
        Ok(result) => Stage::with_output(
            Stage::new(
                id,
                title,
                Status::Pass,
                tfmt!(
                    lang,
                    "os testes novos falham na versão anterior (prova do vermelho ok, {} arquivo(s) copiado(s))",
                    "the new tests fail on the previous version (red-proof ok, {} file(s) copied)",
                    "las pruebas nuevas fallan en la versión anterior (prueba del rojo ok, {} archivo(s) copiado(s))",
                    copied
                ),
            ),
            combined_output(&result, 2_000),
        ),
    }
}

fn run_args(args: &[String], cwd: &Path, timeout: Duration) -> Result<CmdResult> {
    webuild_core::util::run_args(args, cwd, timeout)
}

fn red_worktree_path() -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("webuild-redproof-{}-{}", std::process::id(), stamp))
}

fn cleanup_worktree(root: &Path, worktree: &Path) {
    let _ = run_args(
        &[
            "git".to_string(),
            "-C".to_string(),
            root.to_string_lossy().to_string(),
            "worktree".to_string(),
            "remove".to_string(),
            "--force".to_string(),
            worktree.to_string_lossy().to_string(),
        ],
        root,
        Duration::from_secs(120),
    );
    if worktree.exists() {
        let _ = std::fs::remove_dir_all(worktree);
    }
    let _ = run_args(
        &[
            "git".to_string(),
            "-C".to_string(),
            root.to_string_lossy().to_string(),
            "worktree".to_string(),
            "prune".to_string(),
        ],
        root,
        Duration::from_secs(60),
    );
}

fn diff_files(root: &Path, base_commit: &str) -> Result<Vec<String>> {
    let result = run_command(
        &format!("git diff --name-only {}...HEAD", base_commit),
        root,
        Duration::from_secs(60),
    )?;
    if !result.success {
        return Err(Error::new(format!(
            "git diff falhou: {}",
            truncate(result.stderr.trim(), 300)
        )));
    }
    Ok(result
        .stdout
        .lines()
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect())
}

fn changed_files(root: &Path) -> Result<Vec<String>> {
    let result = run_command("git status --porcelain", root, Duration::from_secs(60))?;
    if !result.success {
        return Err(Error::new(format!(
            "git status falhou: {}",
            truncate(result.stderr.trim(), 300)
        )));
    }
    let mut files = Vec::new();
    for line in result.stdout.lines() {
        if line.len() < 4 {
            continue;
        }
        let mut path = line[3..].trim().to_string();
        if path.starts_with('"') && path.ends_with('"') && path.len() >= 2 {
            path = path[1..path.len() - 1].to_string();
        }
        if let Some((_, after)) = path.split_once(" -> ") {
            path = after.trim().to_string();
        }
        if !path.is_empty() {
            files.push(path.replace('\\', "/"));
        }
    }
    Ok(files)
}

fn is_test_like(root: &Path, rel: &str) -> bool {
    let lower = rel.to_lowercase();
    let code = [
        ".rs", ".py", ".js", ".mjs", ".cjs", ".ts", ".tsx", ".jsx", ".go", ".java", ".kt",
        ".swift", ".cs", ".rb", ".php", ".c", ".cpp", ".h", ".hpp",
    ];
    if !code.iter().any(|ext| lower.ends_with(ext)) {
        return false;
    }
    if lower.contains("test") {
        return true;
    }
    let full = root.join(rel);
    match std::fs::metadata(&full) {
        Ok(meta) if meta.len() <= 2_000_000 => {}
        _ => return false,
    }
    match std::fs::read_to_string(&full) {
        Ok(text) => webuild_core::scan::has_test_marker(&text),
        Err(_) => false,
    }
}

/// Utilidade para testar se um comando existe (usado pela interface).
pub fn command_exists(name: &str) -> Option<String> {
    let finder = if cfg!(windows) { "where" } else { "which" };
    let out = Command::new(finder).arg(name).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines()
        .next()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}
