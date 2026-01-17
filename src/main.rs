pub mod api;
pub mod client;
pub mod components;
pub mod models;

#[cfg(feature = "server")]
pub mod server;

use crate::components::App;
#[cfg(feature = "server")]
use dioxus::core::LaunchConfig;
use dioxus::fullstack::set_server_url;
use dioxus::logger::tracing::Level;
use dioxus::prelude::*;

fn main() {
    #[cfg(feature = "server")]
    dotenvy::dotenv().expect("Failed to load .env");

    // #[cfg(not(feature = "server"))]
    set_server_url("https://yapper.gridbang.eu");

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

    // #[cfg(feature = "server")]
    // LaunchBuilder::server()
    //     .with_cfg(
    //         server!
    //     )
    //     .launch(App);
}
