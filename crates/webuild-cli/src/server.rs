//! Servidor HTTP local e API da interface do webuild.
//!
//! Recursos: projetos, gate, engines por API/CLI, salas colaborativas e túnel público
//! temporário (Cloudflare). Acesso externo (via túnel) só enxerga salas e o hub — nunca
//! configurações, chaves, arquivos ou gate do projeto.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use webuild_core::json::{self, Json};
use webuild_core::lang::{tr, Lang};
use webuild_core::manifest::Manifest;
use webuild_core::util::truncate;
use webuild_core::{project, scan, template};

use crate::agent::{self, AgentEvent};
use crate::engine::{self, EngineEvent};
use crate::forge;
use crate::providers;
use crate::rooms::{Room, RoomStore};
use crate::settings::{self, Engine, Settings};
use crate::setup;
use crate::team;
use crate::tunnel::{self, Tunnel};

const INDEX_HTML: &str = include_str!("../ui/index.html");
const STYLE_CSS: &str = include_str!("../ui/style.css");
const APP_JS: &str = include_str!("../ui/app.js");
const I18N_JS: &str = include_str!("../ui/i18n.js");
const ANALYTICS_JS: &str = include_str!("../ui/analytics.js");
const ROOM_HTML: &str = include_str!("../ui/room.html");
const ROOM_JS: &str = include_str!("../ui/room.js");
const HUB_HTML: &str = include_str!("../ui/hub.html");

pub struct ServerConfig {
    pub root: PathBuf,
    pub port: u16,
    pub open_browser: bool,
}

struct AppState {
    root: PathBuf,
    port: u16,
    settings: Mutex<Settings>,
    rooms: Mutex<RoomStore>,
    tunnel: Mutex<Option<Tunnel>>,
    shared_room: Mutex<Option<String>>,
}

pub fn serve(config: ServerConfig) -> webuild_core::Result<()> {
    let root = config
        .root
        .canonicalize()
        .map_err(|e| webuild_core::Error::new(format!("raiz inválida: {}", e)))?;
    if !root.is_dir() {
        return Err(webuild_core::Error::new("a raiz precisa ser uma pasta"));
    }
    let listener = TcpListener::bind(("127.0.0.1", config.port)).map_err(|e| {
        webuild_core::Error::new(format!(
            "não consegui abrir a porta {}: {}. Use `--port 4318`.",
            config.port, e
        ))
    })?;
    let url = format!("http://127.0.0.1:{}", config.port);
    println!("webuild ui no ar: {}", url);
    println!("raiz de projetos: {}", root.display());
    println!("pressione Ctrl+C para parar");

    if config.open_browser {
        open_browser(&url);
    }

    let state = Arc::new(AppState {
        root,
        port: config.port,
        settings: Mutex::new(settings::load()),
        rooms: Mutex::new(RoomStore::load()),
        tunnel: Mutex::new(None),
        shared_room: Mutex::new(None),
    });

    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
                let state = Arc::clone(&state);
                let peer = stream.peer_addr().ok();
                thread::spawn(move || {
                    let _ = handle_connection(stream, &state, peer);
                });
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

struct Request {
    method: String,
    path: String,
    query: HashMap<String, String>,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

impl Request {
    fn json(&self) -> Option<Json> {
        json::parse(&String::from_utf8_lossy(&self.body)).ok()
    }

    fn query(&self, key: &str) -> Option<&str> {
        self.query.get(key).map(|s| s.as_str())
    }
}

fn handle_connection(
    mut stream: TcpStream,
    state: &Arc<AppState>,
    peer: Option<SocketAddr>,
) -> std::io::Result<()> {
    let request = match read_request(&mut stream) {
        Some(request) => request,
        None => return Ok(()),
    };
    let external = is_external(peer, &request);
    if let Err(message) = route(&mut stream, &request, state, external) {
        let body = Json::obj(vec![("error", Json::str(message))]).render();
        send(
            &mut stream,
            400,
            "Bad Request",
            "application/json; charset=utf-8",
            body.as_bytes(),
        );
    }
    Ok(())
}

/// Visitante veio pelo túnel? (IP não local, cabeçalhos de proxy ou Host público.)
fn is_external(peer: Option<SocketAddr>, request: &Request) -> bool {
    let loopback = peer.map(|addr| addr.ip().is_loopback()).unwrap_or(false);
    let proxied = ["cf-connecting-ip", "x-forwarded-for", "x-real-ip", "cf-ray"]
        .iter()
        .any(|name| request.headers.contains_key(*name));
    let host = request
        .headers
        .get("host")
        .map(|value| value.to_lowercase())
        .unwrap_or_default();
    let host_local = host.is_empty()
        || host.starts_with("127.0.0.1")
        || host.starts_with("localhost")
        || host.starts_with("[::1]");
    !loopback || proxied || !host_local
}

fn is_public_route(method: &str, path: &str) -> bool {
    match (method, path) {
        ("GET", "/") | ("GET", "/hub") | ("GET", "/style.css") | ("GET", "/room.js")
        | ("GET", "/i18n.js") | ("GET", "/analytics.js") | ("GET", "/favicon.ico") | ("GET", "/api/hub") => true,
        ("GET", p) if p.starts_with("/room/") => true,
        ("GET", p) if p.starts_with("/api/room/") => true,
        ("POST", p) if p.starts_with("/api/room/") && p.ends_with("/messages") => true,
        _ => false,
    }
}

fn route(
    stream: &mut TcpStream,
    req: &Request,
    state: &Arc<AppState>,
    external: bool,
) -> Result<(), String> {
    if external && !is_public_route(&req.method, &req.path) {
        let body = Json::obj(vec![(
            "error",
            Json::str("acesso externo restrito à sala e ao hub"),
        )])
        .render();
        send(
            stream,
            403,
            "Forbidden",
            "application/json; charset=utf-8",
            body.as_bytes(),
        );
        return Ok(());
    }

    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") => {
            send_asset(stream, if external { HUB_HTML } else { INDEX_HTML }, "text/html");
            Ok(())
        }
        ("GET", "/hub") => {
            send_asset(stream, HUB_HTML, "text/html");
            Ok(())
        }
        ("GET", "/room.js") => {
            send_asset(stream, ROOM_JS, "application/javascript");
            Ok(())
        }
        ("GET", "/style.css") => {
            send_asset(stream, STYLE_CSS, "text/css");
            Ok(())
        }
        ("GET", "/app.js") => {
            send_asset(stream, APP_JS, "application/javascript");
            Ok(())
        }
        ("GET", "/i18n.js") => {
            send_asset(stream, I18N_JS, "application/javascript");
            Ok(())
        }
        ("GET", "/analytics.js") => {
            send_asset(stream, ANALYTICS_JS, "application/javascript");
            Ok(())
        }
        ("GET", "/favicon.ico") => {
            send(stream, 204, "No Content", "image/x-icon", b"");
            Ok(())
        }
        ("GET", "/api/health") => {
            let body = Json::obj(vec![
                ("ok", Json::Bool(true)),
                ("name", Json::str("webuild")),
                ("version", Json::str(webuild_core::VERSION)),
                ("root", Json::str(path_str(&state.root))),
            ]);
            respond_json(stream, 200, &body)
        }
        ("GET", "/api/projects") => api_projects(stream, req, state),
        ("POST", "/api/projects") => api_create_project(stream, req, state),
        ("GET", "/api/project") => api_project(stream, req, state),
        ("GET", "/api/file") => api_file(stream, req, state),
        ("POST", "/api/gate") => api_gate(stream, req, state),
        ("GET", "/api/agents") => api_agents(stream),
        ("GET", "/api/team") => api_team(stream),
        ("GET", "/api/github") => api_github_status(stream, state),
        ("POST", "/api/github/publish") => api_github_publish(stream, req, state),
        ("POST", "/api/github/propose") => api_github_propose(stream, req, state),
        ("GET", "/api/github/prs") => api_github_prs(stream, req, state),
        ("POST", "/api/prompt") => api_prompt(stream, req, state),
        ("POST", "/api/agent") => api_agent(stream, req, state),
        ("GET", "/api/settings") => api_settings_get(stream, state),
        ("POST", "/api/settings") => api_settings_post(stream, req, state),
        ("GET", "/api/setup") => api_setup(stream, req, state),
        ("POST", "/api/engines/test") => api_engine_test(stream, req, state),
        ("POST", "/api/chat") => api_chat(stream, req, state),
        ("GET", "/api/share") => api_share_status(stream, state),
        ("POST", "/api/share/start") => api_share_start(stream, req, state),
        ("POST", "/api/share/stop") => api_share_stop(stream, state),
        ("GET", "/api/rooms") => api_rooms(stream, state),
        ("POST", "/api/rooms") => api_room_create(stream, req, state),
        ("GET", "/api/hub") => api_hub(stream, state),
        ("GET", p) if p.starts_with("/room/") => {
            send_asset(stream, ROOM_HTML, "text/html");
            Ok(())
        }
        _ => api_room_dynamic(stream, req, state, external),
    }
}

