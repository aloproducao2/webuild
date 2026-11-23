//! Adaptadores dos motores por API: OpenAI-compatível (DeepSeek/OpenRouter) e Anthropic.
//!
//! O transporte HTTP é feito por `curl` (ver `http.rs`); aqui só montamos/parseamos JSON.

use webuild_core::json::Json;
use webuild_core::{Error, Result};

use crate::http;
use crate::settings::Engine;
use crate::team;

/// Teste rápido de conexão com o motor (chave + endpoint / CLI instalado).
pub fn ping(engine: &Engine) -> Result<(String, u128)> {
    if engine.kind == "cli" {
        if engine.command.trim().is_empty() {
            return Err(Error::new("informe o comando do agente CLI"));
        }
        if !crate::settings::command_available(&engine.command) {
            return Err(Error::new(format!(
                "comando não encontrado no PATH: {}",
                engine.command
            )));
        }
        let program = engine.command.split_whitespace().next().unwrap_or("");
        return Ok((format!("Agente CLI disponível: {}", program), 0));
    }

    if !engine.has_key() {
        return Err(Error::new("informe a chave da API"));
    }
    if !engine.is_api() {
        return Err(Error::new(format!("motor desconhecido: {}", engine.kind)));
    }

    let request = match engine.kind.as_str() {
        "openai" => Json::obj(vec![
            ("model", Json::str(engine.model.clone())),
            (
                "messages",
                Json::Arr(vec![Json::obj(vec![
                    ("role", Json::str("user")),
                    ("content", Json::str("ping")),
                ])]),
            ),
            ("max_tokens", Json::Num(1.0)),
        ]),
        "anthropic" => Json::obj(vec![
            ("model", Json::str(engine.model.clone())),
            ("max_tokens", Json::Num(1.0)),
            (
                "messages",
                Json::Arr(vec![Json::obj(vec![
                    ("role", Json::str("user")),
                    ("content", Json::str("ping")),
                ])]),
            ),
        ]),
        other => return Err(Error::new(format!("motor desconhecido: {}", other))),
    };

    let started = std::time::Instant::now();
    call(engine, &request)?;
    Ok((
        format!("{} respondeu (modelo {})", engine.label, engine.model),
        started.elapsed().as_millis(),
    ))
}

#[derive(Debug, Clone)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    /// Argumentos como texto JSON.
    pub arguments: String,
}

pub fn openai_tools(include_delegate: bool) -> Json {
    let mut tools = vec![
        tool_openai(
            "list_files",
            "Lista os arquivos do projeto (caminhos relativos). Use para se localizar.",
            Json::obj(vec![("type", Json::str("object")), ("properties", Json::obj(vec![]))]),
        ),
        tool_openai(
            "read_file",
            "Lê um arquivo do projeto. Use antes de editar.",
            Json::obj(vec![
                ("type", Json::str("object")),
                (
                    "properties",
                    Json::obj(vec![("path", Json::obj(vec![("type", Json::str("string")), ("description", Json::str("caminho relativo"))]))]),
                ),
                (
                    "required",
                    Json::Arr(vec![Json::str("path")]),
                ),
            ]),
        ),
        tool_openai(
            "write_file",
            "Cria ou sobrescreve um arquivo de texto do projeto. Sempre escreva o teste antes da implementação.",
            Json::obj(vec![
                ("type", Json::str("object")),
                (
                    "properties",
                    Json::obj(vec![
                        ("path", Json::obj(vec![("type", Json::str("string")), ("description", Json::str("caminho relativo dentro do projeto"))])),
                        ("content", Json::obj(vec![("type", Json::str("string")), ("description", Json::str("conteúdo completo do arquivo"))])),
                    ]),
                ),
                ("required", Json::Arr(vec![Json::str("path"), Json::str("content")])),
            ]),
        ),
        tool_openai(
            "run_gate",
            "Roda o gate TDD do webuild e devolve o relatório. Use depois de implementar.",
            Json::obj(vec![
                ("type", Json::str("object")),
                (
                    "properties",
                    Json::obj(vec![("fast", Json::obj(vec![("type", Json::str("boolean")), ("description", Json::str("pular a prova do vermelho"))]))]),
                ),
            ]),
        ),
    ];
    if include_delegate {
        tools.push(delegate_tool_openai());
    }
    Json::Arr(tools)
}

