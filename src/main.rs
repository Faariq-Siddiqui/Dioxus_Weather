mod app;
mod components;
mod styles;

use app::App;

fn main() {
    // Baked in at compile time from `.env` via build.rs (see RUST_LOG in
    // .env.example) — a browser has no process environment to read at
    // runtime, so this can't be `std::env::var`.
    let log_level = option_env!("RUST_LOG")
        .and_then(|v| v.parse::<log::LevelFilter>().ok())
        .unwrap_or(log::LevelFilter::Info);
    dioxus_logger::init(log_level).ok();

    dioxus::launch(App);
}
