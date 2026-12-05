//! webuild — CLI e interface local.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use webuild_cli::{forge, server, settings};
use webuild_core::manifest::Manifest;
use webuild_core::util::run_command;
use webuild_core::{project, template, Error, Result};

const HELP: &str = r#"webuild — estúdio de apps com TDD

Uso:
  webuild                       abre a interface (duplo clique amigável)
  webuild new <pasta> [--name "Nome"] [--summary "Resumo"] [--license AGPL-3.0-only] [--no-git]
  webuild test  [--dir <pasta>]
  webuild gate  [--dir <pasta>] [--fast] [--json]
  webuild explain [--dir <pasta>]
  webuild ui    [--root <pasta>] [--port 4317] [--no-open]
  webuild publish [--name <repo>] [--private]
  webuild propose [--title "Título"] [--message "Resumo"]
  webuild prs
  webuild github
  webuild help | version

Exemplos:
  webuild new meu-app
  webuild ui --root D:\WE-BUILD
  webuild gate --dir D:\WE-BUILD\meu-app

Um projeto webuild tem: webuild.toml, spec/ (IDs), tests/ (com @spec) e docs.
O gate local roda os testes, confere a cobertura de spec e prova o vermelho.
"#;

fn main() {
    if let Err(e) = run() {
        eprintln!("webuild: {}", e.message);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        // Duplo clique no Windows: abre a interface em vez de só imprimir ajuda.
        println!("webuild — abrindo a interface em http://127.0.0.1:4317 ...");
        println!("Para ver os comandos de terminal: webuild help");
        return cmd_ui(Vec::new());
    }
    let command = args.remove(0);
    match command.as_str() {
        "new" | "init" => cmd_new(args),
        "test" => cmd_test(args),
        "gate" => cmd_gate(args),
        "explain" => cmd_explain(args),
        "ui" | "serve" => cmd_ui(args),
        "publish" => cmd_publish(args),
        "propose" => cmd_propose(args),
        "prs" => cmd_prs(args),
        "github" => cmd_github(args),
        "help" | "--help" | "-h" => {
            print!("{}", HELP);
            Ok(())
        }
        "version" | "--version" | "-V" => {
            println!("webuild {}", webuild_core::VERSION);
            Ok(())
        }
        other => Err(Error::new(format!(
            "comando desconhecido: `{}`. Rode `webuild help`.",
            other
        ))),
    }
}

struct Parsed {
    positional: Vec<String>,
    values: HashMap<String, String>,
    flags: Vec<String>,
}

const VALUE_FLAGS: &[&str] = &[
    "--name",
    "--summary",
    "--license",
    "--dir",
    "--port",
    "--root",
    "--command",
    "--title",
    "--message",
    "--lang",
];

fn parse_args(args: Vec<String>) -> Parsed {
    let mut parsed = Parsed {
        positional: Vec::new(),
        values: HashMap::new(),
        flags: Vec::new(),
    };
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if let Some(rest) = arg.strip_prefix("--") {
            if let Some((key, value)) = rest.split_once('=') {
                parsed.values.insert(key.to_string(), value.to_string());
            } else if VALUE_FLAGS.contains(&arg.as_str()) && i + 1 < args.len() {
                parsed.values.insert(rest.to_string(), args[i + 1].clone());
                i += 1;
            } else {
                parsed.flags.push(rest.to_string());
            }
        } else {
            parsed.positional.push(arg.clone());
        }
        i += 1;
    }
    parsed
}

impl Parsed {
    fn value(&self, name: &str) -> Option<&str> {
        self.values.get(name).map(|s| s.as_str())
    }

    fn flag(&self, name: &str) -> bool {
        self.flags.iter().any(|f| f == name)
    }
}

fn resolve_root(parsed: &Parsed) -> Result<PathBuf> {
    let start = match parsed.value("dir") {
        Some(dir) => PathBuf::from(dir),
        None => std::env::current_dir().map_err(|e| Error::new(e.to_string()))?,
    };
    project::find_root(&start)
}

