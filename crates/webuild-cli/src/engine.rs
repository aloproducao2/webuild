//! Motor de construção: loop de ferramentas sobre o projeto, com equipe de subagentes.
//!
//! O Maestro pode delegar tarefas para especialistas (`ask_specialist`), que rodam
//! o mesmo motor com um prompt próprio e sem permissão de delegar de novo.

use std::path::Path;

use webuild_core::json::Json;
use webuild_core::util::truncate;
use webuild_core::{project as core_project, scan, Result};

use crate::providers::{self, ToolCall};
use crate::settings::Engine;
use crate::team::{self, Specialist};

const MAX_STEPS: usize = 16;
const NESTED_MAX_STEPS: usize = 8;

/// Opções de uma execução do motor.
#[derive(Clone, Debug)]
pub struct RunOptions {
    pub specialist_id: String,
    pub fun: bool,
    pub user_name: Option<String>,
    /// Idioma das respostas e do relatório (prompt do motor).
    pub lang: webuild_core::lang::Lang,
}

impl Default for RunOptions {
    fn default() -> Self {
        Self {
            specialist_id: "maestro".to_string(),
            fun: true,
            user_name: None,
            lang: webuild_core::lang::Lang::PtBr,
        }
    }
}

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
    /// Atividade de um subagente (delegação).
    Sub {
        specialist: String,
        emoji: String,
        color: String,
        state: String,
        text: String,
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
            EngineEvent::Sub {
                specialist,
                emoji,
                color,
                state,
                text,
            } => Json::obj(vec![
                ("type", Json::str("sub")),
                ("specialist", Json::str(specialist.clone())),
                ("emoji", Json::str(emoji.clone())),
                ("color", Json::str(color.clone())),
                ("state", Json::str(state.clone())),
                ("text", Json::str(text.clone())),
            ]),
            EngineEvent::Error(message) => Json::obj(vec![
                ("type", Json::str("error")),
                ("message", Json::str(message.clone())),
            ]),
        }
    }
}

struct RunState<'a> {
    project: &'a Path,
    engine: &'a Engine,
    specialist: &'a Specialist,
    fun: bool,
    user_name: Option<&'a str>,
    lang: webuild_core::lang::Lang,
    depth: usize,
    allow_delegate: bool,
    max_steps: usize,
}

/// Executa o motor com o especialista pedido (ou o Maestro por padrão).
pub fn run(
    project: &Path,
    engine: &Engine,
    prompt: &str,
    options: &RunOptions,
    emit: &mut dyn FnMut(EngineEvent),
) -> Result<String> {
    let specialist = team::get(&options.specialist_id).unwrap_or_else(team::default_specialist);
    let state = RunState {
        project,
        engine,
        specialist,
        fun: options.fun,
        user_name: options.user_name.as_deref(),
        lang: options.lang,
        depth: 0,
        allow_delegate: specialist.can_delegate,
        max_steps: MAX_STEPS,
    };
    run_state(&state, prompt, emit)
}

fn run_state(
    state: &RunState,
    prompt: &str,
    emit: &mut dyn FnMut(EngineEvent),
) -> Result<String> {
    match state.engine.kind.as_str() {
        "openai" => run_openai(state, prompt, emit),
        "anthropic" => run_anthropic(state, prompt, emit),
        other => Err(webuild_core::Error::new(format!(
            "engine `{}` não é de API (tipo {})",
            state.engine.label, other
        ))),
    }
}

fn run_openai(state: &RunState, prompt: &str, emit: &mut dyn FnMut(EngineEvent)) -> Result<String> {
    let system = build_system(state);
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

    for step in 0..state.max_steps {
        emit(EngineEvent::Status(format!(
            "passo {}/{} · {} ({})",
            step + 1,
            state.max_steps,
            state.specialist.name,
            state.engine.model
        )));

        let request = Json::obj(vec![
            ("model", Json::str(state.engine.model.clone())),
            ("messages", Json::Arr(messages.clone())),
            ("tools", providers::openai_tools(state.allow_delegate)),
            ("tool_choice", Json::str("auto")),
            ("temperature", Json::Num(0.3)),
        ]);

        let response = match providers::call(state.engine, &request) {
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
            let (_, output) = execute_tool(state, &call, emit);
            messages.push(Json::obj(vec![
                ("role", Json::str("tool")),
                ("tool_call_id", Json::str(call.id.clone())),
                ("content", Json::str(output)),
            ]));
        }
    }

    emit(EngineEvent::Error(format!(
        "limite de {} passos atingido; o agente não concluiu",
        state.max_steps
    )));
    Ok("(limite de passos atingido)".to_string())
}

