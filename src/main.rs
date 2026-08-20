mod app;
mod components;
mod styles;

use app::App;

fn main() {
    dotenvy::dotenv().ok();
    dioxus_logger::init(log::LevelFilter::Info).ok();
    dioxus::launch(App);
}
