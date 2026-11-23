//! Motor de construção por API: loop de ferramentas sobre o projeto.
//!
//! Funciona com OpenAI-compatível (DeepSeek, OpenRouter, ...) e Anthropic.
//! Ferramentas: listar arquivos, ler, escrever e rodar o gate.

use std::path::Path;

use webuild_core::json::Json;
use webuild_core::util::truncate;
use webuild_core::{project as core_project, scan, Result};

use crate::providers::{self, ToolCall};
use crate::settings::Engine;

const MAX_STEPS: usize = 16;

#[derive(Debug, Clone)]
pub enum EngineEvent {
    Status(String),
    Assistant(String),
    Tool {
        name: String,
        detail: String,
        ok: bool,
    },
    Gate {
        passed: bool,
        summary: String,
    },
    Error(String),
}

impl EngineEvent {
    pub fn to_json(&self) -> Json {
        match self {
            EngineEvent::Status(text) => Json::obj(vec![
                ("type", Json::str("status")),
                ("text", Json::str(text.clone())),
            ]),
            EngineEvent::Assistant(text) => Json::obj(vec![
                ("type", Json::str("assistant")),
                ("text", Json::str(text.clone())),
            ]),
            EngineEvent::Tool { name, detail, ok } => Json::obj(vec![
                ("type", Json::str("tool")),
                ("name", Json::str(name.clone())),
                ("detail", Json::str(detail.clone())),
                ("ok", Json::Bool(*ok)),
            ]),
            EngineEvent::Gate { passed, summary } => Json::obj(vec![
                ("type", Json::str("gate")),
                ("passed", Json::Bool(*passed)),
                ("summary", Json::str(summary.clone())),
            ]),
            EngineEvent::Error(message) => Json::obj(vec![
                ("type", Json::str("error")),
                ("message", Json::str(message.clone())),
            ]),
        }
    }
}

pub fn run(
    project: &Path,
    engine: &Engine,
    prompt: &str,
    emit: &mut dyn FnMut(EngineEvent),
) -> Result<String> {
    let system = build_system(project, engine);
    match engine.kind.as_str() {
        "openai" => run_openai(project, engine, &system, prompt, emit),
        "anthropic" => run_anthropic(project, engine, &system, prompt, emit),
        other => Err(webuild_core::Error::new(format!(
            "engine `{}` não é de API (tipo {})",
            engine.label, other
        ))),
    }
}

fn run_openai(
    project: &Path,
    engine: &Engine,
    system: &str,
    prompt: &str,
    emit: &mut dyn FnMut(EngineEvent),
) -> Result<String> {
    let mut messages: Vec<Json> = vec![
        Json::obj(vec![
            ("role", Json::str("system")),
            ("content", Json::str(system)),
        ]),
        Json::obj(vec![
            ("role", Json::str("user")),
            ("content", Json::str(prompt)),
        ]),
    ];

    for step in 0..MAX_STEPS {
        emit(EngineEvent::Status(format!(
            "passo {}/{} · chamando {}",
            step + 1,
            MAX_STEPS,
            engine.model
        )));

        let request = Json::obj(vec![
            ("model", Json::str(engine.model.clone())),
            ("messages", Json::Arr(messages.clone())),
            ("tools", providers::openai_tools()),
            ("tool_choice", Json::str("auto")),
            ("temperature", Json::Num(0.2)),
        ]);

        let response = match providers::call(engine, &request) {
            Ok(response) => response,
            Err(e) => {
                emit(EngineEvent::Error(e.message.clone()));
                return Err(e);
            }
        };

        let (text, calls, assistant) = match providers::parse_openai(&response) {
            Ok(parsed) => parsed,
            Err(e) => {
                emit(EngineEvent::Error(e.message.clone()));
                return Err(e);
            }
        };

        if !text.trim().is_empty() {
            emit(EngineEvent::Assistant(text.clone()));
        }
        messages.push(assistant);

        if calls.is_empty() {
            return Ok(text);
        }

        for call in calls {
            let (ok, output) = execute_tool(project, &call, emit);
            messages.push(Json::obj(vec![
                ("role", Json::str("tool")),
                ("tool_call_id", Json::str(call.id.clone())),
                ("content", Json::str(output)),
            ]));
            if !ok {
                // Erro de ferramenta volta para o modelo decidir; não aborta.
            }
        }
    }

    emit(EngineEvent::Error(format!(
        "limite de {} passos atingido; o agente não concluiu",
        MAX_STEPS
    )));
    Ok("(limite de passos atingido)".to_string())
}

