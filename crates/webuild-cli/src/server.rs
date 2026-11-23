//! Servidor HTTP local e API da interface do webuild.
//!
//! Feito à mão (sem dependências) para manter o build simples e rápido:
//! rotas JSON + streaming de agente por SSE + assets embutidos.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use webuild_core::json::{self, Json};
use webuild_core::manifest::Manifest;
use webuild_core::{project, scan, template};

use crate::agent::{self, AgentEvent};

const INDEX_HTML: &str = include_str!("../ui/index.html");
const STYLE_CSS: &str = include_str!("../ui/style.css");
const APP_JS: &str = include_str!("../ui/app.js");

pub struct ServerConfig {
    pub root: PathBuf,
    pub port: u16,
    pub open_browser: bool,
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

    let shared = Arc::new(ServerConfig {
        root,
        port: config.port,
        open_browser: false,
    });

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let cfg = Arc::clone(&shared);
                thread::spawn(move || {
                    let _ = handle_connection(stream, &cfg);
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

fn handle_connection(mut stream: TcpStream, cfg: &ServerConfig) -> std::io::Result<()> {
    let request = match read_request(&mut stream) {
        Some(r) => r,
        None => return Ok(()),
    };
    if let Err(message) = route(&mut stream, &request, cfg) {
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

fn route(stream: &mut TcpStream, req: &Request, cfg: &ServerConfig) -> Result<(), String> {
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") => {
            send(
                stream,
                200,
                "OK",
                "text/html; charset=utf-8",
                INDEX_HTML.as_bytes(),
            );
            Ok(())
        }
        ("GET", "/style.css") => {
            send(
                stream,
                200,
                "OK",
                "text/css; charset=utf-8",
                STYLE_CSS.as_bytes(),
            );
            Ok(())
        }
        ("GET", "/app.js") => {
            send(
                stream,
                200,
                "OK",
                "application/javascript; charset=utf-8",
                APP_JS.as_bytes(),
            );
            Ok(())
        }
        ("GET", "/api/health") => {
            let body = Json::obj(vec![
                ("ok", Json::Bool(true)),
                ("name", Json::str("webuild")),
                ("version", Json::str(webuild_core::VERSION)),
                ("root", Json::str(path_str(&cfg.root))),
            ]);
            respond_json(stream, 200, &body)
        }
        ("GET", "/api/projects") => api_projects(stream, req, cfg),
        ("POST", "/api/projects") => api_create_project(stream, req, cfg),
        ("GET", "/api/project") => api_project(stream, req, cfg),
        ("GET", "/api/file") => api_file(stream, req, cfg),
        ("POST", "/api/gate") => api_gate(stream, req, cfg),
        ("GET", "/api/agents") => api_agents(stream),
        ("POST", "/api/prompt") => api_prompt(stream, req, cfg),
        ("POST", "/api/agent") => api_agent(stream, req, cfg),
        _ => {
            send(
                stream,
                404,
                "Not Found",
                "application/json; charset=utf-8",
                b"{\"error\":\"rota nao encontrada\"}",
            );
            Ok(())
        }
    }
}

fn api_projects(stream: &mut TcpStream, req: &Request, cfg: &ServerConfig) -> Result<(), String> {
    let root = match req.query("root") {
        Some(path) if !path.trim().is_empty() => {
            let canonical = PathBuf::from(path)
                .canonicalize()
                .map_err(|e| format!("raiz inválida: {}", e))?;
            if !canonical.starts_with(&cfg.root) {
                return Err("raiz fora da pasta de projetos".to_string());
            }
            canonical
        }
        _ => cfg.root.clone(),
    };
    let entries = project::find_projects(&root, 200);
    let projects: Vec<Json> = entries.iter().map(|e| e.to_json()).collect();
    let body = Json::obj(vec![
        ("root", Json::str(path_str(&root))),
        ("projects", Json::Arr(projects)),
    ]);
    respond_json(stream, 200, &body)
}

fn api_create_project(
    stream: &mut TcpStream,
    req: &Request,
    cfg: &ServerConfig,
) -> Result<(), String> {
    let body = req.json().ok_or_else(|| "corpo JSON inválido".to_string())?;
    let name = body
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("meu-app")
        .trim()
        .to_string();
    if name.is_empty() {
        return Err("informe o nome do app".to_string());
    }
    let summary = body
        .get("summary")
        .and_then(|v| v.as_str())
        .unwrap_or("Um app criado com webuild.")
        .trim()
        .to_string();
    let root = match body.get("root").and_then(|v| v.as_str()) {
        Some(path) if !path.trim().is_empty() => PathBuf::from(path),
        _ => cfg.root.clone(),
    };
    let root = root
        .canonicalize()
        .map_err(|e| format!("pasta inválida: {}", e))?;
    if !root.starts_with(&cfg.root) {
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
    let created = template::scaffold(&target, &name, &summary, "MIT")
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

fn api_project(stream: &mut TcpStream, req: &Request, cfg: &ServerConfig) -> Result<(), String> {
    let path = req
        .query("path")
        .ok_or_else(|| "parâmetro `path` obrigatório".to_string())?;
    let root = resolve_project(cfg, path)?;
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
        ("root", Json::str(path_str(&cfg.root))),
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

fn api_file(stream: &mut TcpStream, req: &Request, cfg: &ServerConfig) -> Result<(), String> {
    let project_path = req
        .query("path")
        .ok_or_else(|| "parâmetro `path` obrigatório".to_string())?;
    let file = req
        .query("file")
        .ok_or_else(|| "parâmetro `file` obrigatório".to_string())?;
    let root = resolve_project(cfg, project_path)?;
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

fn api_gate(stream: &mut TcpStream, req: &Request, cfg: &ServerConfig) -> Result<(), String> {
    let body = req.json().ok_or_else(|| "corpo JSON inválido".to_string())?;
    let path = body
        .get("path")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "informe o `path` do projeto".to_string())?;
    let fast = body
        .get("fast")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let root = resolve_project(cfg, path)?;
    let report = webuild_gate::run(&root, &webuild_gate::GateOptions { fast })
        .map_err(|e| e.message)?;
    let json = report.to_json();
    let rendered = json.render();
    send(
        stream,
        200,
        "OK",
        "application/json; charset=utf-8",
        rendered.as_bytes(),
    );
    Ok(())
}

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
                Some(cmd) => Json::str(cmd),
                None => Json::Null,
            },
        ),
    ]);
    respond_json(stream, 200, &body)
}

fn api_prompt(stream: &mut TcpStream, req: &Request, cfg: &ServerConfig) -> Result<(), String> {
    let body = req.json().ok_or_else(|| "corpo JSON inválido".to_string())?;
    let path = body
        .get("path")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "informe o `path` do projeto".to_string())?;
    let message = body
        .get("message")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let root = resolve_project(cfg, path)?;
    let prompt = build_prompt(&root, &message);
    let body = Json::obj(vec![
        ("prompt", Json::str(prompt)),
        ("manual", Json::Bool(true)),
    ]);
    respond_json(stream, 200, &body)
}