fn run_anthropic(
    state: &RunState,
    prompt: &str,
    emit: &mut dyn FnMut(EngineEvent),
) -> Result<String> {
    let system = build_system(state);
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

    for step in 0..state.max_steps {
        emit(EngineEvent::Status(format!(
            "passo {}/{} · {} ({})",
            step + 1,
            state.max_steps,
            state.specialist.name,
            state.engine.model
        )));

        let request = Json::obj(vec![
            ("model", Json::str(state.engine.model.clone())),
            ("max_tokens", Json::Num(4096.0)),
            ("system", Json::str(system.clone())),
            ("messages", Json::Arr(messages.clone())),
            ("tools", providers::anthropic_tools(state.allow_delegate)),
            ("temperature", Json::Num(0.3)),
        ]);

        let response = match providers::call(state.engine, &request) {
            Ok(response) => response,
            Err(e) => {
                emit(EngineEvent::Error(e.message.clone()));
                return Err(e);
            }
        };

        let (text, calls, blocks, _stop) = match providers::parse_anthropic(&response) {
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
            return Ok(text);
        }

        let mut results: Vec<Json> = Vec::new();
        for call in calls {
            let (_, output) = execute_tool(state, &call, emit);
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
        state.max_steps
    )));
    Ok("(limite de passos atingido)".to_string())
}

