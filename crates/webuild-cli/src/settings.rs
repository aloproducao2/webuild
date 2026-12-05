//! Configurações locais do webuild: engines de IA (API e CLI).

use std::path::PathBuf;

use webuild_core::json::Json;
use webuild_core::lang::Lang;
use webuild_core::{Error, Result};

pub const ENGINE_DEEPSEEK: &str = "deepseek";
pub const ENGINE_OPENROUTER: &str = "openrouter";
pub const ENGINE_ANTHROPIC: &str = "anthropic";
pub const ENGINE_CLI: &str = "cli";

#[derive(Clone, Debug)]
pub struct Engine {
    pub id: String,
    pub label: String,
    pub kind: String, // "openai" | "anthropic" | "cli"
    pub base_url: String,
    pub model: String,
    pub api_key: String,
    pub command: String,
}

impl Engine {
    pub fn is_api(&self) -> bool {
        self.kind == "openai" || self.kind == "anthropic"
    }

    pub fn has_key(&self) -> bool {
        !self.api_key.trim().is_empty()
    }

    /// Motor pronto para uso (chave + endpoints, ou CLI instalado).
    pub fn is_ready(&self) -> bool {
        if self.kind == "cli" {
            !self.command.trim().is_empty() && command_available(&self.command)
        } else {
            self.has_key() && !self.base_url.trim().is_empty() && !self.model.trim().is_empty()
        }
    }

    pub fn public_json(&self, active: &str) -> Json {
        let hint = if self.api_key.len() > 8 {
            let last: String = self
                .api_key
                .chars()
                .rev()
                .take(4)
                .collect::<Vec<char>>()
                .into_iter()
                .rev()
                .collect();
            format!("••••{}", last)
        } else if self.has_key() {
            "••••".to_string()
        } else {
            String::new()
        };
        Json::obj(vec![
            ("id", Json::str(self.id.clone())),
            ("label", Json::str(self.label.clone())),
            ("kind", Json::str(self.kind.clone())),
            ("base_url", Json::str(self.base_url.clone())),
            ("model", Json::str(self.model.clone())),
            ("command", Json::str(self.command.clone())),
            ("has_key", Json::Bool(self.has_key())),
            ("key_hint", Json::str(hint)),
            ("active", Json::Bool(self.id == active)),
            (
                "ready",
                Json::Bool(self.is_ready()),
            ),
        ])
    }
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub engines: Vec<Engine>,
    pub active: String,
    pub language: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            engines: vec![
                Engine {
                    id: ENGINE_DEEPSEEK.to_string(),
                    label: "DeepSeek".to_string(),
                    kind: "openai".to_string(),
                    base_url: "https://api.deepseek.com".to_string(),
                    model: "deepseek-chat".to_string(),
                    api_key: String::new(),
                    command: String::new(),
                },
                Engine {
                    id: ENGINE_OPENROUTER.to_string(),
                    label: "OpenRouter".to_string(),
                    kind: "openai".to_string(),
                    base_url: "https://openrouter.ai/api/v1".to_string(),
                    model: "deepseek/deepseek-chat-v3.1".to_string(),
                    api_key: String::new(),
                    command: String::new(),
                },
                Engine {
                    id: ENGINE_ANTHROPIC.to_string(),
                    label: "Claude (Anthropic API)".to_string(),
                    kind: "anthropic".to_string(),
                    base_url: "https://api.anthropic.com".to_string(),
                    model: "claude-sonnet-4-5".to_string(),
                    api_key: String::new(),
                    command: String::new(),
                },
                Engine {
                    id: ENGINE_CLI.to_string(),
                    label: "Claude Code / CLI local".to_string(),
                    kind: "cli".to_string(),
                    base_url: String::new(),
                    model: String::new(),
                    api_key: String::new(),
                    command: "claude -p \"{prompt}\"".to_string(),
                },
            ],
            active: ENGINE_CLI.to_string(),
            language: "pt-BR".to_string(),
        }
    }
}

impl Settings {
    pub fn lang(&self) -> Lang {
        Lang::parse(&self.language)
    }

    pub fn get(&self, id: &str) -> Option<&Engine> {
        self.engines.iter().find(|engine| engine.id == id)
    }

