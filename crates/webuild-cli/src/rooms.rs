//! Salas colaborativas (hub): estado em memória + persistência local.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use webuild_core::json::Json;

use crate::settings::home_dir;

const MAX_MESSAGES: usize = 300;
const MAX_TEXT: usize = 4000;

#[derive(Clone, Debug)]
pub struct Message {
    pub id: u64,
    pub author: String,
    pub text: String,
    pub kind: String, // guest | host | agent | system
    pub ts_ms: u128,
}

impl Message {
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("id", Json::Num(self.id as f64)),
            ("author", Json::str(self.author.clone())),
            ("text", Json::str(self.text.clone())),
            ("kind", Json::str(self.kind.clone())),
            ("ts_ms", Json::Num(self.ts_ms as f64)),
        ])
    }
}

#[derive(Clone, Debug)]
pub struct Room {
    pub id: String,
    pub project_path: String,
    pub project_name: String,
    pub project_summary: String,
    pub title: String,
    pub created_ms: u128,
    pub messages: Vec<Message>,
    pub gate_passed: Option<bool>,
    pub gate_summary: String,
}

impl Room {
    pub fn to_public_json(&self) -> Json {
        Json::obj(vec![
            ("id", Json::str(self.id.clone())),
            ("title", Json::str(self.title.clone())),
            ("project_name", Json::str(self.project_name.clone())),
            ("project_summary", Json::str(self.project_summary.clone())),
            ("created_ms", Json::Num(self.created_ms as f64)),
            (
                "message_count",
                Json::Num(self.messages.len() as f64),
            ),
            (
                "gate_passed",
                match self.gate_passed {
                    Some(passed) => Json::Bool(passed),
                    None => Json::Null,
                },
            ),
        ])
    }
}

#[derive(Default)]
pub struct RoomStore {
    pub rooms: Vec<Room>,
    next_id: u64,
}