fn execute_tool(
    state: &RunState,
    call: &ToolCall,
    emit: &mut dyn FnMut(EngineEvent),
) -> (bool, String) {
    let args = webuild_core::json::parse(&call.arguments).unwrap_or(Json::Obj(vec![]));
    match call.name.as_str() {
        "ask_specialist" => delegate(state, &args, emit),
        "list_files" => {
            let files = scan::list_project_files(state.project);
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
            match read_project_file(state.project, path) {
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
            match write_project_file(state.project, path, content) {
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
                state.project,
                &webuild_gate::GateOptions {
                    fast,
                    ci: false,
                    lang: state.lang,
                },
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

/// Delega para um especialista (somente Maestro, e somente um nível).
fn delegate(
    state: &RunState,
    args: &Json,
    emit: &mut dyn FnMut(EngineEvent),
) -> (bool, String) {
    if !state.allow_delegate || state.depth > 0 {
        return (
            false,
            "erro: delegação não permitida neste nível (só o Maestro delega, uma vez)".to_string(),
        );
    }
    let specialist_id = args
        .get("specialist")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let task = args
        .get("task")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if task.is_empty() {
        return (false, "erro: tarefa vazia".to_string());
    }
    let target = match team::get(specialist_id) {
        Some(target) => target,
        None => {
            return (
                false,
                format!("erro: especialista desconhecido `{}`", specialist_id),
            )
        }
    };
    if target.id == state.specialist.id {
        return (
            false,
            format!("erro: {} não pode delegar para si mesmo", target.name),
        );
    }

    emit(EngineEvent::Sub {
        specialist: target.name.to_string(),
        emoji: target.emoji.to_string(),
        color: target.color.to_string(),
        state: "assumiu".to_string(),
        text: truncate(task, 300),
    });

    let nested = RunState {
        project: state.project,
        engine: state.engine,
        specialist: target,
        fun: state.fun,
        user_name: state.user_name,
        lang: state.lang,
        depth: state.depth + 1,
        allow_delegate: false,
        max_steps: NESTED_MAX_STEPS,
    };
    let nested_prompt = format!(
        "Tarefa delegada pelo {}: {}\n\n\
Trabalhe diretamente no projeto: leia os arquivos relevantes, escreva o que precisar, rode o gate quando fizer sentido e responda com um resumo curto (o que mudou, IDs citados, resultado).",
        state.specialist.name, task
    );

    let result = {
        let mut nested_emit = |event: EngineEvent| {
            if let Some(sub) = nested_to_sub(target, event) {
                emit(sub);
            }
        };
        run_state(&nested, &nested_prompt, &mut nested_emit)
    };

    match result {
        Ok(summary) => {
            let summary = summary.trim().to_string();
            emit(EngineEvent::Sub {
                specialist: target.name.to_string(),
                emoji: target.emoji.to_string(),
                color: target.color.to_string(),
                state: "concluiu".to_string(),
                text: truncate(&summary, 600),
            });
            (
                true,
                format!(
                    "Especialista {} ({}) concluiu:\n{}",
                    target.name, target.area, summary
                ),
            )
        }
        Err(e) => {
            emit(EngineEvent::Sub {
                specialist: target.name.to_string(),
                emoji: target.emoji.to_string(),
                color: target.color.to_string(),
                state: "falhou".to_string(),
                text: truncate(&e.message, 300),
            });
            (false, format!("erro do especialista {}: {}", target.name, e.message))
        }
    }
}

fn nested_to_sub(specialist: &Specialist, event: EngineEvent) -> Option<EngineEvent> {
    let (state, text) = match event {
        EngineEvent::Status(text) => ("passo", text),
        EngineEvent::Assistant(text) => ("fala", text),
        EngineEvent::Tool { name, detail, ok } => (
            if ok { "ferramenta" } else { "falhou" },
            format!("{}: {}", name, detail),
        ),
        EngineEvent::Gate { passed, summary } => (
            if passed { "gate ok" } else { "gate falhou" },
            truncate(&summary, 400),
        ),
        EngineEvent::Error(message) => ("erro", message),
        EngineEvent::Sub { .. } => return None,
    };
    Some(EngineEvent::Sub {
        specialist: specialist.name.to_string(),
        emoji: specialist.emoji.to_string(),
        color: specialist.color.to_string(),
        state: state.to_string(),
        text,
    })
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

/// Prompt de sistema: contexto do projeto + método + papel do especialista.
fn build_system(state: &RunState) -> String {
    let project = state.project;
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

    let mut system = format!(
        "Você é o agente construtor do webuild, um engenheiro de software que trabalha dentro de um projeto.\n\n\
Projeto: {name} — {summary}\nPasta: {path}\n\n\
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
6. Termine com um resumo curto no idioma pedido: o que mudou, IDs citados, resultado do gate.\n\n\
Idioma: responda SEMPRE em {language}, inclusive explicações, resumos e mensagens de erro.\n\n\
Regras:\n\
- Nunca desabilite ou apague testes.\n\
- Diff pequeno (até 400 linhas).\n\
- Não edite a spec sem explicar.\n\
- Use caminhos relativos à pasta do projeto.\n\
- Não invente IDs: reutilize os existentes ou crie FC-00X novo.\n\n",
        name = name,
        summary = summary,
        path = webuild_core::util::display_path(project),
        specs = if specs.is_empty() { "(nenhum ainda)".to_string() } else { specs },
        tests = if tests.is_empty() { "(nenhum ainda)".to_string() } else { tests },
        test_cmd = test_cmd,
        language = state.lang.native_name(),
    );

    system.push_str(&team::persona_block(
        state.specialist,
        state.fun,
        state.user_name,
    ));
    if state.allow_delegate {
        system.push('\n');
        system.push_str(&team::delegation_block());
    }
    system
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc::channel;
    use std::sync::{Arc, Mutex};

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

    fn start_sequence_provider(bodies: Arc<Mutex<Vec<String>>>, answers: Vec<String>) -> u16 {
        let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind");
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for answer in answers {
                let Ok((mut stream, _)) = listener.accept() else {
                    return;
                };
                let mut buf = [0u8; 262144];
                let n = stream.read(&mut buf).unwrap_or(0);
                bodies
                    .lock()
                    .unwrap()
                    .push(String::from_utf8_lossy(&buf[..n]).to_string());
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    answer.len(),
                    answer
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        port
    }

    fn temp_project(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "webuild-engine-test-{}-{}",
            std::process::id(),
            name
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let project = dir.join("demo-app");
        webuild_core::template::scaffold(&project, "Demo App", "Teste", "MIT").expect("scaffold");
        project
    }

    #[test]
    fn loop_escreve_arquivo_e_termina() {
        let project = temp_project("file");
        let bodies = Arc::new(Mutex::new(Vec::new()));
        let port = start_sequence_provider(
            Arc::clone(&bodies),
            vec![
                r#"{"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"c1","type":"function","function":{"name":"write_file","arguments":"{\"path\":\"tests/fc_900.rs\",\"content\":\"// @spec: FC-900\\nuse demo_app::saudar;\\n#[test]\\nfn teste_novo() { assert_eq!(saudar(\\\"A\\\"), \\\"Olá, A!\\\"); }\\n\"}"}}]}}]}"#.to_string(),
                r#"{"choices":[{"message":{"role":"assistant","content":"Pronto: criei o teste FC-900."}}]}"#.to_string(),
            ],
        );
        let engine = fake_engine(&format!("http://127.0.0.1:{}", port));
        let (tx, _rx) = channel();
        let mut emit = move |event: EngineEvent| {
            let _ = tx.send(event);
        };
        let summary = run(&project, &engine, "Crie um teste novo", &RunOptions::default(), &mut emit)
            .expect("engine");
        assert!(summary.contains("FC-900"));
        let written = std::fs::read_to_string(project.join("tests/fc_900.rs")).expect("arquivo");
        assert!(written.contains("@spec: FC-900"));
        assert!(bodies.lock().unwrap()[0].contains("Maestro"));
        let _ = std::fs::remove_dir_all(project.parent().unwrap());
    }

    #[test]
    fn maestro_delega_para_especialista() {
        let project = temp_project("delegate");
        let bodies = Arc::new(Mutex::new(Vec::new()));
        let port = start_sequence_provider(
            Arc::clone(&bodies),
            vec![
                r#"{"choices":[{"message":{"role":"assistant","content":"Vou chamar o Testador.","tool_calls":[{"id":"c1","type":"function","function":{"name":"ask_specialist","arguments":"{\"specialist\":\"testador\",\"task\":\"Crie o teste FC-900\"}"}}]}}]}"#.to_string(),
                r#"{"choices":[{"message":{"role":"assistant","content":"Teste FC-900 criado e falhando."}}]}"#.to_string(),
                r#"{"choices":[{"message":{"role":"assistant","content":"Delegação concluída."}}]}"#.to_string(),
            ],
        );
        let engine = fake_engine(&format!("http://127.0.0.1:{}", port));
        let (tx, rx) = channel();
        let mut emit = move |event: EngineEvent| {
            let _ = tx.send(event);
        };
        let summary = run(
            &project,
            &engine,
            "Precisamos de teste para somar",
            &RunOptions {
                specialist_id: "maestro".to_string(),
                fun: true,
                user_name: Some("Ana".to_string()),
                lang: webuild_core::lang::Lang::PtBr,
            },
            &mut emit,
        )
        .expect("engine");
        assert!(summary.contains("Delegação concluída"));

        let captured = bodies.lock().unwrap();
        assert_eq!(captured.len(), 3);
        assert!(captured[0].contains("Maestro"));
        assert!(captured[0].contains("Ana"));
        assert!(captured[1].contains("Testador"));
        assert!(captured[1].contains("Crie o teste FC-900"));

        let events: Vec<EngineEvent> = rx.try_iter().collect();
        let subs: Vec<&EngineEvent> = events
            .iter()
            .filter(|event| matches!(event, EngineEvent::Sub { .. }))
            .collect();
        assert!(!subs.is_empty());
        assert!(events.iter().any(|event| matches!(
            event,
            EngineEvent::Sub { state, .. } if state == "concluiu"
        )));
        let _ = std::fs::remove_dir_all(project.parent().unwrap());
    }

    #[test]
    fn especialista_nao_delega() {
        let project = temp_project("nodelegate");
        let bodies = Arc::new(Mutex::new(Vec::new()));
        let port = start_sequence_provider(
            Arc::clone(&bodies),
            vec![
                r#"{"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"c1","type":"function","function":{"name":"ask_specialist","arguments":"{\"specialist\":\"testador\",\"task\":\"x\"}"}}]}}]}"#.to_string(),
                r#"{"choices":[{"message":{"role":"assistant","content":"Farei eu mesmo."}}]}"#.to_string(),
            ],
        );
        let engine = fake_engine(&format!("http://127.0.0.1:{}", port));
        let mut emit = |_event: EngineEvent| {};
        let summary = run(
            &project,
            &engine,
            "Faça um teste",
            &RunOptions {
                specialist_id: "testador".to_string(),
                fun: false,
                user_name: None,
                lang: webuild_core::lang::Lang::PtBr,
            },
            &mut emit,
        )
        .expect("engine");
        assert!(summary.contains("Farei eu mesmo"));
        let captured = bodies.lock().unwrap();
        assert!(captured[0].contains("Testador"));
        assert!(!captured[0].contains("ask_specialist"), "ferramenta não deveria estar disponível");
        let _ = std::fs::remove_dir_all(project.parent().unwrap());
    }
}