fn cmd_new(args: Vec<String>) -> Result<()> {
    let parsed = parse_args(args);
    let path = parsed
        .positional
        .first()
        .ok_or_else(|| Error::new("informe a pasta do projeto. Ex.: webuild new meu-app"))?;
    let target = PathBuf::from(path);
    let name = parsed
        .value("name")
        .map(|s| s.to_string())
        .or_else(|| {
            target
                .file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_string())
        })
        .unwrap_or_else(|| "meu-app".to_string());
    let summary = parsed
        .value("summary")
        .unwrap_or("Um app criado com webuild.")
        .to_string();
    let license = parsed
        .value("license")
        .unwrap_or("AGPL-3.0-only")
        .to_string();

    if target.exists() {
        let has_content = std::fs::read_dir(&target)
            .map(|mut dir| dir.next().is_some())
            .unwrap_or(true);
        if has_content {
            return Err(Error::new(format!(
                "a pasta `{}` já existe e não está vazia",
                target.display()
            )));
        }
    }
    std::fs::create_dir_all(&target)?;
    let created = template::scaffold(&target, &name, &summary, &license)?;

    if !parsed.flag("no-git") {
        match project::init_git(&target) {
            Ok(_) => println!("git: commit inicial criado (necessário para a prova do vermelho)."),
            Err(e) => eprintln!(
                "aviso: git não configurado ({}).\n       rode `git init` e um commit para usar a prova do vermelho.",
                e.message
            ),
        }
    }

    println!("\nProjeto `{}` criado em {}", name, target.display());
    println!("{} arquivo(s) criado(s).\n", created.len());
    println!("Próximos passos:");
    println!("  cd {}", target.display());
    println!("  cargo test");
    println!("  webuild gate");
    Ok(())
}

fn cmd_test(args: Vec<String>) -> Result<()> {
    let parsed = parse_args(args);
    let root = resolve_root(&parsed)?;
    let manifest = Manifest::load(&root)?;
    println!("rodando: {}", manifest.gate.test_default);
    let result = run_command(
        &manifest.gate.test_default,
        &root,
        Duration::from_secs(900),
    )?;
    if !result.stdout.is_empty() {
        print!("{}", result.stdout);
    }
    if !result.stderr.is_empty() {
        eprint!("{}", result.stderr);
    }
    println!("\n({} ms)", result.duration_ms);
    if !result.success {
        std::process::exit(result.code.unwrap_or(1));
    }
    Ok(())
}

fn cmd_gate(args: Vec<String>) -> Result<()> {
    let parsed = parse_args(args);
    let root = resolve_root(&parsed)?;
    let report = webuild_gate::run(
        &root,
        &webuild_gate::GateOptions {
            fast: parsed.flag("fast"),
            ci: parsed.flag("ci"),
            lang: cli_lang(&parsed),
        },
    )?;
    if parsed.flag("json") {
        println!("{}", report.to_json().render());
    } else {
        print!("{}", report.to_human());
    }
    if !report.passed {
        std::process::exit(1);
    }
    Ok(())
}

fn cmd_explain(args: Vec<String>) -> Result<()> {
    let parsed = parse_args(args);
    let root = resolve_root(&parsed)?;
    let manifest = Manifest::load(&root)?;
    println!("Projeto: {} — {}", manifest.project.name, manifest.project.summary);
    println!("Raiz: {}", root.display());
    println!(
        "Licença: {} · Visibilidade: {}",
        manifest.project.license, manifest.project.visibility
    );
    if let Some(kit) = &manifest.kit {
        println!("Kit: {} v{}", kit.name, kit.version);
    }
    println!(
        "Gate: perfil {} · comando `{}` · red-proof: {} · IDs obrigatórios: {}",
        manifest.gate.profile,
        manifest.gate.test_default,
        if manifest.gate.red_proof { "sim" } else { "não" },
        if manifest.gate.require_spec_ids { "sim" } else { "não" }
    );
    if !manifest.gate.matrix.is_empty() {
        println!("Plataformas: {}", manifest.gate.matrix.join(", "));
    }
    println!();

    match webuild_core::scan::index(&root, &manifest) {
        Ok(index) => {
            println!("Specs ({} ID(s)):", index.ids.len());
            for (id, files) in &index.ids {
                println!("  {} — {}", id, files.join(", "));
            }
            if index.ids.is_empty() {
                println!("  (nenhum ID encontrado)");
            }
            println!("\nTestes ({} arquivo(s)):", index.tests.len());
            for test in &index.tests {
                let refs = if test.refs.is_empty() {
                    "(sem @spec)".to_string()
                } else {
                    test.refs.join(", ")
                };
                println!("  {} → {}", test.file, refs);
            }
            if index.tests.is_empty() {
                println!("  (nenhum arquivo de teste encontrado)");
            }
        }
        Err(e) => println!("Specs: não consegui ler ({})", e.message),
    }

    println!("\nArquivos (até 40):");
    for file in webuild_core::scan::list_project_files(&root)
        .into_iter()
        .take(40)
    {
        println!("  {}", file);
    }

    println!("\nDocumentos de funcionamento:");
    for (name, label) in [
        ("COMO-FUNCIONA.md", "mapa do projeto"),
        ("INVARIANTES.md", "invariantes"),
        ("ARMADILHAS.md", "armadilhas"),
        ("AGENTS.md", "instruções para IA"),
    ] {
        let ok = root.join(name).is_file();
        println!("  {} {} ({})", if ok { "✓" } else { "✗" }, name, label);
    }
    Ok(())
}