fn run_anthropic(
    project: &Path,
    engine: &Engine,
    system: &str,
    prompt: &str,
    emit: &mut dyn FnMut(EngineEvent),
) -> Result<String> {
    let mut messages: Vec<Json> = vec![Json::obj(vec![
        ("role", Json::str("user")),
        (
            "content",
            Json::Arr(vec![Json::obj(vec![
                ("type", Json::str("text")),
                ("text", Json::str(prompt)),
            ])]),
        ),
    ])];

    for step in 0..MAX_STEPS {
        emit(EngineEvent::Status(format!(
            "passo {}/{} · chamando {}",
            step + 1,
            MAX_STEPS,
            engine.model
        )));

        let request = Json::obj(vec![
            ("model", Json::str(engine.model.clone())),
            ("max_tokens", Json::Num(4096.0)),
            ("system", Json::str(system)),
            ("messages", Json::Arr(messages.clone())),
            ("tools", providers::anthropic_tools()),
            ("temperature", Json::Num(0.2)),
        ]);

        let response = match providers::call(engine, &request) {
            Ok(response) => response,
            Err(e) => {
                emit(EngineEvent::Error(e.message.clone()));
                return Err(e);
            }
        };

        let (text, calls, blocks, stop) = match providers::parse_anthropic(&response) {
            Ok(parsed) => parsed,
            Err(e) => {
                emit(EngineEvent::Error(e.message.clone()));
                return Err(e);
            }
        };

        if !text.trim().is_empty() {
            emit(EngineEvent::Assistant(text.clone()));
        }
        messages.push(Json::obj(vec![
            ("role", Json::str("assistant")),
            ("content", blocks),
        ]));

        if calls.is_empty() {
            if stop != "tool_use" {
                return Ok(text);
            }
            return Ok(text);
        }

        let mut results: Vec<Json> = Vec::new();
        for call in calls {
            let (_ok, output) = execute_tool(project, &call, emit);
            results.push(Json::obj(vec![
                ("type", Json::str("tool_result")),
                ("tool_use_id", Json::str(call.id.clone())),
                ("content", Json::str(output)),
            ]));
        }
        messages.push(Json::obj(vec![
            ("role", Json::str("user")),
            ("content", Json::Arr(results)),
        ]));
    }

    emit(EngineEvent::Error(format!(
        "limite de {} passos atingido; o agente não concluiu",
        MAX_STEPS
    )));
    Ok("(limite de passos atingido)".to_string())
}

fn execute_tool(project: &Path, call: &ToolCall, emit: &mut dyn FnMut(EngineEvent)) -> (bool, String) {
    let args = webuild_core::json::parse(&call.arguments).unwrap_or(Json::Obj(vec![]));
    match call.name.as_str() {
        "list_files" => {
            let files = scan::list_project_files(project);
            let list = files
                .iter()
                .take(400)
                .cloned()
                .collect::<Vec<String>>()
                .join("\n");
            emit(EngineEvent::Tool {
                name: "list_files".to_string(),
                detail: format!("{} arquivo(s)", files.len()),
                ok: true,
            });
            (true, list)
        }
        "read_file" => {
            let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
            match read_project_file(project, path) {
                Ok(content) => {
                    emit(EngineEvent::Tool {
                        name: "read_file".to_string(),
                        detail: path.to_string(),
                        ok: true,
                    });
                    (true, content)
                }
                Err(e) => {
                    emit(EngineEvent::Tool {
                        name: "read_file".to_string(),
                        detail: format!("{}: {}", path, e.message),
                        ok: false,
                    });
                    (false, format!("erro: {}", e.message))
                }
            }
        }
        "write_file" => {
            let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
            let content = args.get("content").and_then(|v| v.as_str()).unwrap_or("");
            match write_project_file(project, path, content) {
                Ok(size) => {
                    emit(EngineEvent::Tool {
                        name: "write_file".to_string(),
                        detail: format!("{} ({} bytes)", path, size),
                        ok: true,
                    });
                    (true, format!("arquivo `{}` escrito ({} bytes)", path, size))
                }
                Err(e) => {
                    emit(EngineEvent::Tool {
                        name: "write_file".to_string(),
                        detail: format!("{}: {}", path, e.message),
                        ok: false,
                    });
                    (false, format!("erro: {}", e.message))
                }
            }
        }
        "run_gate" => {
            let fast = args.get("fast").and_then(|v| v.as_bool()).unwrap_or(false);
            match webuild_gate::run(
                project,
                &webuild_gate::GateOptions { fast },
            ) {
                Ok(report) => {
                    let summary = truncate(&report.to_human(), 3500);
                    emit(EngineEvent::Gate {
                        passed: report.passed,
                        summary: summary.clone(),
                    });
                    (
                        report.passed,
                        if report.passed {
                            format!("gate passou\n{}", summary)
                        } else {
                            format!("gate NÃO passou\n{}", summary)
                        },
                    )
                }
                Err(e) => {
                    emit(EngineEvent::Tool {
                        name: "run_gate".to_string(),
                        detail: e.message.clone(),
                        ok: false,
                    });
                    (false, format!("erro no gate: {}", e.message))
                }
            }
        }
        other => {
            emit(EngineEvent::Tool {
                name: other.to_string(),
                detail: "ferramenta desconhecida".to_string(),
                ok: false,
            });
            (false, format!("ferramenta desconhecida: {}", other))
        }
    }
}

