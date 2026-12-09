#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::format_collect,
    clippy::items_after_statements,
    clippy::large_futures,
    clippy::manual_let_else,
    clippy::match_same_arms,
    clippy::needless_pass_by_value,
    clippy::struct_excessive_bools,
    clippy::too_many_lines,
    clippy::unnecessary_wraps,
    clippy::unused_self,
    clippy::used_underscore_binding
)]

mod acl;
mod app;
mod config;
mod core;
mod cose;
mod dispatch;
mod doc_link;
mod editor;
mod eval;
mod gateway;
mod help;
mod http;
mod hud;
mod i18n;
mod identity;
mod inbox_poll;
mod input;
mod ipfs;
mod landing;
mod mailbox;
mod messages;
mod parser;
mod profile_crypto;
mod qr;
mod reply_handlers;
mod scheme;
mod screensaver;
mod secret;
mod startup;
mod state;
mod terminal;
mod transport;

fn init_logging() {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = console_log::init_with_level(log::Level::Info);
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = env_logger::try_init();
    }
}

/// Change the active log level at runtime.  Valid values (case-insensitive):
/// `trace`, `debug`, `info`, `warn`, `error`, `off`.
/// Unknown strings are silently ignored.
pub(crate) fn apply_log_level(level: &str) {
    let filter = match level.to_lowercase().as_str() {
        "trace" => log::LevelFilter::Trace,
        "debug" => log::LevelFilter::Debug,
        "info" => log::LevelFilter::Info,
        "warn" | "warning" => log::LevelFilter::Warn,
        "error" => log::LevelFilter::Error,
        "off" => log::LevelFilter::Off,
        _ => return,
    };
    log::set_max_level(filter);
}

fn main() {
    init_logging();
    console_error_panic_hook::set_once();
    wasm_bindgen_futures::spawn_local(async {
        i18n::init_from_browser().await;
        gateway::init_from_environment();
        ipfs::preload_public_shim();
        leptos::mount::mount_to_body(app::App);
    });
}
