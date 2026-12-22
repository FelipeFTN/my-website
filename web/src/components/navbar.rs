#![allow(non_snake_case)]

use dioxus::prelude::*;
use crate::Route;

static GITHUB_ICON:    Asset = asset!("/assets/github.svg");
static INSTAGRAM_ICON: Asset = asset!("/assets/instagram.svg");
static LINKEDIN_ICON:  Asset = asset!("/assets/linkedin.svg");

#[component]
pub fn NavBar() -> Element {
    let route: Route = use_route::<Route>();
    let blog_active = matches!(route, Route::BlogList {} | Route::BlogPost { .. });

    rsx! {
        nav { class: "navbar",
            div { class: "navbar-container",
                div { class: "navbar-brand",
                    Link { to: Route::About {},
                        div { class: "brand-content",
                            div { class: "brand-avatar-wrap",
                                img {
                                    src: "https://avatars.githubusercontent.com/u/80127749?v=4",
                                    class: "brand-avatar",
                                    alt: "Felipe Tenório"
                                }
                                svg {
                                    class: "brand-avatar-ring",
                                    view_box: "0 0 56 56",
                                    "aria-hidden": "true",
                                    defs {
                                        linearGradient {
                                            id: "avatar-ring-grad",
                                            x1: "0%",
                                            y1: "0%",
                                            x2: "100%",
                                            y2: "100%",
                                            stop { offset: "0%", stop_color: "#cba6f7" }
                                            stop { offset: "50%", stop_color: "#89b4fa" }
                                            stop { offset: "100%", stop_color: "#94e2d5" }
                                        }
                                    }
                                    path {
                                        d: "M52.5 28.0 L53.2 29.7 L53.7 31.4 L53.6 33.1 L53.0 34.7 L52.0 36.1 L50.6 37.4 L49.3 38.5 L48.0 39.6 L47.0 40.7 L46.3 42.1 L45.8 43.6 L45.3 45.3 L44.7 47.0 L43.8 48.5 L42.5 49.7 L40.9 50.4 L39.2 50.7 L37.4 50.6 L35.6 50.4 L34.0 50.3 L32.5 50.5 L31.0 50.9 L29.6 51.6 L28.0 52.5 L26.3 53.2 L24.6 53.7 L22.9 53.6 L21.3 53.0 L19.9 52.0 L18.6 50.6 L17.5 49.3 L16.4 48.0 L15.3 47.0 L13.9 46.3 L12.4 45.8 L10.7 45.3 L9.0 44.7 L7.5 43.8 L6.3 42.5 L5.6 40.9 L5.3 39.2 L5.4 37.4 L5.6 35.6 L5.7 34.0 L5.5 32.5 L5.1 31.0 L4.4 29.6 L3.5 28.0 L2.8 26.3 L2.3 24.6 L2.4 22.9 L3.0 21.3 L4.0 19.9 L5.4 18.6 L6.7 17.5 L8.0 16.4 L9.0 15.3 L9.7 13.9 L10.2 12.4 L10.7 10.7 L11.3 9.0 L12.2 7.5 L13.5 6.3 L15.1 5.6 L16.8 5.3 L18.6 5.4 L20.4 5.6 L22.0 5.7 L23.5 5.5 L25.0 5.1 L26.4 4.4 L28.0 3.5 L29.7 2.8 L31.4 2.3 L33.1 2.4 L34.7 3.0 L36.1 4.0 L37.4 5.4 L38.5 6.7 L39.6 8.0 L40.7 9.0 L42.1 9.7 L43.6 10.2 L45.3 10.7 L47.0 11.3 L48.5 12.2 L49.7 13.5 L50.4 15.1 L50.7 16.8 L50.6 18.6 L50.4 20.4 L50.3 22.0 L50.5 23.5 L50.9 25.0 L51.6 26.4 Z",
                                        fill: "none",
                                        stroke: "url(#avatar-ring-grad)",
                                        stroke_width: "2",
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round"
                                    }
                                }
                            }
                            div {
                                span { class: "brand-name", "Felipe Tenório" }
                                span { class: "brand-role", "Software Engineer" }
                            }
                        }
                    }
                }
                ul { class: "navbar-links",
                    li {
                        Link {
                            to: Route::About {},
                            class: "nav-link",
                            active_class: "nav-active",
                            "About"
                        }
                    }
                    li {
                        Link {
                            to: Route::Repositories {},
                            class: "nav-link",
                            active_class: "nav-active",
                            "Repositories"
                        }
                    }
                    li {
                        Link {
                            to: Route::BlogList {},
                            class: if blog_active { "nav-link nav-active" } else { "nav-link" },
                            "Blog"
                        }
                    }
                    li {
                        Link {
                            to: Route::GamesPage {},
                            class: "nav-link",
                            active_class: "nav-active",
                            "Games"
                        }
                    }
                }
                div { class: "navbar-social",
                    a { href: "https://github.com/FelipeFTN", target: "_blank", rel: "noopener noreferrer", class: "social-link",
                        img { src: GITHUB_ICON, alt: "GitHub", class: "social-icon" }
                    }
                    a { href: "https://www.instagram.com/felipeftn/", target: "_blank", rel: "noopener noreferrer", class: "social-link",
                        img { src: INSTAGRAM_ICON, alt: "Instagram", class: "social-icon" }
                    }
                    a { href: "https://www.linkedin.com/in/felipeftn/", target: "_blank", rel: "noopener noreferrer", class: "social-link",
                        img { src: LINKEDIN_ICON, alt: "LinkedIn", class: "social-icon" }
                    }
                }
            }
        }
    }
}