fn cmd_ui(args: Vec<String>) -> Result<()> {
    let parsed = parse_args(args);
    let root = match parsed.value("root") {
        Some(root) => PathBuf::from(root),
        None => std::env::current_dir().map_err(|e| Error::new(e.to_string()))?,
    };
    let port: u16 = match parsed.value("port") {
        Some(text) => text
            .parse()
            .map_err(|_| Error::new(format!("porta inválida: {}", text)))?,
        None => 4317,
    };
    let no_open = parsed.flag("no-open") || std::env::var_os("WEBUILD_NO_OPEN").is_some();
    server::serve(server::ServerConfig {
        root,
        port,
        open_browser: !no_open,
    })
}

fn cli_lang(parsed: &Parsed) -> webuild_core::lang::Lang {
    if let Some(value) = parsed.value("lang") {
        return webuild_core::lang::Lang::parse(value);
    }
    settings::load().lang()
}

fn cmd_github(args: Vec<String>) -> Result<()> {
    let parsed = parse_args(args);
    let root = resolve_root(&parsed)?;
    let status = forge::status(&root);
    println!("{}", status.render());
    Ok(())
}

fn cmd_publish(args: Vec<String>) -> Result<()> {
    let parsed = parse_args(args);
    let root = resolve_root(&parsed)?;
    let name = parsed
        .value("name")
        .map(|value| value.to_string())
        .or_else(|| {
            root.file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.to_string())
        })
        .unwrap_or_else(|| "meu-app".to_string());
    let result = forge::publish(&root, &name, parsed.flag("private"))?;
    println!(
        "{} repositório: {}",
        if result.created { "Criado" } else { "Atualizado" },
        result.url
    );
    println!("repo: {}", result.repo);
    for warning in &result.warnings {
        println!("aviso: {}", warning);
    }
    println!("\nAgora edite o projeto e rode `webuild propose` para abrir uma proposta.");
    Ok(())
}

fn cmd_propose(args: Vec<String>) -> Result<()> {
    let parsed = parse_args(args);
    let root = resolve_root(&parsed)?;
    println!("rodando o gate antes de propor...");
    let report = webuild_gate::run(
        &root,
        &webuild_gate::GateOptions {
            fast: false,
            ci: false,
            lang: cli_lang(&parsed),
        },
    )?;
    if !report.passed {
        print!("{}", report.to_human());
        return Err(Error::new(
            "o gate não passou; corrija os itens ✗ antes de propor",
        ));
    }
    let title = parsed
        .value("title")
        .unwrap_or("Proposta do webuild")
        .to_string();
    let message = parsed
        .value("message")
        .unwrap_or("Mudança proposta com teste e evidência do gate.");
    let body = forge::proposal_body(message, &report.to_human());
    let result = forge::propose(&root, &title, &body)?;
    println!("PR aberto: {}", result.url);
    if result.auto_merge {
        println!("auto-merge habilitado: entra quando o check `gate` passar");
    }
    for warning in &result.warnings {
        println!("aviso: {}", warning);
    }
    Ok(())
}

fn cmd_prs(args: Vec<String>) -> Result<()> {
    let parsed = parse_args(args);
    let root = resolve_root(&parsed)?;
    let prs = forge::list_prs(&root)?;
    match &prs {
        webuild_core::json::Json::Arr(items) if !items.is_empty() => {
            for item in items {
                let number = item.get("number").and_then(|v| v.as_i64()).unwrap_or(0);
                let title = item.get("title").and_then(|v| v.as_str()).unwrap_or("");
                let url = item.get("url").and_then(|v| v.as_str()).unwrap_or("");
                let state = item.get("state").and_then(|v| v.as_str()).unwrap_or("");
                println!("#{} [{}] {} — {}", number, state, title, url);
            }
        }
        _ => println!("nenhuma proposta aberta"),
    }
    Ok(())
}
