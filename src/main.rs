pub mod api;
pub mod client;
pub mod components;
pub mod models;

#[cfg(feature = "server")]
pub mod server;

use crate::components::App;
use dioxus::logger::tracing::Level;

fn main() {
    #[cfg(feature = "server")]
    dotenvy::dotenv().expect("Failed to load .env");
    dioxus::logger::init(Level::INFO).expect("logger failed to init");
    dioxus::launch(App);
}