// ---------------------------------------------------------------------------
// Projetos e gate
// ---------------------------------------------------------------------------

fn api_projects(stream: &mut TcpStream, req: &Request, state: &Arc<AppState>) -> Result<(), String> {
    let root = match req.query("root") {
        Some(path) if !path.trim().is_empty() => {
            let canonical = PathBuf::from(path)
                .canonicalize()
                .map_err(|e| format!("raiz inválida: {}", e))?;
            if !canonical.starts_with(&state.root) {
                return Err("raiz fora da pasta de projetos".to_string());
            }
            canonical
        }
        _ => state.root.clone(),
    };
    let entries = project::find_projects(&root, 200);
    let projects: Vec<Json> = entries.iter().map(|entry| entry.to_json()).collect();
    let body = Json::obj(vec![
        ("root", Json::str(path_str(&root))),
        ("projects", Json::Arr(projects)),
    ]);
    respond_json(stream, 200, &body)
}

fn api_create_project(
    stream: &mut TcpStream,
    req: &Request,
    state: &Arc<AppState>,
) -> Result<(), String> {
    let body = req.json().ok_or_else(|| "corpo JSON inválido".to_string())?;
    let name = body
        .get("name")
        .and_then(|value| value.as_str())
        .unwrap_or("meu-app")
        .trim()
        .to_string();
    if name.is_empty() {
        return Err("informe o nome do app".to_string());
    }
    let summary = body
        .get("summary")
        .and_then(|value| value.as_str())
        .unwrap_or("Um app criado com webuild.")
        .trim()
        .to_string();
    let root = match body.get("root").and_then(|value| value.as_str()) {
        Some(path) if !path.trim().is_empty() => PathBuf::from(path),
        _ => state.root.clone(),
    };
    let root = root
        .canonicalize()
        .map_err(|e| format!("pasta inválida: {}", e))?;
    if !root.starts_with(&state.root) {
        return Err("pasta fora da raiz de projetos".to_string());
    }
    let folder = folder_name(&name);
    let target = root.join(&folder);
    if target.exists() {
        return Err(format!(
            "já existe uma pasta `{}` nesse local. Escolha outro nome.",
            folder
        ));
    }
    std::fs::create_dir_all(&target).map_err(|e| format!("não consegui criar a pasta: {}", e))?;
    let created = template::scaffold(&target, &name, &summary, "AGPL-3.0-only")
        .map_err(|e| format!("não consegui gerar o projeto: {}", e.message))?;
    let git_warning = match project::init_git(&target) {
        Ok(_) => None,
        Err(e) => Some(e.message),
    };
    let body = Json::obj(vec![
        ("ok", Json::Bool(true)),
        ("path", Json::str(path_str(&target))),
        ("folder", Json::str(folder)),
        ("created", Json::num(created.len() as f64)),
        (
            "git_warning",
            match git_warning {
                Some(w) => Json::str(w),
                None => Json::Null,
            },
        ),
    ]);
    respond_json(stream, 200, &body)
}

