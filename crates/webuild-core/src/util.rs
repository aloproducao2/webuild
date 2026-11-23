//! Utilidades: execução de comandos com timeout, tokenização e truncamento.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::error::{Error, Result};

/// Converte um caminho para exibição: sem o prefixo verbatim do Windows e com `/`.
pub fn display_path(path: &Path) -> String {
    let raw = path.to_string_lossy().to_string();
    let cleaned = if let Some(rest) = raw.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{}", rest)
    } else if let Some(rest) = raw.strip_prefix(r"\\?\") {
        rest.to_string()
    } else {
        raw
    };
    cleaned.replace('\\', "/")
}

/// Resultado de um comando externo.
#[derive(Debug, Clone, Default)]
pub struct CmdResult {
    pub code: Option<i32>,
    pub success: bool,
    pub timed_out: bool,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: u128,
}

/// Divide uma linha de comando respeitando aspas duplas e simples.
pub fn split_command(command: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for c in command.chars() {
        if escaped {
            current.push(c);
            escaped = false;
            continue;
        }
        match c {
            '\\' if quote.is_some() => escaped = true,
            '"' | '\'' => {
                if quote == Some(c) {
                    quote = None;
                } else if quote.is_none() {
                    quote = Some(c);
                } else {
                    current.push(c);
                }
            }
            c if c.is_whitespace() && quote.is_none() => {
                if !current.is_empty() {
                    args.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        args.push(current);
    }
    args
}

/// Roda um comando (string) no diretório informado, com timeout.
pub fn run_command(command: &str, cwd: &Path, timeout: Duration) -> Result<CmdResult> {
    let args = split_command(command);
    if args.is_empty() {
        return Err(Error::new("comando vazio"));
    }
    run_args(&args, cwd, timeout)
}

pub fn run_args(args: &[String], cwd: &Path, timeout: Duration) -> Result<CmdResult> {
    let start = Instant::now();
    let mut child = Command::new(&args[0])
        .args(&args[1..])
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Error::new(format!("não consegui executar `{}`: {}", args[0], e)))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let out_handle = stdout.map(|pipe| {
        thread::spawn(move || {
            let mut buf = Vec::new();
            let mut pipe = pipe;
            let _ = pipe.read_to_end(&mut buf);
            String::from_utf8_lossy(&buf).to_string()
        })
    });
    let err_handle = stderr.map(|pipe| {
        thread::spawn(move || {
            let mut buf = Vec::new();
            let mut pipe = pipe;
            let _ = pipe.read_to_end(&mut buf);
            String::from_utf8_lossy(&buf).to_string()
        })
    });

    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {
                if start.elapsed() > timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    timed_out = true;
                    break None;
                }
                thread::sleep(Duration::from_millis(50));
            }
            Err(_) => {
                let _ = child.kill();
                break None;
            }
        }
    };

    let stdout = out_handle
        .and_then(|h| h.join().ok())
        .unwrap_or_default();
    let stderr = err_handle
        .and_then(|h| h.join().ok())
        .unwrap_or_default();

    let code = status.and_then(|s| s.code());
    Ok(CmdResult {
        code,
        success: code == Some(0) && !timed_out,
        timed_out,
        stdout,
        stderr,
        duration_ms: start.elapsed().as_millis(),
    })
}

/// Trunca um texto em `max` caracteres, adicionando indicador.
pub fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max).collect();
    out.push_str("\n… (truncado)");
    out
}

/// Junta stdout e stderr para exibição.
pub fn combined_output(result: &CmdResult, max: usize) -> String {
    let mut out = String::new();
    if !result.stdout.trim().is_empty() {
        out.push_str(&result.stdout);
    }
    if !result.stderr.trim().is_empty() {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&result.stderr);
    }
    truncate(out.trim_end(), max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separa_com_aspas() {
        assert_eq!(
            split_command("claude -p \"olá mundo\" --flag"),
            vec!["claude", "-p", "olá mundo", "--flag"]
        );
    }

    #[test]
    fn trunca_texto() {
        assert_eq!(truncate("abcdef", 3), "abc\n… (truncado)");
        assert_eq!(truncate("abc", 3), "abc");
    }
}
