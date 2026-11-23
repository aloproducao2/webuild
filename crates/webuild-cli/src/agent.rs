//! Execução de agentes de IA externos, com saída em streaming (linha a linha).

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use webuild_core::json::Json;
use webuild_core::util::split_command;

#[derive(Clone, Debug)]
pub struct AgentInfo {
    pub name: String,
    pub path: String,
    pub command: String,
}

impl AgentInfo {
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("name", Json::str(self.name.clone())),
            ("path", Json::str(self.path.clone())),
            ("command", Json::str(self.command.clone())),
        ])
    }
}

/// Agentes conhecidos e um comando sugerido (`{prompt}` é substituído).
pub const KNOWN_AGENTS: &[(&str, &str)] = &[
    ("claude", "claude -p \"{prompt}\""),
    ("codex", "codex exec \"{prompt}\""),
    ("dsh", "dsh \"{prompt}\""),
    ("gemini", "gemini -p \"{prompt}\""),
    ("opencode", "opencode run \"{prompt}\""),
    ("cursor-agent", "cursor-agent -p \"{prompt}\""),
];

/// Detecta quais CLIs de agente existem no PATH.
pub fn detect() -> Vec<AgentInfo> {
    let mut out = Vec::new();
    for (name, command) in KNOWN_AGENTS {
        if let Some(path) = find_in_path(name) {
            out.push(AgentInfo {
                name: (*name).to_string(),
                path,
                command: (*command).to_string(),
            });
        }
    }
    out
}

fn find_in_path(name: &str) -> Option<String> {
    let finder = if cfg!(windows) { "where" } else { "which" };
    let output = Command::new(finder).arg(name).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .map(|line| line.trim().to_string())
        .find(|line| !line.is_empty())
}

#[derive(Clone, Debug)]
pub enum AgentEvent {
    Line { stream: String, text: String },
    Exit { code: Option<i32>, duration_ms: u128 },
    Error { message: String },
}

impl AgentEvent {
    pub fn to_json(&self) -> Json {
        match self {
            AgentEvent::Line { stream, text } => Json::obj(vec![
                ("type", Json::str("line")),
                ("stream", Json::str(stream.clone())),
                ("text", Json::str(text.clone())),
            ]),
            AgentEvent::Exit { code, duration_ms } => Json::obj(vec![
                ("type", Json::str("exit")),
                ("code", json_code(*code)),
                ("duration_ms", Json::num(*duration_ms as f64)),
            ]),
            AgentEvent::Error { message } => Json::obj(vec![
                ("type", Json::str("error")),
                ("message", Json::str(message.clone())),
            ]),
        }
    }
}

fn json_code(code: Option<i32>) -> Json {
    match code {
        Some(n) => Json::Num(n as f64),
        None => Json::Null,
    }
}

/// Roda o comando do agente no diretório do projeto e devolve eventos em streaming.
///
/// `{prompt}` é substituído no argumento onde aparecer; se não aparecer, o prompt é
/// acrescentado como último argumento.
pub fn run(command: &str, prompt: &str, cwd: &Path) -> Receiver<AgentEvent> {
    let (tx, rx) = channel();
    let command = command.trim().to_string();
    let prompt = prompt.to_string();
    let cwd = cwd.to_path_buf();

    thread::spawn(move || {
        let tokens = split_command(&command);
        if tokens.is_empty() {
            let _ = tx.send(AgentEvent::Error {
                message: "comando do agente vazio".to_string(),
            });
            return;
        }

        let mut args = tokens[1..].to_vec();
        let mut replaced = false;
        for arg in args.iter_mut() {
            if arg.contains("{prompt}") {
                *arg = arg.replace("{prompt}", &prompt);
                replaced = true;
            }
        }
        if !replaced {
            args.push(prompt.clone());
        }

        let child = Command::new(&tokens[0])
            .args(&args)
            .current_dir(&cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();

        let mut child = match child {
            Ok(child) => child,
            Err(e) => {
                let _ = tx.send(AgentEvent::Error {
                    message: format!("não consegui executar `{}`: {}", tokens[0], e),
                });
                return;
            }
        };

        let started = Instant::now();

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        let out_tx = tx.clone();
        let out_handle = stdout.map(|pipe| {
            thread::spawn(move || {
                let reader = BufReader::new(pipe);
                for line in reader.lines().map_while(Result::ok) {
                    if out_tx
                        .send(AgentEvent::Line {
                            stream: "stdout".to_string(),
                            text: line,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
        });

        let err_tx = tx.clone();
        let err_handle = stderr.map(|pipe| {
            thread::spawn(move || {
                let reader = BufReader::new(pipe);
                for line in reader.lines().map_while(Result::ok) {
                    if err_tx
                        .send(AgentEvent::Line {
                            stream: "stderr".to_string(),
                            text: line,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
        });

        let mut timed_out = false;
        let code = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status.code(),
                Ok(None) => {
                    if started.elapsed() > Duration::from_secs(60 * 45) {
                        let _ = child.kill();
                        let _ = child.wait();
                        timed_out = true;
                        break None;
                    }
                    thread::sleep(Duration::from_millis(120));
                }
                Err(_) => {
                    let _ = child.kill();
                    break None;
                }
            }
        };

        if let Some(handle) = out_handle {
            let _ = handle.join();
        }
        if let Some(handle) = err_handle {
            let _ = handle.join();
        }

        if timed_out {
            let _ = tx.send(AgentEvent::Error {
                message: "o agente estourou o tempo limite (45 min)".to_string(),
            });
        }
        let _ = tx.send(AgentEvent::Exit {
            code,
            duration_ms: started.elapsed().as_millis(),
        });
    });

    rx
}