fn read_project_file(project: &Path, rel: &str) -> Result<String> {
    let full = core_project::safe_join(project, rel)?;
    core_project::read_text(&full, 300_000)
}

fn write_project_file(project: &Path, rel: &str, content: &str) -> Result<usize> {
    let full = core_project::safe_join(project, rel)?;
    let rel_lower = rel.replace('\\', "/").to_lowercase();
    for forbidden in [".git/", "target/", ".webuild/"] {
        if rel_lower.starts_with(forbidden) || rel_lower.contains(&format!("/{}", forbidden)) {
            return Err(webuild_core::Error::new(format!(
                "não é permitido escrever em `{}`",
                rel
            )));
        }
    }
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&full, content)?;
    Ok(content.len())
}

/// Prompt de sistema: contexto do projeto + regras e ferramentas.
fn build_system(project: &Path, engine: &Engine) -> String {
    let manifest = webuild_core::manifest::Manifest::load(project).ok();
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
    let index = manifest
        .as_ref()
        .and_then(|m| scan::index(project, m).ok());
    let specs = index
        .as_ref()
        .map(|i| {
            i.ids
                .keys()
                .take(40)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        })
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

    format!(
        "Você é o agente construtor do webuild, um engenheiro de software que trabalha dentro de um projeto.\n\n\
Projeto: {name} — {summary}\nPasta: {path}\nID do motor: {engine}\n\n\
Contexto:\n\
- IDs de spec: {specs}\n\
- Arquivos de teste: {tests}\n\
- Comando de teste: {test_cmd}\n\n\
Método webuild (obrigatório):\n\
1. Leia `COMO-FUNCIONA.md`, `INVARIANTES.md` e a spec relevante com `read_file`/`list_files`.\n\
2. Identifique o ID de spec do comportamento (ex.: FC-001).\n\
3. Escreva o teste PRIMEIRO com `write_file`, citando `// @spec: FC-001`, e garanta que ele falha.\n\
4. Implemente o mínimo para o teste passar.\n\
5. Rode `run_gate` (gate TDD) e corrija até passar.\n\
6. Termine com um resumo curto em português: o que mudou, IDs citados, resultado do gate.\n\n\
Regras:\n\
- Nunca desabilite ou apague testes.\n\
- Diff pequeno (até 400 linhas).\n\
- Não edite a spec sem explicar.\n\
- Use caminhos relativos à pasta do projeto.\n\
- Não invente IDs: reutilize os existentes ou crie FC-00X novo.\n",
        name = name,
        summary = summary,
        path = webuild_core::util::display_path(project),
        engine = engine.label,
        specs = if specs.is_empty() { "(nenhum ainda)".to_string() } else { specs },
        tests = if tests.is_empty() { "(nenhum ainda)".to_string() } else { tests },
        test_cmd = test_cmd,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc::channel;

    fn fake_engine(base_url: &str) -> Engine {
        Engine {
            id: "mock".to_string(),
            label: "Mock".to_string(),
            kind: "openai".to_string(),
            base_url: base_url.to_string(),
            model: "mock-model".to_string(),
            api_key: "sk-test".to_string(),
            command: String::new(),
        }
    }

    /// Servidor que responde em sequência: tool_call write_file e depois texto final.
    fn start_mock_provider() -> u16 {
        let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind");
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for round in 0..2 {
                let Ok((mut stream, _)) = listener.accept() else {
                    return;
                };
                let mut buf = [0u8; 131072];
                let _ = stream.read(&mut buf);
                let body = if round == 0 {
                    r#"{"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"c1","type":"function","function":{"name":"write_file","arguments":"{\"path\":\"tests/fc_900.rs\",\"content\":\"// @spec: FC-900\\nuse demo_app::saudar;\\n#[test]\\nfn teste_novo() { assert_eq!(saudar(\\\"A\\\"), \\\"Olá, A!\\\"); }\\n\"}"}}]}}]}"#
                } else {
                    r#"{"choices":[{"message":{"role":"assistant","content":"Pronto: criei o teste FC-900."}}]}"#
                };
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        port
    }

    #[test]
    fn loop_escreve_arquivo_e_termina() {
        let dir = std::env::temp_dir().join(format!("webuild-engine-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let project = dir.join("demo-app");
        webuild_core::template::scaffold(&project, "Demo App", "Teste", "MIT").expect("scaffold");

        let port = start_mock_provider();
        let engine = fake_engine(&format!("http://127.0.0.1:{}", port));
        let (tx, rx) = channel();
        let mut emit = move |event: EngineEvent| {
            let _ = tx.send(event);
        };
        let result = run(&project, &engine, "Crie um teste novo", &mut emit);
        let summary = result.expect("engine");
        assert!(summary.contains("FC-900"));
        let written = std::fs::read_to_string(project.join("tests/fc_900.rs")).expect("arquivo");
        assert!(written.contains("@spec: FC-900"));

        let events: Vec<EngineEvent> = rx.try_iter().collect();
        assert!(events
            .iter()
            .any(|e| matches!(e, EngineEvent::Tool { name, .. } if name == "write_file")));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
