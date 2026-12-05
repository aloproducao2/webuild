//! Biblioteca do webuild: CLI, servidor local, motores, equipe e colaboração.
//!
//! O binário `webuild` usa esta biblioteca; o app desktop (`webuild-desktop`) também.

#![allow(dead_code)]

pub mod agent;
pub mod engine;
pub mod forge;
pub mod http;
pub mod providers;
pub mod rooms;
pub mod server;
pub mod settings;
pub mod setup;
pub mod team;
pub mod tunnel;