    pub fn active_engine(&self) -> Option<&Engine> {
        self.get(&self.active)
            .or_else(|| self.engines.first())
    }

    pub fn to_public_json(&self) -> Json {
        Json::obj(vec![
            (
                "engines",
                Json::Arr(
                    self.engines
                        .iter()
                        .map(|engine| engine.public_json(&self.active))
                        .collect(),
                ),
            ),
            ("active", Json::str(self.active.clone())),
            ("language", Json::str(self.language.clone())),
        ])
    }

    pub fn apply_update(&mut self, body: &Json) -> Result<()> {
        if let Some(active) = body.get("active").and_then(|value| value.as_str()) {
            if self.get(active).is_some() {
                self.active = active.to_string();
            }
        }
        if let Some(value) = body.get("language").and_then(|value| value.as_str()) {
            self.language = Lang::parse(value).code().to_string();
        }
        if let Some(engines) = body.get("engines").and_then(|value| match value {
            Json::Arr(items) => Some(items),
            _ => None,
        }) {
            for item in engines {
                let id = match item.get("id").and_then(|value| value.as_str()) {
                    Some(id) => id.to_string(),
                    None => continue,
                };
                let engine = match self.engines.iter_mut().find(|engine| engine.id == id) {
                    Some(engine) => engine,
                    None => continue,
                };
                if let Some(value) = item.get("label").and_then(|v| v.as_str()) {
                    if !value.trim().is_empty() {
                        engine.label = value.trim().to_string();
                    }
                }
                if let Some(value) = item.get("base_url").and_then(|v| v.as_str()) {
                    engine.base_url = value.trim().to_string();
                }
                if let Some(value) = item.get("model").and_then(|v| v.as_str()) {
                    engine.model = value.trim().to_string();
                }
                if let Some(value) = item.get("command").and_then(|v| v.as_str()) {
                    engine.command = value.trim().to_string();
                }
                if item.get("clear_key").and_then(|v| v.as_bool()).unwrap_or(false) {
                    engine.api_key.clear();
                }
                if let Some(value) = item.get("api_key").and_then(|v| v.as_str()) {
                    let value = value.trim();
                    if !value.is_empty() && value != "••••" {
                        engine.api_key = value.to_string();
                    }
                }
            }
        }
        Ok(())
    }

    pub fn to_file_json(&self) -> Json {
        Json::obj(vec![
            (
                "engines",
                Json::Arr(
                    self.engines
                        .iter()
                        .map(|engine| {
                            Json::obj(vec![
                                ("id", Json::str(engine.id.clone())),
                                ("label", Json::str(engine.label.clone())),
                                ("kind", Json::str(engine.kind.clone())),
                                ("base_url", Json::str(engine.base_url.clone())),
                                ("model", Json::str(engine.model.clone())),
                                ("api_key", Json::str(engine.api_key.clone())),
                                ("command", Json::str(engine.command.clone())),
                            ])
                        })
                        .collect(),
                ),
            ),
            ("active", Json::str(self.active.clone())),
            ("language", Json::str(self.language.clone())),
        ])
    }

    pub fn from_file_json(value: &Json) -> Settings {
        let mut settings = Settings::default();
        if let Some(active) = value.get("active").and_then(|v| v.as_str()) {
            if settings.get(active).is_some() {
                settings.active = active.to_string();
            }
        }
        if let Some(language) = value.get("language").and_then(|v| v.as_str()) {
            settings.language = Lang::parse(language).code().to_string();
        }
        if let Some(items) = value.get("engines").and_then(|v| match v {
            Json::Arr(items) => Some(items),
            _ => None,
        }) {
            for item in items {
                let id = match item.get("id").and_then(|v| v.as_str()) {
                    Some(id) => id.to_string(),
                    None => continue,
                };
                let engine = match settings.engines.iter_mut().find(|e| e.id == id) {
                    Some(engine) => engine,
                    None => continue,
                };
                if let Some(v) = item.get("label").and_then(|v| v.as_str()) {
                    engine.label = v.to_string();
                }
                if let Some(v) = item.get("kind").and_then(|v| v.as_str()) {
                    if v == "openai" || v == "anthropic" || v == "cli" {
                        engine.kind = v.to_string();
                    }
                }
                if let Some(v) = item.get("base_url").and_then(|v| v.as_str()) {
                    engine.base_url = v.to_string();
                }
                if let Some(v) = item.get("model").and_then(|v| v.as_str()) {
                    engine.model = v.to_string();
                }
                if let Some(v) = item.get("api_key").and_then(|v| v.as_str()) {
                    engine.api_key = v.to_string();
                }
                if let Some(v) = item.get("command").and_then(|v| v.as_str()) {
                    engine.command = v.to_string();
                }
            }
        }
        settings
    }
}

