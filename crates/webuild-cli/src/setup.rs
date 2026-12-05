//! Diagnóstico do ambiente para o assistente de configuração de IA.
//!
//! Detecta ferramentas instaladas, runtime do app, chaves em variáveis de ambiente
//! e motores prontos — para o webuild ajudar o usuário a configurar as IAs no PC.

use std::path::PathBuf;

use webuild_core::json::Json;
use webuild_core::lang::{tr, Lang};

use crate::agent::KNOWN_AGENTS;
use crate::settings::Settings;
use crate::tunnel;

pub fn diagnostics(settings: &Settings, lang: Lang) -> Json {
    let mut checks: Vec<Json> = Vec::new();

    let webview2 = webview2_installed();
    checks.push(check(
        "webview2",
        tr(
            lang,
            "App desktop (WebView2)",
            "Desktop app (WebView2)",
            "App de escritorio (WebView2)",
        ),
        webview2,
        if webview2 {
            tr(
                lang,
                "Runtime encontrado — a janela do app funciona.",
                "Runtime found — the app window works.",
                "Runtime encontrado — la ventana de la app funciona.",
            )
        } else {
            tr(
                lang,
                "Runtime não encontrado. O app desktop precisa dele.",
                "Runtime not found. The desktop app needs it.",
                "Runtime no encontrado. La app de escritorio lo necesita.",
            )
        },
        "https://developer.microsoft.com/microsoft-edge/webview2/",
    ));

    let git = find_in_path(if cfg!(windows) { "git.exe" } else { "git" }).is_some();
    checks.push(check(
        "git",
        "Git",
        git,
        if git {
            tr(
                lang,
                "Git encontrado — a prova do vermelho funciona.",
                "Git found — red-proof works.",
                "Git encontrado — la prueba del rojo funciona.",
            )
        } else {
            tr(
                lang,
                "Sem Git, o gate não consegue comparar com a versão anterior.",
                "Without Git, the gate cannot compare with the previous version.",
                "Sin Git, el gate no puede comparar con la versión anterior.",
            )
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
            tr(
                lang,
                "curl encontrado — os motores por API funcionam.",
                "curl found — API engines work.",
                "curl encontrado — los motores por API funcionan.",
            )
        } else {
            tr(
                lang,
                "Sem curl não dá para chamar as APIs de IA.",
                "Without curl, API engines cannot be called.",
                "Sin curl no se pueden llamar las APIs de IA.",
            )
        },
        tr(
            lang,
            "Atualize o Windows 10/11 (o curl já vem no sistema).",
            "Update Windows 10/11 (curl ships with the system).",
            "Actualiza Windows 10/11 (curl ya viene con el sistema).",
        ),
    );

    let node = find_in_path(if cfg!(windows) { "node.exe" } else { "node" }).is_some();
    check_push(
        &mut checks,
        "node",
        "Node.js",
        node,
        if node {
            tr(
                lang,
                "Node encontrado — útil para agentes CLI via npm.",
                "Node found — useful for CLI agents via npm.",
                "Node encontrado — útil para agentes CLI vía npm.",
            )
        } else {
            tr(
                lang,
                "Opcional: necessário para instalar Claude Code/Codex via npm.",
                "Optional: needed to install Claude Code/Codex via npm.",
                "Opcional: necesario para instalar Claude Code/Codex vía npm.",
            )
        },
        "https://nodejs.org/",
    );

    let cloudflared = tunnel::find_cloudflared().is_some();
    check_push(
        &mut checks,
        "cloudflared",
        tr(
            lang,
            "Link público (cloudflared)",
            "Public link (cloudflared)",
            "Enlace público (cloudflared)",
        ),
        cloudflared,
        if cloudflared {
            tr(
                lang,
                "cloudflared encontrado — compartilhar com link público funciona.",
                "cloudflared found — public link sharing works.",
                "cloudflared encontrado — compartir con enlace público funciona.",
            )
        } else {
            tr(
                lang,
                "Opcional: só é preciso para gerar link público temporário.",
                "Optional: only needed for a temporary public link.",
                "Opcional: solo se necesita para un enlace público temporal.",
            )
        },
        tr(
            lang,
            "winget install Cloudflare.cloudflared (ou baixe no site da Cloudflare).",
            "winget install Cloudflare.cloudflared (or download from Cloudflare).",
            "winget install Cloudflare.cloudflared (o descarga en el sitio de Cloudflare).",
        ),
    );

    let agents: Vec<String> = KNOWN_AGENTS
        .iter()
        .filter(|(name, _)| find_in_path(name).is_some())
        .map(|(name, _)| (*name).to_string())
        .collect();
    check_push(
        &mut checks,
        "agents",
        tr(lang, "Agentes CLI", "CLI agents", "Agentes CLI"),
        !agents.is_empty(),
        if agents.is_empty() {
            tr(
                lang,
                "Nenhum agente CLI detectado. Você pode usar motores por API (DeepSeek, OpenRouter, Claude).",
                "No CLI agent detected. You can use API engines (DeepSeek, OpenRouter, Claude).",
                "Ningún agente CLI detectado. Puedes usar motores por API (DeepSeek, OpenRouter, Claude).",
            )
        } else {
            "%LIST%"
        },
        tr(
            lang,
            "Claude Code: npm install -g @anthropic-ai/claude-code · Codex: npm install -g @openai/codex",
            "Claude Code: npm install -g @anthropic-ai/claude-code · Codex: npm install -g @openai/codex",
            "Claude Code: npm install -g @anthropic-ai/claude-code · Codex: npm install -g @openai/codex",
        ),
    );
    if !agents.is_empty() {
        // Substitui o placeholder na última checagem.
        if let Some(Json::Obj(pairs)) = checks.last_mut() {
            if let Some((_, Json::Str(detail))) = pairs.iter_mut().find(|(k, _)| k == "detail") {
                *detail = truncate_detail(
                    tr(
                        lang,
                        "Detectado(s): %LIST%.",
                        "Detected: %LIST%.",
                        "Detectado(s): %LIST%.",
                    ),
                    &agents.join(", "),
                );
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
        tr(
            lang,
            "Configure um motor de IA para começar: use uma chave de API ou escolha um agente CLI.",
            "Configure an AI engine to start: use an API key or pick a CLI agent.",
            "Configura un motor de IA para empezar: usa una clave de API o elige un agente CLI.",
        )
    } else {
        tr(
            lang,
            "Tudo pronto. Escolha um motor e comece a construir.",
            "Everything ready. Pick an engine and start building.",
            "Todo listo. Elige un motor y empieza a construir.",
        )
    };

    Json::obj(vec![
        ("name", Json::str("webuild")),
        ("version", Json::str(webuild_core::VERSION)),
        ("os", Json::str(std::env::consts::OS)),
        ("lang", Json::str(lang.code())),
        ("webview2", Json::Bool(webview2)),
        ("checks", Json::Arr(checks)),
        ("agents", Json::Arr(agents.into_iter().map(Json::Str).collect())),
        ("env_keys", env_keys),
        ("ready_engines", Json::Arr(ready)),
        ("next", Json::str(next)),
        ("settings", settings.to_public_json()),
    ])
}

fn truncate_detail(template: &str, list: &str) -> String {
    template.replace("%LIST%", list)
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