fn api_agent(stream: &mut TcpStream, req: &Request, cfg: &ServerConfig) -> Result<(), String> {
    let body = req.json().ok_or_else(|| "corpo JSON inválido".to_string())?;
    let path = body
        .get("path")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "informe o `path` do projeto".to_string())?;
    let message = body
        .get("message")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if message.is_empty() {
        return Err("escreva o que você quer construir".to_string());
    }
    let command = body
        .get("command")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let command = if command.is_empty() {
        agent::detect()
            .first()
            .map(|a| a.command.clone())
            .ok_or_else(|| {
                "nenhum agente configurado. Vá em Configurações e informe o comando (ex.: claude -p \"{prompt}\")."
                    .to_string()
            })?
    } else {
        command
    };
    let root = resolve_project(cfg, path)?;
    let prompt = build_prompt(&root, &message);
    let rx = agent::run(&command, &prompt, &root);
    stream_sse(stream, rx);
    Ok(())
}

fn build_prompt(root: &Path, message: &str) -> String {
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

    format!(
        "Você é o agente construtor do webuild.\n\n\
Projeto: {name} — {summary}\nPasta: {path}\nObjetivo do usuário: {message}\n\n\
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
7. Responda em português: o que mudou, IDs citados e resultado do gate.\n\n\
Regras:\n\
- Diff pequeno (até 400 linhas).\n\
- Não desabilite nem remova testes.\n\
- Não edite a spec sem explicar por quê.\n\
- Se criar um comportamento novo, crie um ID novo no formato FC-00X.\n",
        name = name,
        summary = summary,
        path = path_str(root),
        message = message,
        specs = if specs.is_empty() { "(nenhum ainda)".to_string() } else { specs },
        tests = if tests.is_empty() { "(nenhum ainda)".to_string() } else { tests },
        test_cmd = test_cmd,
        spec_dir = spec_dir,
    )
}

fn stream_sse(stream: &mut TcpStream, rx: std::sync::mpsc::Receiver<AgentEvent>) {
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
        let data = event.to_json().render();
        let payload = format!("data: {}\n\n", data);
        if stream.write_all(payload.as_bytes()).is_err() {
            break;
        }
        let _ = stream.flush();
    }
    let _ = stream.write_all(b"data: {\"type\":\"end\"}\n\n");
    let _ = stream.flush();
}

fn resolve_project(cfg: &ServerConfig, path: &str) -> Result<PathBuf, String> {
    let canonical = PathBuf::from(path)
        .canonicalize()
        .map_err(|e| format!("projeto não encontrado: {}", e))?;
    if !canonical.starts_with(&cfg.root) {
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

fn respond_json(stream: &mut TcpStream, status: u16, body: &Json) -> Result<(), String> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        409 => "Conflict",
        _ => "OK",
    };
    let rendered = body.render();
    send(
        stream,
        status,
        reason,
        "application/json; charset=utf-8",
        rendered.as_bytes(),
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