fn delegate_tool_openai() -> Json {
    let ids: Vec<Json> = team::ids().iter().map(|id| Json::str(*id)).collect();
    tool_openai(
        "ask_specialist",
        "Delega uma tarefa a um especialista da equipe do webuild (maestro, construtor, testador, critico, arquiteto, designer, streamer, narrador, guardiao). Use quando a tarefa for claramente da área dele.",
        Json::obj(vec![
            ("type", Json::str("object")),
            (
                "properties",
                Json::obj(vec![
                    (
                        "specialist",
                        Json::obj(vec![
                            ("type", Json::str("string")),
                            ("enum", Json::Arr(ids)),
                        ]),
                    ),
                    (
                        "task",
                        Json::obj(vec![
                            ("type", Json::str("string")),
                            ("description", Json::str("tarefa completa, com arquivos, ID de spec e critério de pronto")),
                        ]),
                    ),
                ]),
            ),
            (
                "required",
                Json::Arr(vec![Json::str("specialist"), Json::str("task")]),
            ),
        ]),
    )
}

fn tool_openai(name: &str, description: &str, parameters: Json) -> Json {
    Json::obj(vec![
        ("type", Json::str("function")),
        (
            "function",
            Json::obj(vec![
                ("name", Json::str(name)),
                ("description", Json::str(description)),
                ("parameters", parameters),
            ]),
        ),
    ])
}

pub fn anthropic_tools(include_delegate: bool) -> Json {
    let mut tools = vec![
        tool_anthropic(
            "list_files",
            "Lista os arquivos do projeto (caminhos relativos).",
            Json::obj(vec![("type", Json::str("object")), ("properties", Json::obj(vec![]))]),
        ),
        tool_anthropic(
            "read_file",
            "Lê um arquivo do projeto.",
            Json::obj(vec![
                ("type", Json::str("object")),
                (
                    "properties",
                    Json::obj(vec![("path", Json::obj(vec![("type", Json::str("string"))]))]),
                ),
                ("required", Json::Arr(vec![Json::str("path")])),
            ]),
        ),
        tool_anthropic(
            "write_file",
            "Cria ou sobrescreve um arquivo de texto do projeto.",
            Json::obj(vec![
                ("type", Json::str("object")),
                (
                    "properties",
                    Json::obj(vec![
                        ("path", Json::obj(vec![("type", Json::str("string"))])),
                        ("content", Json::obj(vec![("type", Json::str("string"))])),
                    ]),
                ),
                ("required", Json::Arr(vec![Json::str("path"), Json::str("content")])),
            ]),
        ),
        tool_anthropic(
            "run_gate",
            "Roda o gate TDD do webuild e devolve o relatório.",
            Json::obj(vec![
                ("type", Json::str("object")),
                (
                    "properties",
                    Json::obj(vec![("fast", Json::obj(vec![("type", Json::str("boolean"))]))]),
                ),
            ]),
        ),
    ];
    if include_delegate {
        tools.push(delegate_tool_anthropic());
    }
    Json::Arr(tools)
}

fn delegate_tool_anthropic() -> Json {
    let ids: Vec<Json> = team::ids().iter().map(|id| Json::str(*id)).collect();
    tool_anthropic(
        "ask_specialist",
        "Delega uma tarefa a um especialista da equipe do webuild. Use quando a tarefa for claramente da área dele.",
        Json::obj(vec![
            ("type", Json::str("object")),
            (
                "properties",
                Json::obj(vec![
                    (
                        "specialist",
                        Json::obj(vec![
                            ("type", Json::str("string")),
                            ("enum", Json::Arr(ids)),
                        ]),
                    ),
                    (
                        "task",
                        Json::obj(vec![
                            ("type", Json::str("string")),
                            ("description", Json::str("tarefa completa, com arquivos, ID de spec e critério de pronto")),
                        ]),
                    ),
                ]),
            ),
            (
                "required",
                Json::Arr(vec![Json::str("specialist"), Json::str("task")]),
            ),
        ]),
    )
}

fn tool_anthropic(name: &str, description: &str, input_schema: Json) -> Json {
    Json::obj(vec![
        ("name", Json::str(name)),
        ("description", Json::str(description)),
        ("input_schema", input_schema),
    ])
}

/// Envia uma requisição para o motor e devolve o JSON da resposta.
pub fn call(engine: &Engine, request: &Json) -> Result<Json> {
    let base = engine.base_url.trim_end_matches('/');
    let (url, headers) = match engine.kind.as_str() {
        "openai" => (
            format!("{}/chat/completions", base),
            vec![
                (
                    "Authorization".to_string(),
                    format!("Bearer {}", engine.api_key),
                ),
                ("Content-Type".to_string(), "application/json".to_string()),
            ],
        ),
        "anthropic" => (
            format!("{}/v1/messages", base),
            vec![
                ("x-api-key".to_string(), engine.api_key.clone()),
                (
                    "anthropic-version".to_string(),
                    "2023-06-01".to_string(),
                ),
                ("Content-Type".to_string(), "application/json".to_string()),
            ],
        ),
        other => return Err(Error::new(format!("tipo de engine desconhecido: {}", other))),
    };

    let header_refs: Vec<(&str, String)> = headers
        .iter()
        .map(|(name, value)| (name.as_str(), value.clone()))
        .collect();

    let response = http::post_json(&url, &header_refs, &request.render(), 240)?;
    if response.status != 200 && response.status != 201 {
        let snippet = response.body.chars().take(600).collect::<String>();
        return Err(Error::new(format!(
            "motor respondeu HTTP {}: {}",
            response.status, snippet
        )));
    }
    webuild_core::json::parse(&response.body)
        .map_err(|e| Error::new(format!("resposta inválida do motor: {}", e)))
}