fn api_project(stream: &mut TcpStream, req: &Request, state: &Arc<AppState>) -> Result<(), String> {
    let path = req
        .query("path")
        .ok_or_else(|| "parâmetro `path` obrigatório".to_string())?;
    let root = resolve_project(state, path)?;
    let manifest = Manifest::load(&root).map_err(|e| e.message)?;
    let index = scan::index(&root, &manifest).ok();

    let spec_ids: Vec<Json> = index
        .as_ref()
        .map(|i| i.ids.keys().cloned().map(Json::Str).collect())
        .unwrap_or_default();
    let tests: Vec<Json> = index
        .as_ref()
        .map(|i| {
            i.tests
                .iter()
                .map(|t| {
                    Json::obj(vec![
                        ("file", Json::str(t.file.clone())),
                        ("refs", Json::Arr(t.refs.iter().cloned().map(Json::Str).collect())),
                    ])
                })
                .collect()
        })
        .unwrap_or_default();
    let files: Vec<Json> = scan::list_project_files(&root)
        .into_iter()
        .map(Json::Str)
        .collect();

    let body = Json::obj(vec![
        ("name", Json::str(manifest.project.name.clone())),
        ("path", Json::str(path_str(&root))),
        ("root", Json::str(path_str(&state.root))),
        ("summary", Json::str(manifest.project.summary.clone())),
        ("license", Json::str(manifest.project.license.clone())),
        ("visibility", Json::str(manifest.project.visibility.clone())),
        (
            "kit",
            match &manifest.kit {
                Some(kit) => Json::str(kit.name.clone()),
                None => Json::Null,
            },
        ),
        (
            "matrix",
            Json::Arr(manifest.gate.matrix.iter().cloned().map(Json::Str).collect()),
        ),
        (
            "gate",
            Json::obj(vec![
                ("profile", Json::str(manifest.gate.profile.clone())),
                ("test", Json::str(manifest.gate.test_default.clone())),
                ("red_proof", Json::Bool(manifest.gate.red_proof)),
                ("require_spec_ids", Json::Bool(manifest.gate.require_spec_ids)),
                (
                    "manual",
                    Json::Arr(manifest.gate.manual.iter().cloned().map(Json::Str).collect()),
                ),
            ]),
        ),
        ("spec_ids", Json::Arr(spec_ids)),
        ("tests", Json::Arr(tests)),
        ("files", Json::Arr(files)),
        (
            "docs",
            Json::obj(vec![
                ("como_funciona", Json::Bool(root.join("COMO-FUNCIONA.md").is_file())),
                ("invariantes", Json::Bool(root.join("INVARIANTES.md").is_file())),
                ("armadilhas", Json::Bool(root.join("ARMADILHAS.md").is_file())),
                ("agents", Json::Bool(root.join("AGENTS.md").is_file())),
            ]),
        ),
    ]);
    respond_json(stream, 200, &body)
}

fn api_file(stream: &mut TcpStream, req: &Request, state: &Arc<AppState>) -> Result<(), String> {
    let project_path = req
        .query("path")
        .ok_or_else(|| "parâmetro `path` obrigatório".to_string())?;
    let file = req
        .query("file")
        .ok_or_else(|| "parâmetro `file` obrigatório".to_string())?;
    let root = resolve_project(state, project_path)?;
    let full = project::safe_join(&root, file).map_err(|e| e.message)?;
    let canonical = full
        .canonicalize()
        .map_err(|_| format!("arquivo não encontrado: {}", file))?;
    if !canonical.starts_with(&root) {
        return Err("arquivo fora do projeto".to_string());
    }
    let content = project::read_text(&canonical, 1_000_000).map_err(|e| e.message)?;
    let body = Json::obj(vec![
        ("file", Json::str(file.to_string())),
        ("content", Json::str(content.clone())),
        ("size", Json::num(content.len() as f64)),
    ]);
    respond_json(stream, 200, &body)
}

fn api_gate(stream: &mut TcpStream, req: &Request, state: &Arc<AppState>) -> Result<(), String> {
    let body = req.json().ok_or_else(|| "corpo JSON inválido".to_string())?;
    let path = body
        .get("path")
        .and_then(|value| value.as_str())
        .ok_or_else(|| "informe o `path` do projeto".to_string())?;
    let fast = body
        .get("fast")
        .and_then(|value| value.as_bool())
        .unwrap_or(false);
    let root = resolve_project(state, path)?;
    let lang = request_lang(state, req, Some(&body));
    let report = webuild_gate::run(
        &root,
        &webuild_gate::GateOptions {
            fast,
            ci: false,
            lang,
        },
    )
    .map_err(|e| e.message)?;
    respond_json(stream, 200, &report.to_json())
}

// ---------------------------------------------------------------------------
// Agentes e engines
// ---------------------------------------------------------------------------

fn api_agents(stream: &mut TcpStream) -> Result<(), String> {
    let agents = agent::detect();
    let first = agents.first().map(|a| a.command.clone());
    let body = Json::obj(vec![
        (
            "agents",
            Json::Arr(agents.iter().map(|a| a.to_json()).collect()),
        ),
        (
            "suggested",
            match first {
                Some(command) => Json::str(command),
                None => Json::Null,
            },
        ),
    ]);
    respond_json(stream, 200, &body)
}

fn api_team(stream: &mut TcpStream) -> Result<(), String> {
    let body = Json::obj(vec![
        ("specialists", team::roster_json()),
        ("default", Json::str("maestro")),
    ]);
    respond_json(stream, 200, &body)
}

fn api_github_status(stream: &mut TcpStream, state: &Arc<AppState>) -> Result<(), String> {
    respond_json(stream, 200, &forge::status(&state.root))
}

fn api_github_publish(
    stream: &mut TcpStream,
    req: &Request,
    state: &Arc<AppState>,
) -> Result<(), String> {
    let body = req.json().ok_or_else(|| "corpo JSON inválido".to_string())?;
    let name = body
        .get("name")
        .and_then(|value| value.as_str())
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .or_else(|| {
            state
                .root
                .file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.to_string())
        })
        .unwrap_or_else(|| "meu-app".to_string());
    let private = body
        .get("visibility")
        .and_then(|value| value.as_str())
        .map(|value| value == "private")
        .unwrap_or(false);
    match forge::publish(&state.root, &name, private) {
        Ok(result) => {
            let warnings: Vec<Json> = result
                .warnings
                .iter()
                .cloned()
                .map(Json::Str)
                .collect();
            let body = Json::obj(vec![
                ("ok", Json::Bool(true)),
                ("url", Json::str(result.url)),
                ("repo", Json::str(result.repo)),
                ("created", Json::Bool(result.created)),
                ("warnings", Json::Arr(warnings)),
            ]);
            respond_json(stream, 200, &body)
        }
        Err(error) => {
            let body = Json::obj(vec![
                ("ok", Json::Bool(false)),
                ("error", Json::str(error.message)),
            ]);
            respond_json(stream, 200, &body)
        }
    }
}

