//! Diagnóstico do ambiente para o assistente de configuração de IA.
//!
//! Detecta ferramentas instaladas, runtime do app, chaves em variáveis de ambiente
//! e motores prontos — para o webuild ajudar o usuário a configurar as IAs no PC.

use std::path::PathBuf;

use webuild_core::json::Json;

use crate::agent::KNOWN_AGENTS;
use crate::settings::Settings;
use crate::tunnel;

pub fn diagnostics(settings: &Settings) -> Json {
    let mut checks: Vec<Json> = Vec::new();

    let webview2 = webview2_installed();
    checks.push(check(
        "webview2",
        "App desktop (WebView2)",
        webview2,
        if webview2 {
            "Runtime encontrado — a janela do app funciona."
        } else {
            "Runtime não encontrado. O app desktop precisa dele."
        },
        "https://developer.microsoft.com/microsoft-edge/webview2/",
    ));

    let git = find_in_path(if cfg!(windows) { "git.exe" } else { "git" }).is_some();
    checks.push(check(
        "git",
        "Git",
        git,
        if git {
            "Git encontrado — a prova do vermelho funciona."
        } else {
            "Sem Git, o gate não consegue comparar com a versão anterior."
        },
        "https://git-scm.com/downloads",
    ));

    let curl = find_in_path(if cfg!(windows) { "curl.exe" } else { "curl" }).is_some();
    check_push(
        &mut checks,
        "curl",
        "curl",
        curl,
        if curl {
            "curl encontrado — os motores por API funcionam."
        } else {
            "Sem curl não dá para chamar as APIs de IA."
        },
        "Atualize o Windows 10/11 (o curl já vem no sistema).",
    );

    let node = find_in_path(if cfg!(windows) { "node.exe" } else { "node" }).is_some();
    check_push(
        &mut checks,
        "node",
        "Node.js",
        node,
        if node {
            "Node encontrado — útil para agentes CLI via npm."
        } else {
            "Opcional: necessário para instalar Claude Code/Codex via npm."
        },
        "https://nodejs.org/",
    );

    let cloudflared = tunnel::find_cloudflared().is_some();
    check_push(
        &mut checks,
        "cloudflared",
        "Link público (cloudflared)",
        cloudflared,
        if cloudflared {
            "cloudflared encontrado — compartilhar com link público funciona."
        } else {
            "Opcional: só é preciso para gerar link público temporário."
        },
        "winget install Cloudflare.cloudflared (ou baixe no site da Cloudflare).",
    );

    let agents: Vec<String> = KNOWN_AGENTS
        .iter()
        .filter(|(name, _)| find_in_path(name).is_some())
        .map(|(name, _)| (*name).to_string())
        .collect();
    check_push(
        &mut checks,
        "agents",
        "Agentes CLI",
        !agents.is_empty(),
        if agents.is_empty() {
            "Nenhum agente CLI detectado. Você pode usar motores por API (DeepSeek, OpenRouter, Claude)."
        } else {
            "Detectado(s): %LIST%."
        },
        "Claude Code: npm install -g @anthropic-ai/claude-code · Codex: npm install -g @openai/codex",
    );
    if !agents.is_empty() {
        // Substitui o placeholder na última checagem.
        if let Some(Json::Obj(pairs)) = checks.last_mut() {
            if let Some((_, Json::Str(detail))) = pairs.iter_mut().find(|(k, _)| k == "detail") {
                *detail = detail.replace("%LIST%", &agents.join(", "));
            }
        }
    }

    let env = |name: &str| std::env::var_os(name).is_some();
    let env_keys = Json::obj(vec![
        ("deepseek", Json::Bool(env("DEEPSEEK_API_KEY"))),
        ("openrouter", Json::Bool(env("OPENROUTER_API_KEY"))),
        ("anthropic", Json::Bool(env("ANTHROPIC_API_KEY"))),
        ("openai", Json::Bool(env("OPENAI_API_KEY"))),
    ]);

    let ready: Vec<Json> = settings
        .engines
        .iter()
        .filter(|engine| engine.is_ready())
        .map(|engine| Json::str(engine.id.clone()))
        .collect();

    let next = if ready.is_empty() {
        "Configure um motor de IA para começar: use uma chave de API ou escolha um agente CLI."
    } else {
        "Tudo pronto. Escolha um motor e comece a construir."
    };

    Json::obj(vec![
        ("name", Json::str("webuild")),
        ("version", Json::str(webuild_core::VERSION)),
        ("os", Json::str(std::env::consts::OS)),
        ("webview2", Json::Bool(webview2)),
        ("checks", Json::Arr(checks)),
        ("agents", Json::Arr(agents.into_iter().map(Json::Str).collect())),
        ("env_keys", env_keys),
        ("ready_engines", Json::Arr(ready)),
        ("next", Json::str(next)),
        ("settings", settings.to_public_json()),
    ])
}

fn check(id: &str, label: &str, ok: bool, detail: &str, hint: &str) -> Json {
    Json::obj(vec![
        ("id", Json::str(id)),
        ("label", Json::str(label)),
        ("ok", Json::Bool(ok)),
        ("detail", Json::str(detail)),
        ("hint", Json::str(hint)),
    ])
}

fn check_push(
    checks: &mut Vec<Json>,
    id: &str,
    label: &str,
    ok: bool,
    detail: &str,
    hint: &str,
) {
    checks.push(check(id, label, ok, detail, hint));
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    let exact = if cfg!(windows) && !name.ends_with(".exe") {
        format!("{}.exe", name)
    } else {
        name.to_string()
    };
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            let candidate = dir.join(&exact);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn webview2_installed() -> bool {
    if !cfg!(windows) {
        return false;
    }
    let mut bases: Vec<PathBuf> = Vec::new();
    if let Ok(program_files) = std::env::var("ProgramFiles(x86)") {
        bases.push(PathBuf::from(program_files));
    }
    if let Ok(program_files) = std::env::var("ProgramFiles") {
        bases.push(PathBuf::from(program_files));
    }
    bases
        .iter()
        .any(|base| base.join("Microsoft").join("EdgeWebView").join("Application").is_dir())
}
