//! Transporte HTTP mínimo via `curl` (sem dependências de TLS no Rust).

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use webuild_core::{Error, Result};

static COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub struct Response {
    pub status: u16,
    pub body: String,
}

fn curl_bin() -> &'static str {
    if cfg!(windows) {
        "curl.exe"
    } else {
        "curl"
    }
}

fn clean_header(value: &str) -> String {
    value.replace(['\r', '\n'], " ")
}

fn temp_paths() -> Result<(PathBuf, PathBuf, PathBuf, PathBuf)> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join("webuild-http");
    std::fs::create_dir_all(&dir)
        .map_err(|e| Error::new(format!("não consegui criar temp: {}", e)))?;
    let base = dir.join(format!("{}-{}-{}", std::process::id(), stamp, n));
    let headers = base.with_extension("headers");
    let body = base.with_extension("body.json");
    let out = base.with_extension("out.json");
    Ok((headers, body, out, base))
}

/// Faz POST de JSON e devolve o corpo completo (sem streaming).
pub fn post_json(
    url: &str,
    headers: &[(&str, String)],
    body: &str,
    timeout_secs: u64,
) -> Result<Response> {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(Error::new(format!("URL inválida: {}", url)));
    }
    let (headers_path, body_path, out_path, base) = temp_paths()?;

    let mut header_text = String::new();
    for (name, value) in headers {
        header_text.push_str(&format!("{}: {}\n", clean_header(name), clean_header(value)));
    }
    std::fs::write(&headers_path, header_text)
        .map_err(|e| Error::new(format!("não consegui gravar headers: {}", e)))?;
    std::fs::write(&body_path, body)
        .map_err(|e| Error::new(format!("não consegui gravar corpo: {}", e)))?;

    let header_arg = format!("@{}", headers_path.display());
    let body_arg = format!("@{}", body_path.display());
    let out_arg = out_path.display().to_string();

    let result = Command::new(curl_bin())
        .args([
            "-sS",
            "--connect-timeout",
            "20",
            "--max-time",
            &timeout_secs.to_string(),
            "-X",
            "POST",
            url,
            "-H",
            &header_arg,
            "--data-binary",
            &body_arg,
            "-o",
            &out_arg,
            "-w",
            "%{http_code}",
        ])
        .output()
        .map_err(|e| Error::new(format!("não consegui executar curl: {}", e)))?;

    let status_text = String::from_utf8_lossy(&result.stdout);
    let status: u16 = status_text
        .lines()
        .next()
        .and_then(|line| line.trim().parse().ok())
        .unwrap_or(0);
    let body_text = std::fs::read_to_string(&out_path).unwrap_or_default();
    let stderr = String::from_utf8_lossy(&result.stderr).to_string();

    for path in [headers_path, body_path, out_path] {
        let _ = std::fs::remove_file(path);
    }
    let _ = std::fs::remove_file(base.with_extension("headers.tmp"));

    if !result.status.success() && status == 0 {
        return Err(Error::new(format!(
            "curl falhou: {}",
            stderr.lines().next().unwrap_or("erro desconhecido")
        )));
    }
    Ok(Response {
        status,
        body: body_text,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    fn mock_server(status: u16, body: &'static str) -> u16 {
        let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind");
        let port = listener.local_addr().unwrap().port();
        thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 65536];
                let _ = stream.read(&mut buf);
                let response = format!(
                    "HTTP/1.1 {} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    status,
                    body.len(),
                    body
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        port
    }

    #[test]
    fn post_json_funciona_contra_servidor_local() {
        let port = mock_server(200, r#"{"ok":true}"#);
        let url = format!("http://127.0.0.1:{}/v1/chat", port);
        let response = post_json(
            &url,
            &[("content-type", "application/json".to_string())],
            r#"{"teste":1}"#,
            20,
        )
        .expect("post");
        assert_eq!(response.status, 200);
        assert!(response.body.contains("\"ok\""));
    }

    #[test]
    fn post_json_reporta_erro_http() {
        let port = mock_server(401, r#"{"error":"sem chave"}"#);
        let url = format!("http://127.0.0.1:{}/v1/chat", port);
        let response = post_json(&url, &[], "{}", 20).expect("post");
        assert_eq!(response.status, 401);
        assert!(response.body.contains("sem chave"));
    }
}