fn api_github_propose(
    stream: &mut TcpStream,
    req: &Request,
    state: &Arc<AppState>,
) -> Result<(), String> {
    let body = req.json().ok_or_else(|| "corpo JSON inválido".to_string())?;
    let path = body
        .get("path")
        .and_then(|value| value.as_str())
        .ok_or_else(|| "informe o `path` do projeto".to_string())?;
    let root = resolve_project(state, path)?;
    let title = body
        .get("title")
        .and_then(|value| value.as_str())
        .unwrap_or("Proposta do webuild")
        .trim()
        .to_string();
    let message = body
        .get("message")
        .and_then(|value| value.as_str())
        .unwrap_or("Mudança proposta com teste e evidência do gate.")
        .trim()
        .to_string();

    let report = webuild_gate::run(
        &root,
        &webuild_gate::GateOptions {
            fast: false,
            ci: false,
            lang: request_lang(state, req, Some(&body)),
        },
    )
    .map_err(|e| e.message)?;
    if !report.passed {
        let body = Json::obj(vec![
            ("ok", Json::Bool(false)),
            ("gate", report.to_json()),
            (
                "error",
                Json::str("o gate não passou; corrija antes de propor".to_string()),
            ),
        ]);
        return respond_json(stream, 200, &body);
    }

    let body_text = forge::proposal_body(&message, &report.to_human());
    match forge::propose(&root, &title, &body_text) {
        Ok(result) => {
            let warnings: Vec<Json> = result
                .warnings
                .iter()
                .cloned()
                .map(Json::Str)
                .collect();
            let body = Json::obj(vec![
                ("ok", Json::Bool(true)),
                ("url", Json::str(result.url)),
                (
                    "number",
                    match result.number {
                        Some(number) => Json::num(number as f64),
                        None => Json::Null,
                    },
                ),
                ("auto_merge", Json::Bool(result.auto_merge)),
                ("warnings", Json::Arr(warnings)),
            ]);
            respond_json(stream, 200, &body)
        }
        Err(error) => {
            let body = Json::obj(vec![
                ("ok", Json::Bool(false)),
                ("error", Json::str(error.message)),
            ]);
            respond_json(stream, 200, &body)
        }
    }
}

fn api_github_prs(
    stream: &mut TcpStream,
    req: &Request,
    state: &Arc<AppState>,
) -> Result<(), String> {
    let path = req
        .query("path")
        .ok_or_else(|| "parâmetro `path` obrigatório".to_string())?;
    let root = resolve_project(state, path)?;
    match forge::list_prs(&root) {
        Ok(prs) => respond_json(
            stream,
            200,
            &Json::obj(vec![("prs", prs), ("ok", Json::Bool(true))]),
        ),
        Err(error) => {
            let body = Json::obj(vec![
                ("ok", Json::Bool(false)),
                ("error", Json::str(error.message)),
            ]);
            respond_json(stream, 200, &body)
        }
    }
}

fn api_settings_get(stream: &mut TcpStream, state: &Arc<AppState>) -> Result<(), String> {
    let settings = state.settings.lock().map_err(|_| "estado travado")?;
    respond_json(stream, 200, &settings.to_public_json())
}

fn api_setup(stream: &mut TcpStream, req: &Request, state: &Arc<AppState>) -> Result<(), String> {
    let settings = state.settings.lock().map_err(|_| "estado travado")?;
    let lang = request_lang(state, req, None);
    respond_json(stream, 200, &setup::diagnostics(&settings, lang))
}

fn api_engine_test(
    stream: &mut TcpStream,
    req: &Request,
    state: &Arc<AppState>,
) -> Result<(), String> {
    let body = req.json().ok_or_else(|| "corpo JSON inválido".to_string())?;
    let id = body
        .get("id")
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if id.is_empty() {
        return Err("informe o `id` do motor".to_string());
    }
    let mut engine = {
        let settings = state.settings.lock().map_err(|_| "estado travado")?;
        settings
            .get(&id)
            .cloned()
            .ok_or_else(|| format!("motor desconhecido: {}", id))?
    };
    if let Some(value) = body.get("base_url").and_then(|value| value.as_str()) {
        if !value.trim().is_empty() {
            engine.base_url = value.trim().to_string();
        }
    }
    if let Some(value) = body.get("model").and_then(|value| value.as_str()) {
        if !value.trim().is_empty() {
            engine.model = value.trim().to_string();
        }
    }
    if let Some(value) = body.get("command").and_then(|value| value.as_str()) {
        if !value.trim().is_empty() {
            engine.command = value.trim().to_string();
        }
    }
    if let Some(value) = body.get("api_key").and_then(|value| value.as_str()) {
        if !value.trim().is_empty() {
            engine.api_key = value.trim().to_string();
        }
    }
    match providers::ping(&engine) {
        Ok((message, latency_ms)) => {
            let body = Json::obj(vec![
                ("ok", Json::Bool(true)),
                ("message", Json::str(message)),
                ("latency_ms", Json::Num(latency_ms as f64)),
            ]);
            respond_json(stream, 200, &body)
        }
        Err(error) => {
            let body = Json::obj(vec![
                ("ok", Json::Bool(false)),
                ("message", Json::str(error.message)),
            ]);
            respond_json(stream, 200, &body)
        }
    }
}

fn api_settings_post(
    stream: &mut TcpStream,
    req: &Request,
    state: &Arc<AppState>,
) -> Result<(), String> {
    let body = req.json().ok_or_else(|| "corpo JSON inválido".to_string())?;
    let mut settings = state.settings.lock().map_err(|_| "estado travado")?;
    settings.apply_update(&body).map_err(|e| e.message)?;
    settings::save(&settings).map_err(|e| e.message)?;
    respond_json(stream, 200, &settings.to_public_json())
}

fn specialist_id(body: &Json) -> String {
    body.get("specialist")
        .and_then(|value| value.as_str())
        .unwrap_or("maestro")
        .trim()
        .to_lowercase()
}

fn fun_flag(body: &Json) -> bool {
    body.get("fun").and_then(|value| value.as_bool()).unwrap_or(true)
}

fn user_name(body: &Json) -> Option<String> {
    body.get("user_name")
        .and_then(|value| value.as_str())
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
}

/// Idioma pedido no corpo/query; cai para a preferência salva nas configurações.
fn request_lang(state: &Arc<AppState>, req: &Request, body: Option<&Json>) -> Lang {
    if let Some(body) = body {
        if let Some(value) = body.get("lang").and_then(|value| value.as_str()) {
            return Lang::parse(value);
        }
    }
    if let Some(value) = req.query("lang") {
        return Lang::parse(value);
    }
    state
        .settings
        .lock()
        .map(|settings| settings.lang())
        .unwrap_or(Lang::PtBr)
}

