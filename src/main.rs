use std::{process::exit, sync::OnceLock};

use log::error;
use ratatui;
use tokio::{runtime::Runtime, sync::mpsc};

use crate::{
    app::{
        app::App,
        ds::ThreadMessage
    }, config::config::SentinelConfig, natpmpc::worker
};

mod app;
mod config;
mod coordinator;
mod natpmpc;
mod socket;

fn runtime() -> &'static Runtime {
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| Runtime::new().expect("Setting up tokio runtime must succeed."))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let file = std::fs::File::create("sentinel.log").unwrap();
    env_logger::Builder::from_env(env_logger::Env::default()
        .default_filter_or("sentinel=debug"))
        .target(env_logger::Target::Pipe(Box::new(file)))
        .init();

    let Ok(config) = SentinelConfig::load_or_default() else {
        error!("Exiting.");
        exit(1)
    };

    let (app_tx, app_rx) = mpsc::unbounded_channel::<ThreadMessage>();
    let (nat_tx, nat_rx) = mpsc::unbounded_channel::<ThreadMessage>();

    runtime().spawn(async move {
        worker::thread_np(nat_rx, app_tx, config);
    });

    let mut terminal = ratatui::init();

    let mut app = App::default();
    let app_result = app.run(&mut terminal, nat_tx, app_rx).await;

    ratatui::restore();

    app_result
}