impl RoomStore {
    pub fn load() -> RoomStore {
        let path = rooms_path();
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(_) => return RoomStore::default(),
        };
        let value = match webuild_core::json::parse(&text) {
            Ok(value) => value,
            Err(_) => return RoomStore::default(),
        };
        let items = match value.get("rooms").and_then(|v| match v {
            Json::Arr(items) => Some(items),
            _ => None,
        }) {
            Some(items) => items,
            None => return RoomStore::default(),
        };
        let mut rooms = Vec::new();
        for item in items {
            let id = item
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if id.is_empty() {
                continue;
            }
            let mut messages = Vec::new();
            if let Some(list) = item.get("messages").and_then(|v| match v {
                Json::Arr(items) => Some(items),
                _ => None,
            }) {
                for msg in list {
                    messages.push(Message {
                        id: msg.get("id").and_then(|v| v.as_i64()).unwrap_or(0) as u64,
                        author: msg
                            .get("author")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        text: msg
                            .get("text")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        kind: msg
                            .get("kind")
                            .and_then(|v| v.as_str())
                            .unwrap_or("guest")
                            .to_string(),
                        ts_ms: msg
                            .get("ts_ms")
                            .and_then(|v| v.as_f64())
                            .unwrap_or(0.0) as u128,
                    });
                }
            }
            rooms.push(Room {
                id,
                project_path: item
                    .get("project_path")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                project_name: item
                    .get("project_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("projeto")
                    .to_string(),
                project_summary: item
                    .get("project_summary")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                title: item
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Sala")
                    .to_string(),
                created_ms: item
                    .get("created_ms")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0) as u128,
                messages,
                gate_passed: item.get("gate_passed").and_then(|v| v.as_bool()),
                gate_summary: item
                    .get("gate_summary")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
            });
        }
        RoomStore { rooms, next_id: 1 }
    }

    pub fn save(&self) {
        let path = rooms_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let items: Vec<Json> = self
            .rooms
            .iter()
            .map(|room| {
                Json::obj(vec![
                    ("id", Json::str(room.id.clone())),
                    ("project_path", Json::str(room.project_path.clone())),
                    ("project_name", Json::str(room.project_name.clone())),
                    ("project_summary", Json::str(room.project_summary.clone())),
                    ("title", Json::str(room.title.clone())),
                    ("created_ms", Json::Num(room.created_ms as f64)),
                    ("gate_passed", match room.gate_passed {
                        Some(passed) => Json::Bool(passed),
                        None => Json::Null,
                    }),
                    ("gate_summary", Json::str(room.gate_summary.clone())),
                    (
                        "messages",
                        Json::Arr(room.messages.iter().map(|m| m.to_json()).collect()),
                    ),
                ])
            })
            .collect();
        let body = Json::obj(vec![("rooms", Json::Arr(items))]);
        let _ = std::fs::write(path, body.render());
    }

    pub fn create(
        &mut self,
        project_path: String,
        project_name: String,
        project_summary: String,
        title: String,
    ) -> Room {
        self.next_id = self.next_id.saturating_add(1);
        let room = Room {
            id: new_room_id(),
            project_path,
            project_name,
            project_summary,
            title,
            created_ms: now_ms(),
            messages: Vec::new(),
            gate_passed: None,
            gate_summary: String::new(),
        };
        self.rooms.push(room.clone());
        self.save();
        room
    }

    pub fn get(&self, id: &str) -> Option<&Room> {
        self.rooms.iter().find(|room| room.id == id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Room> {
        self.rooms.iter_mut().find(|room| room.id == id)
    }

    pub fn remove(&mut self, id: &str) {
        self.rooms.retain(|room| room.id != id);
        self.save();
    }

    pub fn add_message(
        &mut self,
        id: &str,
        author: &str,
        text: &str,
        kind: &str,
    ) -> Option<Message> {
        let room = self.get_mut(id)?;
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        let text: String = text.chars().take(MAX_TEXT).collect();
        let author: String = author.trim().chars().take(40).collect();
        let message = Message {
            id: room.messages.last().map(|m| m.id + 1).unwrap_or(1),
            author: if author.is_empty() {
                "Convidado".to_string()
            } else {
                author
            },
            text,
            kind: kind.to_string(),
            ts_ms: now_ms(),
        };
        room.messages.push(message.clone());
        if room.messages.len() > MAX_MESSAGES {
            let overflow = room.messages.len() - MAX_MESSAGES;
            room.messages.drain(0..overflow);
        }
        self.save();
        Some(message)
    }

    pub fn set_gate(&mut self, id: &str, passed: bool, summary: String) {
        if let Some(room) = self.get_mut(id) {
            room.gate_passed = Some(passed);
            room.gate_summary = summary;
            self.save();
        }
    }
}

fn rooms_path() -> PathBuf {
    home_dir().join(".webuild").join("rooms.json")
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn new_room_id() -> String {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mixed = stamp ^ ((std::process::id() as u128) << 32) ^ 0x9e3779b97f4a7c15;
    let alphabet = b"abcdefghijkmnpqrstuvwxyz23456789";
    let mut value = mixed;
    let mut out = String::new();
    for _ in 0..8 {
        out.push(alphabet[(value % alphabet.len() as u128) as usize] as char);
        value /= alphabet.len() as u128;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cria_adiciona_e_serializa() {
        let mut store = RoomStore::default();
        let room = store.create(
            "D:/proj".to_string(),
            "Proj".to_string(),
            "Resumo".to_string(),
            "Sala de teste".to_string(),
        );
        assert_eq!(room.id.len(), 8);
        let message = store
            .add_message(&room.id, "Ana", "oi", "guest")
            .expect("mensagem");
        assert_eq!(message.id, 1);
        let snapshot = store.get(&room.id).unwrap().to_public_json().render();
        assert!(snapshot.contains("Sala de teste"));
        assert!(snapshot.contains("\"gate_passed\":null"));
    }

    #[test]
    fn ignora_mensagem_vazia() {
        let mut store = RoomStore::default();
        let room = store.create(
            "D:/p".to_string(),
            "P".to_string(),
            "".to_string(),
            "S".to_string(),
        );
        assert!(store.add_message(&room.id, "x", "   ", "guest").is_none());
    }
}