fn api_prompt(stream: &mut TcpStream, req: &Request, state: &Arc<AppState>) -> Result<(), String> {
    let body = req.json().ok_or_else(|| "corpo JSON inválido".to_string())?;
    let path = body
        .get("path")
        .and_then(|value| value.as_str())
        .ok_or_else(|| "informe o `path` do projeto".to_string())?;
    let message = body
        .get("message")
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let specialist = specialist_id(&body);
    let fun = fun_flag(&body);
    let user_name = user_name(&body);
    let lang = request_lang(state, req, Some(&body));
    let root = resolve_project(state, path)?;
    let prompt = build_prompt(
        &root,
        &message,
        "",
        &specialist,
        fun,
        user_name.as_deref(),
        lang,
    );
    let body = Json::obj(vec![
        ("prompt", Json::str(prompt)),
        ("manual", Json::Bool(true)),
    ]);
    respond_json(stream, 200, &body)
}

/// Agente CLI (Claude Code, Codex, ...), streaming de linhas.
fn api_agent(stream: &mut TcpStream, req: &Request, state: &Arc<AppState>) -> Result<(), String> {
    let body = req.json().ok_or_else(|| "corpo JSON inválido".to_string())?;
    let path = body
        .get("path")
        .and_then(|value| value.as_str())
        .ok_or_else(|| "informe o `path` do projeto".to_string())?;
    let message = body
        .get("message")
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if message.is_empty() {
        return Err("escreva o que você quer construir".to_string());
    }
    let command = body
        .get("command")
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let command = if command.is_empty() {
        agent::detect()
            .first()
            .map(|a| a.command.clone())
            .ok_or_else(|| {
                "nenhum agente CLI configurado. Vá em Configurações e informe o comando (ex.: claude -p \"{prompt}\")."
                    .to_string()
            })?
    } else {
        command
    };
    let room_id = body
        .get("room_id")
        .and_then(|value| value.as_str())
        .map(|s| s.to_string());
    let specialist = specialist_id(&body);
    let fun = fun_flag(&body);
    let user_name = user_name(&body);
    let lang = request_lang(state, req, Some(&body));
    let root = resolve_project(state, path)?;
    let room_context = room_id
        .as_ref()
        .map(|id| room_transcript(state, id))
        .unwrap_or_default();
    let prompt = build_prompt(
        &root,
        &message,
        &room_context,
        &specialist,
        fun,
        user_name.as_deref(),
        lang,
    );

    if let Some(id) = room_id.as_deref() {
        if let Ok(mut rooms) = state.rooms.lock() {
            rooms.add_message(id, "Anfitrião", &message, "host");
        }
    }

    let rx = agent::run(&command, &prompt, &root);
    let mapped = map_agent_events(rx);
    stream_sse(stream, mapped, None);
    Ok(())
}

fn map_agent_events(rx: Receiver<AgentEvent>) -> Receiver<Json> {
    let (tx, mapped) = channel::<Json>();
    thread::spawn(move || {
        for event in rx {
            let _ = tx.send(event.to_json());
        }
    });
    mapped
}

/// Engine por API (DeepSeek/OpenRouter/Anthropic), streaming de eventos do agente.
fn api_chat(stream: &mut TcpStream, req: &Request, state: &Arc<AppState>) -> Result<(), String> {
    let body = req.json().ok_or_else(|| "corpo JSON inválido".to_string())?;
    let path = body
        .get("path")
        .and_then(|value| value.as_str())
        .ok_or_else(|| "informe o `path` do projeto".to_string())?;
    let message = body
        .get("message")
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if message.is_empty() {
        return Err("escreva o que você quer construir".to_string());
    }
    let room_id = body
        .get("room_id")
        .and_then(|value| value.as_str())
        .map(|s| s.to_string());
    let specialist = specialist_id(&body);
    let fun = fun_flag(&body);
    let user_name = user_name(&body);
    let lang = request_lang(state, req, Some(&body));
    let specialist_name = team::get(&specialist)
        .map(|s| s.name.to_string())
        .unwrap_or_else(|| "Maestro".to_string());
    let root = resolve_project(state, path)?;
    let engine_config: Engine = {
        let settings_guard = state.settings.lock().map_err(|_| "estado travado")?;
        let engine = settings_guard
            .active_engine()
            .cloned()
            .ok_or_else(|| "nenhum engine configurado".to_string())?;
        if !engine.is_api() {
            return Err(format!(
                "o engine ativo `{}` é de CLI; use o caminho de agente CLI",
                engine.label
            ));
        }
        if !engine.has_key() {
            return Err(format!(
                "configure a chave do engine `{}` em Configurações",
                engine.label
            ));
        }
        engine
    };

    let room_context = room_id
        .as_ref()
        .map(|id| room_transcript(state, id))
        .unwrap_or_default();
    let prompt = if room_context.trim().is_empty() {
        message.clone()
    } else {
        format!(
            "{}\n\nMensagens da sala colaborativa até agora (use como contexto):\n{}",
            message, room_context
        )
    };

    if let Some(id) = room_id.as_deref() {
        if let Ok(mut rooms) = state.rooms.lock() {
            rooms.add_message(id, "Anfitrião", &message, "host");
        }
    }

    let (tx, rx) = channel::<Json>();
    let project = root.clone();
    let state = Arc::clone(state);
    let room_for_thread = room_id.clone();
    let options = engine::RunOptions {
        specialist_id: specialist.clone(),
        fun,
        user_name: user_name.clone(),
        lang,
    };
    let room_author = format!("Agente · {}", specialist_name);
    thread::spawn(move || {
        let event_tx = tx.clone();
        let mut emit = |event: EngineEvent| {
            let _ = event_tx.send(event.to_json());
        };
        let result = engine::run(&project, &engine_config, &prompt, &options, &mut emit);
        match result {
            Ok(summary) => {
                if let Some(id) = room_for_thread.as_deref() {
                    if let Ok(mut rooms) = state.rooms.lock() {
                        let text = if summary.trim().is_empty() {
                            "agente concluiu a tarefa".to_string()
                        } else {
                            truncate(summary.trim(), 4000)
                        };
                        rooms.add_message(id, &room_author, &text, "agent");
                    }
                }
                let _ = tx.send(Json::obj(vec![
                    ("type", Json::str("done")),
                    ("summary", Json::str(summary)),
                ]));
            }
            Err(e) => {
                let _ = tx.send(Json::obj(vec![
                    ("type", Json::str("error")),
                    ("message", Json::str(e.message)),
                ]));
            }
        }
    });

    stream_sse(stream, rx, Some(Json::obj(vec![("type", Json::str("end"))])));
    Ok(())
}

fn room_transcript(state: &Arc<AppState>, room_id: &str) -> String {
    let rooms = match state.rooms.lock() {
        Ok(rooms) => rooms,
        Err(_) => return String::new(),
    };
    let room = match rooms.get(room_id) {
        Some(room) => room,
        None => return String::new(),
    };
    room.messages
        .iter()
        .rev()
        .take(20)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .map(|message| format!("[{}] {}: {}", message.kind, message.author, message.text))
        .collect::<Vec<_>>()
        .join("\n")
}

