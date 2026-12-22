#![allow(non_snake_case)]
#![allow(unused_imports)]

use dioxus::prelude::*;
use dioxus_logger::tracing::{Level, info};

mod integrations;
mod components;

static CSS: Asset = asset!("/assets/styles/main.css");
static FAVICON: Asset = asset!("/assets/favicon.ico");

#[derive(Clone, Routable, Debug, PartialEq)]
enum Route {
    #[route("/")]
    About {},
    #[route("/repositories")]
    Repositories {},
    #[route("/blog")]
    BlogList {},
    #[route("/blog/:slug")]
    BlogPost { slug: String },
    #[route("/games")]
    GamesPage {},
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

fn main() {
    dioxus_logger::init(Level::INFO).expect("failed to init logger");
    launch(App);
}

fn App() -> Element {
    rsx! {
        document::Stylesheet { href: CSS }
        document::Link { rel: "icon", r#type: "image/x-icon", href: FAVICON }
        Router::<Route> {}
    }
}

#[component]
fn About() -> Element {
    rsx! {
        components::navbar::NavBar {}
        div { class: "page-content",
            components::about::About {}
        }
    }
}

#[component]
fn Repositories() -> Element {
    rsx! {
        components::navbar::NavBar {}
        div { class: "page-content",
            components::repositories::Repositories {}
        }
    }
}

#[component]
fn BlogList() -> Element {
    rsx! {
        components::navbar::NavBar {}
        div { class: "page-content",
            components::blog::BlogList {}
        }
    }
}

#[component]
fn BlogPost(slug: String) -> Element {
    rsx! {
        components::navbar::NavBar {}
        div { class: "page-content",
            components::blog::BlogPost { slug }
        }
    }
}

#[component]
fn GamesPage() -> Element {
    rsx! {
        components::navbar::NavBar {}
        div { class: "page-content",
            components::games::GamesContent {}
        }
    }
}

#[component]
fn NotFound(segments: Vec<String>) -> Element {
    let path = format!("/{}", segments.join("/"));
    rsx! {
        components::navbar::NavBar {}
        div { class: "page-content",
            div { class: "not-found",
                h1 { "404" }
                p { "The page " span { class: "not-found-path", "{path}" } " doesn't exist." }
                Link { to: Route::About {}, class: "not-found-link", "← Back to home" }
            }
        }
    }
}