pub fn settings_path() -> PathBuf {
    home_dir().join(".webuild").join("settings.json")
}

pub fn home_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

/// Verifica se o executável do comando existe no PATH.
pub fn command_available(command: &str) -> bool {
    let first = command.split_whitespace().next().unwrap_or("");
    if first.is_empty() {
        return false;
    }
    let candidates = if cfg!(windows) {
        vec![format!("{}.exe", first), first.to_string()]
    } else {
        vec![first.to_string()]
    };
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            for candidate in &candidates {
                if dir.join(candidate).is_file() {
                    return true;
                }
            }
        }
    }
    false
}

pub fn load() -> Settings {
    let path = settings_path();
    let mut settings = match std::fs::read_to_string(&path) {
        Ok(text) => match webuild_core::json::parse(&text) {
            Ok(value) => Settings::from_file_json(&value),
            Err(_) => Settings::default(),
        },
        Err(_) => Settings::default(),
    };
    settings.apply_env_defaults();
    settings
}

impl Settings {
    /// Se a chave não estiver salva, usa a variável de ambiente correspondente.
    pub fn apply_env_defaults(&mut self) {
        for engine in &mut self.engines {
            if engine.has_key() {
                continue;
            }
            let var = match engine.id.as_str() {
                "deepseek" => "DEEPSEEK_API_KEY",
                "openrouter" => "OPENROUTER_API_KEY",
                "anthropic" => "ANTHROPIC_API_KEY",
                _ => continue,
            };
            if let Ok(value) = std::env::var(var) {
                let value = value.trim();
                if !value.is_empty() {
                    engine.api_key = value.to_string();
                }
            }
        }
    }
}

pub fn save(settings: &Settings) -> Result<()> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| Error::new(format!("não consegui criar {}: {}", parent.display(), e)))?;
    }
    std::fs::write(&path, settings.to_file_json().render())
        .map_err(|e| Error::new(format!("não consegui salvar configurações: {}", e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_tem_quatro_engines() {
        let settings = Settings::default();
        assert_eq!(settings.engines.len(), 4);
        assert!(settings.get("deepseek").is_some());
        assert!(settings.get("openrouter").is_some());
        assert!(settings.get("anthropic").is_some());
        assert!(settings.get("cli").is_some());
    }

    #[test]
    fn aplica_chave_e_nao_apaga_com_vazio() {
        let mut settings = Settings::default();
        let update = webuild_core::json::parse(
            r#"{"engines":[{"id":"deepseek","api_key":"sk-1234567890abcd"}]}"#,
        )
        .unwrap();
        settings.apply_update(&update).unwrap();
        assert_eq!(
            settings.get("deepseek").unwrap().api_key,
            "sk-1234567890abcd"
        );

        let empty_update =
            webuild_core::json::parse(r#"{"engines":[{"id":"deepseek","api_key":""}]}"#).unwrap();
        settings.apply_update(&empty_update).unwrap();
        assert_eq!(
            settings.get("deepseek").unwrap().api_key,
            "sk-1234567890abcd"
        );
    }

    #[test]
    fn mascara_chave_no_json_publico() {
        let mut settings = Settings::default();
        let update = webuild_core::json::parse(
            r#"{"engines":[{"id":"deepseek","api_key":"sk-1234567890abcd"}]}"#,
        )
        .unwrap();
        settings.apply_update(&update).unwrap();
        let public = settings.to_public_json().render();
        assert!(!public.contains("sk-1234567890abcd"));
        assert!(public.contains("abcd"));
        assert!(public.contains("\"has_key\":true"));
    }
}