// ---------------------------------------------------------------------------
// Compartilhamento (sala + túnel Cloudflare)
// ---------------------------------------------------------------------------

fn api_share_status(stream: &mut TcpStream, state: &Arc<AppState>) -> Result<(), String> {
    let tunnel_guard = state.tunnel.lock().map_err(|_| "estado travado")?;
    let room_id = state
        .shared_room
        .lock()
        .map_err(|_| "estado travado")?
        .clone();
    let room = room_id
        .as_deref()
        .and_then(|id| state.rooms.lock().ok().and_then(|rooms| rooms.get(id).cloned()));
    let (active, url, started_ms) = match tunnel_guard.as_ref() {
        Some(tunnel) => (true, Some(tunnel.url.clone()), Some(tunnel.started_ms)),
        None => (false, None, None),
    };
    let body = Json::obj(vec![
        ("active", Json::Bool(active)),
        (
            "tunnel_url",
            match &url {
                Some(url) => Json::str(url.clone()),
                None => Json::Null,
            },
        ),
        (
            "started_ms",
            match started_ms {
                Some(value) => Json::num(value as f64),
                None => Json::Null,
            },
        ),
        (
            "room_id",
            match &room_id {
                Some(id) => Json::str(id.clone()),
                None => Json::Null,
            },
        ),
        (
            "room_url",
            match (&url, &room_id) {
                (Some(url), Some(id)) => Json::str(format!("{}/room/{}", url, id)),
                _ => Json::Null,
            },
        ),
        (
            "room",
            match &room {
                Some(room) => room.to_public_json(),
                None => Json::Null,
            },
        ),
        (
            "cloudflared",
            Json::Bool(tunnel::find_cloudflared().is_some()),
        ),
    ]);
    respond_json(stream, 200, &body)
}

fn api_share_start(stream: &mut TcpStream, req: &Request, state: &Arc<AppState>) -> Result<(), String> {
    let body = req.json().ok_or_else(|| "corpo JSON inválido".to_string())?;
    let path = body
        .get("path")
        .and_then(|value| value.as_str())
        .ok_or_else(|| "informe o `path` do projeto".to_string())?;
    let title = body
        .get("title")
        .and_then(|value| value.as_str())
        .unwrap_or("Sala de colaboração")
        .trim()
        .to_string();
    let root = resolve_project(state, path)?;
    let manifest = Manifest::load(&root).map_err(|e| e.message)?;

    let room = {
        let mut rooms = state.rooms.lock().map_err(|_| "estado travado")?;
        rooms.create(
            path_str(&root),
            manifest.project.name.clone(),
            manifest.project.summary.clone(),
            if title.is_empty() {
                format!("Live build de {}", manifest.project.name)
            } else {
                title
            },
        )
    };

    let mut tunnel_guard = state.tunnel.lock().map_err(|_| "estado travado")?;
    let tunnel_url = match tunnel_guard.as_ref() {
        Some(tunnel) => tunnel.url.clone(),
        None => match tunnel::start(state.port, Duration::from_secs(60)) {
            Ok(tunnel) => {
                let url = tunnel.url.clone();
                *tunnel_guard = Some(tunnel);
                url
            }
            Err(e) => {
                if let Ok(mut rooms) = state.rooms.lock() {
                    rooms.remove(&room.id);
                }
                return Err(e.message);
            }
        },
    };

    *state.shared_room.lock().map_err(|_| "estado travado")? = Some(room.id.clone());
    let room_url = format!("{}/room/{}", tunnel_url, room.id);
    let body = Json::obj(vec![
        ("ok", Json::Bool(true)),
        ("room_id", Json::str(room.id.clone())),
        ("tunnel_url", Json::str(tunnel_url)),
        ("room_url", Json::str(room_url)),
        ("room", room.to_public_json()),
    ]);
    respond_json(stream, 200, &body)
}

fn api_share_stop(stream: &mut TcpStream, state: &Arc<AppState>) -> Result<(), String> {
    let tunnel = state.tunnel.lock().map_err(|_| "estado travado")?.take();
    if let Some(tunnel) = tunnel {
        tunnel.stop();
    }
    *state.shared_room.lock().map_err(|_| "estado travado")? = None;
    let body = Json::obj(vec![("ok", Json::Bool(true)), ("active", Json::Bool(false))]);
    respond_json(stream, 200, &body)
}

// ---------------------------------------------------------------------------
// Salas (hub colaborativo)
// ---------------------------------------------------------------------------

fn api_rooms(stream: &mut TcpStream, state: &Arc<AppState>) -> Result<(), String> {
    let rooms = state.rooms.lock().map_err(|_| "estado travado")?;
    let items: Vec<Json> = rooms
        .rooms
        .iter()
        .rev()
        .map(|room| {
            let mut json = room.to_public_json();
            if let Json::Obj(pairs) = &mut json {
                pairs.push((
                    "project_path".to_string(),
                    Json::str(room.project_path.clone()),
                ));
            }
            json
        })
        .collect();
    respond_json(stream, 200, &Json::obj(vec![("rooms", Json::Arr(items))]))
}

fn api_room_create(stream: &mut TcpStream, req: &Request, state: &Arc<AppState>) -> Result<(), String> {
    let body = req.json().ok_or_else(|| "corpo JSON inválido".to_string())?;
    let path = body
        .get("path")
        .and_then(|value| value.as_str())
        .ok_or_else(|| "informe o `path` do projeto".to_string())?;
    let title = body
        .get("title")
        .and_then(|value| value.as_str())
        .unwrap_or("Sala de colaboração")
        .trim()
        .to_string();
    let root = resolve_project(state, path)?;
    let manifest = Manifest::load(&root).map_err(|e| e.message)?;
    let room = {
        let mut rooms = state.rooms.lock().map_err(|_| "estado travado")?;
        rooms.create(
            path_str(&root),
            manifest.project.name.clone(),
            manifest.project.summary.clone(),
            title,
        )
    };
    respond_json(stream, 200, &room.to_public_json())
}

fn api_hub(stream: &mut TcpStream, state: &Arc<AppState>) -> Result<(), String> {
    let rooms = state.rooms.lock().map_err(|_| "estado travado")?;
    let items: Vec<Json> = rooms
        .rooms
        .iter()
        .rev()
        .map(|room| room.to_public_json())
        .collect();
    respond_json(
        stream,
        200,
        &Json::obj(vec![
            ("name", Json::str("webuild hub")),
            ("rooms", Json::Arr(items)),
        ]),
    )
}

