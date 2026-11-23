//! Túnel público temporário com Cloudflare (`cloudflared tunnel --url`).

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

use webuild_core::{Error, Result};

pub struct Tunnel {
    pub child: Child,
    pub url: String,
    pub started_ms: u128,
}

impl Tunnel {
    pub fn stop(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Procura o cloudflared no PATH e em `~/.webuild/bin`.
pub fn find_cloudflared() -> Option<PathBuf> {
    let exe = if cfg!(windows) {
        "cloudflared.exe"
    } else {
        "cloudflared"
    };
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            let candidate = dir.join(exe);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    let local = crate::settings::home_dir().join(".webuild").join("bin").join(exe);
    if local.is_file() {
        return Some(local);
    }
    None
}

/// Inicia um túnel rápido e devolve a URL pública.
pub fn start(port: u16, timeout: Duration) -> Result<Tunnel> {
    let binary = find_cloudflared().ok_or_else(|| {
        Error::new(
            "cloudflared não encontrado. Baixe em https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/downloads/ \
             e coloque em ~/.webuild/bin/ (ou instale no PATH).",
        )
    })?;

    let mut child = Command::new(&binary)
        .args([
            "tunnel",
            "--url",
            &format!("http://127.0.0.1:{}", port),
            "--no-autoupdate",
            "--protocol",
            "http2",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Error::new(format!("não consegui executar cloudflared: {}", e)))?;

    let (tx, rx) = channel::<String>();
    let mut logs: Vec<String> = Vec::new();

    if let Some(stderr) = child.stderr.take() {
        let tx = tx.clone();
        thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines().map_while(|line| line.ok()) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
    }
    if let Some(stdout) = child.stdout.take() {
        let tx = tx.clone();
        thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(|line| line.ok()) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
    }
    drop(tx);

    let started = Instant::now();
    let mut url: Option<String> = None;
    while started.elapsed() < timeout {
        match rx.recv_timeout(Duration::from_millis(400)) {
            Ok(line) => {
                if let Some(found) = extract_tunnel_url(&line) {
                    url = Some(found);
                    break;
                }
                logs.push(line);
                if logs.len() > 60 {
                    logs.remove(0);
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }

    match url {
        Some(url) => Ok(Tunnel {
            child,
            url,
            started_ms: now_ms(),
        }),
        None => {
            let _ = child.kill();
            let _ = child.wait();
            let tail = logs
                .iter()
                .rev()
                .take(8)
                .cloned()
                .collect::<Vec<String>>()
                .into_iter()
                .rev()
                .collect::<Vec<String>>()
                .join("\n");
            Err(Error::new(format!(
                "o túnel não ficou pronto a tempo. Últimas linhas do cloudflared:\n{}",
                tail
            )))
        }
    }
}

/// Extrai `https://*.trycloudflare.com` de uma linha do cloudflared.
pub fn extract_tunnel_url(line: &str) -> Option<String> {
    let start = line.find("https://")?;
    let rest = &line[start..];
    let end = rest
        .find(|c: char| c.is_whitespace() || c == '"' || c == '>' || c == ')' || c == ',')
        .unwrap_or(rest.len());
    let candidate = &rest[..end];
    if candidate.contains("trycloudflare.com") {
        Some(candidate.to_string())
    } else {
        None
    }
}

fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extrai_url_do_log() {
        let line = "2026-11-23T04:00:00Z INF |  https://abc-123-def.trycloudflare.com  |";
        assert_eq!(
            extract_tunnel_url(line).as_deref(),
            Some("https://abc-123-def.trycloudflare.com")
        );
    }

    #[test]
    fn ignora_linhas_sem_url_publica() {
        assert!(extract_tunnel_url("INF Starting tunnel").is_none());
        assert!(extract_tunnel_url("https://api.cloudflare.com/x").is_none());
    }
}
