//! webuild app — janela nativa (WebView2) com splash e servidor embutido.
//!
//! É o "programa de verdade": abre uma janela, mostra o status de inicialização,
//! sobe o servidor local em uma thread e carrega a interface dentro da própria janela.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use wry::WebViewBuilder;

use webuild_cli::server::{self, ServerConfig};

const SPLASH: &str = include_str!("splash.html");

enum UserEvent {
    Ready(String),
    Failed(String),
}

fn main() {
    if let Err(error) = run() {
        eprintln!("webuild-app: {}", error);
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title("webuild — estúdio de apps")
        .with_inner_size(LogicalSize::new(1320.0, 860.0))
        .with_min_inner_size(LogicalSize::new(960.0, 600.0))
        .build(&event_loop)?;

    let webview = WebViewBuilder::new()
        .with_html(SPLASH)
        .with_devtools(cfg!(debug_assertions))
        .with_new_window_req_handler(|_url, _features| wry::NewWindowResponse::Allow)
        .build(&window)?;

    let proxy = event_loop.create_proxy();

    // Sobe o servidor local e avisa a janela quando estiver pronto.
    thread::spawn(move || {
        let port = pick_port();
        let root = default_root();
        let config = ServerConfig {
            root,
            port,
            open_browser: false,
        };
        thread::spawn(move || {
            if let Err(error) = server::serve(config) {
                eprintln!("servidor: {}", error);
            }
        });

        let started = Instant::now();
        let address = SocketAddr::from(([127, 0, 0, 1], port));
        loop {
            if TcpStream::connect_timeout(&address, Duration::from_millis(250)).is_ok() {
                let _ = proxy.send_event(UserEvent::Ready(format!(
                    "http://127.0.0.1:{}/",
                    port
                )));
                return;
            }
            if started.elapsed() > Duration::from_secs(40) {
                let _ = proxy.send_event(UserEvent::Failed(format!(
                    "O servidor local não iniciou na porta {}. Outro programa pode estar usando essa porta.",
                    port
                )));
                return;
            }
            thread::sleep(Duration::from_millis(150));
        }
    });

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::Ready(url)) => {
                window.set_title("webuild — rodando");
                let _ = webview.load_url(&url);
            }
            Event::UserEvent(UserEvent::Failed(message)) => {
                window.set_title("webuild — erro ao iniciar");
                let script = format!(
                    "document.getElementById('status').textContent = 'Não consegui iniciar o webuild.';\
                     document.getElementById('spinner').style.display = 'none';\
                     const box = document.getElementById('errbox');\
                     box.classList.add('show');\
                     box.textContent = {};",
                    json_string(&message)
                );
                let _ = webview.evaluate_script(&script);
            }
            _ => {}
        }
    });
}

/// Escolhe uma porta livre a partir de 4317.
fn pick_port() -> u16 {
    for port in 4317..=4350 {
        if TcpListener::bind(("127.0.0.1", port)).is_ok() {
            return port;
        }
    }
    4317
}

/// Pasta de projetos: pasta atual, ou a raiz do repositório quando o exe está em `dist/`.
fn default_root() -> PathBuf {
    if let Ok(current) = std::env::current_dir() {
        if current.join("webuild.toml").is_file() {
            return current;
        }
        if current.join("webuild-skills").is_dir() {
            return current;
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent().map(PathBuf::from);
        for _ in 0..3 {
            let Some(candidate) = dir else { break };
            if candidate.join("webuild-skills").is_dir() || candidate.join("crates").is_dir() {
                return candidate;
            }
            dir = candidate.parent().map(PathBuf::from);
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn json_string(text: &str) -> String {
    let escaped = text
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "");
    format!("\"{}\"", escaped)
}