fn api_room_dynamic(
    stream: &mut TcpStream,
    req: &Request,
    state: &Arc<AppState>,
    external: bool,
) -> Result<(), String> {
    let path = req.path.as_str();
    let rest = match path.strip_prefix("/api/room/") {
        Some(rest) => rest,
        None => {
            send(
                stream,
                404,
                "Not Found",
                "application/json; charset=utf-8",
                b"{\"error\":\"rota nao encontrada\"}",
            );
            return Ok(());
        }
    };
    let (room_id, action) = match rest.split_once('/') {
        Some((id, action)) => (id, action),
        None => (rest, ""),
    };

    match (req.method.as_str(), action) {
        ("GET", "") => {
            let snapshot = {
                let rooms = state.rooms.lock().map_err(|_| "estado travado")?;
                match rooms.get(room_id) {
                    Some(room) => room_snapshot(room),
                    None => return Err("sala não encontrada".to_string()),
                }
            };
            respond_json(stream, 200, &snapshot)
        }
        ("POST", "messages") => {
            let body = req.json().ok_or_else(|| "corpo JSON inválido".to_string())?;
            let text = body
                .get("text")
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let author = body
                .get("author")
                .and_then(|value| value.as_str())
                .unwrap_or("Convidado")
                .to_string();
            let kind = if external { "guest" } else { "host" };
            let message = {
                let mut rooms = state.rooms.lock().map_err(|_| "estado travado")?;
                rooms
                    .add_message(room_id, &author, &text, kind)
                    .ok_or_else(|| "mensagem vazia".to_string())?
            };
            respond_json(stream, 200, &message.to_json())
        }
        ("POST", "gate") => {
            if external {
                return Err("somente o anfitrião pode rodar o gate".to_string());
            }
            let snapshot = {
                let rooms = state.rooms.lock().map_err(|_| "estado travado")?;
                match rooms.get(room_id) {
                    Some(room) => room.project_path.clone(),
                    None => return Err("sala não encontrada".to_string()),
                }
            };
            let project_path = PathBuf::from(&snapshot);
            let lang = state
                .settings
                .lock()
                .map(|settings| settings.lang())
                .unwrap_or(Lang::PtBr);
            let report = webuild_gate::run(
                &project_path,
                &webuild_gate::GateOptions {
                    fast: false,
                    ci: false,
                    lang,
                },
            )
            .map_err(|e| e.message)?;
            let summary = truncate(&report.to_human(), 4000);
            if let Ok(mut rooms) = state.rooms.lock() {
                rooms.set_gate(room_id, report.passed, summary.clone());
                let text = if report.passed {
                    tr(
                        lang,
                        "Gate passou: pronto para propor.",
                        "Gate passed: ready to propose.",
                        "Gate aprobado: listo para proponer.",
                    )
                } else {
                    tr(
                        lang,
                        "Gate NÃO passou ainda. Veja os detalhes no painel do anfitrião.",
                        "Gate did NOT pass yet. See details in the host panel.",
                        "El gate AÚN no pasó. Mira los detalles en el panel del anfitrión.",
                    )
                };
                rooms.add_message(room_id, "webuild", text, "system");
            }
            respond_json(stream, 200, &report.to_json())
        }
        _ => {
            send(
                stream,
                404,
                "Not Found",
                "application/json; charset=utf-8",
                b"{\"error\":\"acao de sala nao encontrada\"}",
            );
            Ok(())
        }
    }
}

fn room_snapshot(room: &Room) -> Json {
    let project_path = PathBuf::from(&room.project_path);
    let manifest = Manifest::load(&project_path).ok();
    let spec_ids: Vec<Json> = manifest
        .as_ref()
        .and_then(|m| scan::index(&project_path, m).ok())
        .map(|index| index.ids.keys().cloned().map(Json::Str).collect())
        .unwrap_or_default();
    Json::obj(vec![
        ("room", room.to_public_json()),
        (
            "project",
            Json::obj(vec![
                (
                    "name",
                    Json::str(
                        manifest
                            .as_ref()
                            .map(|m| m.project.name.clone())
                            .unwrap_or_else(|| room.project_name.clone()),
                    ),
                ),
                (
                    "summary",
                    Json::str(
                        manifest
                            .as_ref()
                            .map(|m| m.project.summary.clone())
                            .unwrap_or_else(|| room.project_summary.clone()),
                    ),
                ),
                ("spec_ids", Json::Arr(spec_ids)),
            ]),
        ),
        (
            "gate",
            Json::obj(vec![
                (
                    "passed",
                    match room.gate_passed {
                        Some(passed) => Json::Bool(passed),
                        None => Json::Null,
                    },
                ),
                ("summary", Json::str(room.gate_summary.clone())),
            ]),
        ),
        (
            "messages",
            Json::Arr(room.messages.iter().map(|m| m.to_json()).collect()),
        ),
    ])
}

// ---------------------------------------------------------------------------
// Prompt e utilidades
// ---------------------------------------------------------------------------

