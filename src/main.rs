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

    // #[cfg(feature = "server")]
    // dioxus::serve(|| async move {
    //     use std::sync::Arc;

    //     use crate::server::ServerState;

    //     let server_state = ServerState::new().await;
    //     let router = dioxus::server::router(App).server_c;
    //     Ok(router)
    // });

    // #[cfg(not(feature = "server"))]
    dioxus::launch(App);
}