/// Extrai texto, chamadas de ferramenta e a mensagem do assistente (formato OpenAI).
pub fn parse_openai(response: &Json) -> Result<(String, Vec<ToolCall>, Json)> {
    let choices = match response.get("choices").and_then(as_array) {
        Some(choices) => choices,
        None => return Err(Error::new("resposta sem `choices`")),
    };
    let message = choices
        .first()
        .and_then(|choice| choice.get("message"))
        .ok_or_else(|| Error::new("resposta sem `message`"))?
        .clone();

    let text = message
        .get("content")
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .to_string();

    let mut calls = Vec::new();
    if let Some(items) = message.get("tool_calls").and_then(as_array) {
        for item in items {
            let id = item
                .get("id")
                .and_then(|value| value.as_str())
                .unwrap_or("call")
                .to_string();
            let function = item.get("function");
            let name = function
                .and_then(|value| value.get("name"))
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .to_string();
            let arguments = function
                .and_then(|value| value.get("arguments"))
                .and_then(|value| value.as_str())
                .unwrap_or("{}")
                .to_string();
            if !name.is_empty() {
                calls.push(ToolCall {
                    id,
                    name,
                    arguments,
                });
            }
        }
    }
    Ok((text, calls, message))
}

/// Extrai texto, chamadas de ferramenta, blocos de conteúdo e motivo de parada (Anthropic).
pub fn parse_anthropic(response: &Json) -> Result<(String, Vec<ToolCall>, Json, String)> {
    let content = response
        .get("content")
        .and_then(as_array)
        .ok_or_else(|| Error::new("resposta sem `content`"))?
        .clone();

    let mut text = String::new();
    let mut calls = Vec::new();
    for block in &content {
        match block.get("type").and_then(|value| value.as_str()) {
            Some("text") => {
                if let Some(part) = block.get("text").and_then(|value| value.as_str()) {
                    if !text.is_empty() {
                        text.push('\n');
                    }
                    text.push_str(part);
                }
            }
            Some("tool_use") => {
                let id = block
                    .get("id")
                    .and_then(|value| value.as_str())
                    .unwrap_or("tool")
                    .to_string();
                let name = block
                    .get("name")
                    .and_then(|value| value.as_str())
                    .unwrap_or("")
                    .to_string();
                let input = block.get("input").cloned().unwrap_or(Json::Obj(vec![]));
                if !name.is_empty() {
                    calls.push(ToolCall {
                        id,
                        name,
                        arguments: input.render(),
                    });
                }
            }
            _ => {}
        }
    }

    let stop = response
        .get("stop_reason")
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .to_string();

    Ok((text, calls, Json::Arr(content), stop))
}

fn as_array(value: &Json) -> Option<&Vec<Json>> {
    match value {
        Json::Arr(items) => Some(items),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parseia_resposta_openai_com_tool_call() {
        let response = webuild_core::json::parse(
            r#"{"choices":[{"message":{"role":"assistant","content":"vou escrever","tool_calls":[{"id":"c1","type":"function","function":{"name":"write_file","arguments":"{\"path\":\"a.txt\",\"content\":\"oi\"}"}}]}}]}"#,
        )
        .unwrap();
        let (text, calls, _raw) = parse_openai(&response).unwrap();
        assert_eq!(text, "vou escrever");
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].name, "write_file");
        assert!(calls[0].arguments.contains("a.txt"));
    }

    #[test]
    fn parseia_resposta_anthropic() {
        let response = webuild_core::json::parse(
            r#"{"content":[{"type":"text","text":"analisando"},{"type":"tool_use","id":"t1","name":"read_file","input":{"path":"src/lib.rs"}}],"stop_reason":"tool_use"}"#,
        )
        .unwrap();
        let (text, calls, _blocks, stop) = parse_anthropic(&response).unwrap();
        assert_eq!(text, "analisando");
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].name, "read_file");
        assert_eq!(stop, "tool_use");
    }
}