fn build_prompt(
    root: &Path,
    message: &str,
    room_context: &str,
    specialist_id: &str,
    fun: bool,
    user_name: Option<&str>,
    lang: Lang,
) -> String {
    let manifest = Manifest::load(root).ok();
    let name = manifest
        .as_ref()
        .map(|m| m.project.name.clone())
        .unwrap_or_else(|| "projeto".to_string());
    let summary = manifest
        .as_ref()
        .map(|m| m.project.summary.clone())
        .unwrap_or_default();
    let test_cmd = manifest
        .as_ref()
        .map(|m| m.gate.test_default.clone())
        .unwrap_or_else(|| "cargo test".to_string());
    let spec_dir = manifest
        .as_ref()
        .map(|m| m.gate.spec.clone())
        .unwrap_or_else(|| "spec".to_string());
    let index = manifest.as_ref().and_then(|m| scan::index(root, m).ok());
    let specs = index
        .as_ref()
        .map(|i| i.ids.keys().take(40).cloned().collect::<Vec<_>>().join(", "))
        .unwrap_or_default();
    let tests = index
        .as_ref()
        .map(|i| {
            i.tests
                .iter()
                .take(20)
                .map(|t| t.file.clone())
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();

    let message = if message.trim().is_empty() {
        "Entenda o projeto e proponha a próxima melhoria, com teste."
    } else {
        message
    };
    let room_block = if room_context.trim().is_empty() {
        String::new()
    } else {
        format!("\nConversa da sala colaborativa (contexto):\n{}\n", room_context)
    };

    let mut out = format!(
        "Você é o agente construtor do webuild.\n\n\
Projeto: {name} — {summary}\nPasta: {path}\nObjetivo do usuário: {message}\n{room_block}\n\
Contexto:\n\
- IDs de spec: {specs}\n\
- Arquivos de teste: {tests}\n\
- Comando de teste: {test_cmd}\n\n\
Como trabalhar (método webuild):\n\
1. Leia COMO-FUNCIONA.md, INVARIANTES.md e a spec relevante em {spec_dir}/.\n\
2. Identifique o ID de spec do comportamento (ex.: FC-001).\n\
3. Escreva um teste novo citando `// @spec: FC-001` que reproduza o que você quer e FALHE agora.\n\
4. Rode os testes e confirme que o teste novo falha.\n\
5. Implemente o mínimo para passar, sem quebrar os testes existentes.\n\
6. Rode os testes de novo e depois `webuild gate`.\n\
7. Responda SEMPRE em {language}: o que mudou, IDs citados e resultado do gate.\n\n\
Regras:\n\
- Diff pequeno (até 400 linhas).\n\
- Não desabilite nem remova testes.\n\
- Não edite a spec sem explicar por quê.\n\
- Se criar um comportamento novo, crie um ID novo no formato FC-00X.\n",
        name = name,
        summary = summary,
        path = path_str(root),
        message = message,
        room_block = room_block,
        specs = if specs.is_empty() { "(nenhum ainda)".to_string() } else { specs },
        tests = if tests.is_empty() { "(nenhum ainda)".to_string() } else { tests },
        test_cmd = test_cmd,
        spec_dir = spec_dir,
        language = lang.native_name(),
    );

    let specialist = team::get(specialist_id).unwrap_or_else(team::default_specialist);
    out.push('\n');
    out.push_str(&team::persona_block(specialist, fun, user_name));
    if specialist.can_delegate {
        out.push_str(
            "\nVocê está em um agente CLI: a ferramenta `ask_specialist` não existe aqui. \
             Se precisar de outra área, resolva você mesmo ou sugira ao usuário trocar de especialista.\n",
        );
    }
    out
}

fn resolve_project(state: &Arc<AppState>, path: &str) -> Result<PathBuf, String> {
    let canonical = PathBuf::from(path)
        .canonicalize()
        .map_err(|e| format!("projeto não encontrado: {}", e))?;
    if !canonical.starts_with(&state.root) {
        return Err("projeto fora da raiz de projetos".to_string());
    }
    if !canonical.join("webuild.toml").is_file() {
        return Err("a pasta não é um projeto webuild (sem webuild.toml)".to_string());
    }
    Ok(canonical)
}

fn folder_name(name: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            last_dash = false;
        } else if c == ' ' || c == '-' || c == '_' {
            if !last_dash && !out.is_empty() {
                out.push('-');
                last_dash = true;
            }
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() {
        "app".to_string()
    } else {
        out
    }
}

fn path_str(path: &Path) -> String {
    webuild_core::util::display_path(path)
}

// ---------------------------------------------------------------------------
// HTTP: envio, leitura e assets
// ---------------------------------------------------------------------------

fn send_asset(stream: &mut TcpStream, content: &str, content_type: &str) {
    send(
        stream,
        200,
        "OK",
        &format!("{}; charset=utf-8", content_type),
        content.as_bytes(),
    );
}

fn respond_json(stream: &mut TcpStream, status: u16, body: &Json) -> Result<(), String> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        _ => "OK",
    };
    send(
        stream,
        status,
        reason,
        "application/json; charset=utf-8",
        body.render().as_bytes(),
    );
    Ok(())
}

fn send(stream: &mut TcpStream, status: u16, reason: &str, content_type: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
        status,
        reason,
        content_type,
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn stream_sse(stream: &mut TcpStream, rx: Receiver<Json>, final_event: Option<Json>) {
    let header = "HTTP/1.1 200 OK\r\n\
Content-Type: text/event-stream; charset=utf-8\r\n\
Cache-Control: no-cache\r\n\
Connection: keep-alive\r\n\
X-Accel-Buffering: no\r\n\
Access-Control-Allow-Origin: *\r\n\r\n";
    if stream.write_all(header.as_bytes()).is_err() {
        return;
    }
    let _ = stream.flush();
    for event in rx {
        let payload = format!("data: {}\n\n", event.render());
        if stream.write_all(payload.as_bytes()).is_err() {
            break;
        }
        let _ = stream.flush();
    }
    if let Some(event) = final_event {
        let payload = format!("data: {}\n\n", event.render());
        let _ = stream.write_all(payload.as_bytes());
    }
    let _ = stream.flush();
}

fn read_request(stream: &mut TcpStream) -> Option<Request> {
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];
    let header_end;
    loop {
        let n = stream.read(&mut buf).ok()?;
        if n == 0 {
            return None;
        }
        raw.extend_from_slice(&buf[..n]);
        if let Some(pos) = find_subslice(&raw, b"\r\n\r\n") {
            header_end = pos + 4;
            break;
        }
        if raw.len() > 256 * 1024 {
            return None;
        }
    }

    let head = String::from_utf8_lossy(&raw[..header_end - 4]).to_string();
    let mut lines = head.split("\r\n");
    let request_line = lines.next()?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_string();
    let target = parts.next()?.to_string();
    let (path, query_text) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target, String::new()),
    };

    let mut headers: HashMap<String, String> = HashMap::new();
    for line in lines {
        if let Some((key, value)) = line.split_once(':') {
            headers.insert(key.trim().to_lowercase(), value.trim().to_string());
        }
    }
    let content_length: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);

    let mut body = raw[header_end..].to_vec();
    while body.len() < content_length {
        let n = stream.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&buf[..n]);
        if body.len() > 8 * 1024 * 1024 {
            break;
        }
    }
    body.truncate(content_length);

    Some(Request {
        method,
        path,
        query: parse_query(&query_text),
        headers,
        body,
    })
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn parse_query(text: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for pair in text.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (key, value) = match pair.split_once('=') {
            Some((k, v)) => (k, v),
            None => (pair, ""),
        };
        out.insert(percent_decode(key), percent_decode(value));
    }
    out
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let hex = &text[i + 1..i + 3];
                if let Ok(value) = u8::from_str_radix(hex, 16) {
                    out.push(value);
                    i += 3;
                    continue;
                }
                out.push(bytes[i]);
                i += 1;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

fn open_browser(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}
