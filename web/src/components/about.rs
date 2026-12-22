#![allow(non_snake_case)]

use dioxus::prelude::*;

static GITHUB_ICON: Asset = asset!("/assets/github.svg");
static EMAIL_ICON: Asset = asset!("/assets/email.svg");
static INSTAGRAM_ICON: Asset = asset!("/assets/instagram.svg");
static ELEMENT_ICON: Asset = asset!("/assets/element.svg");

#[component]
pub fn About() -> Element {
    rsx! {
        div { class: "about-page fade-in",
            // Hero
            div { class: "hero",
                img {
                    src: "https://avatars.githubusercontent.com/u/80127749?v=4",
                    class: "hero-avatar",
                    alt: "Felipe Tenório"
                }
                div { class: "hero-info",
                    h1 { "Felipe Tenório" }
                    p { class: "hero-title", "Software Engineer" }
                    div { class: "hero-social",
                        a {
                            href: "https://github.com/FelipeFTN",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            class: "hero-link",
                            span { class: "social-icon", style: "mask-image: url({GITHUB_ICON}); -webkit-mask-image: url({GITHUB_ICON});" }
                            "GitHub"
                        }
                        a {
                            href: "mailto:FelipeFTN@protonmail.com",
                            class: "hero-link",
                            span { class: "social-icon", style: "mask-image: url({EMAIL_ICON}); -webkit-mask-image: url({EMAIL_ICON});" }
                            "Email"
                        }
                        a {
                            href: "https://instagram.com/_felipeftn",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            class: "hero-link",
                            span { class: "social-icon", style: "mask-image: url({INSTAGRAM_ICON}); -webkit-mask-image: url({INSTAGRAM_ICON});" }
                            "Instagram"
                        }
                        a {
                            href: "https://matrix.to/#/@felipeftn:matrix.org",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            class: "hero-link",
                            span { class: "social-icon", style: "mask-image: url({ELEMENT_ICON}); -webkit-mask-image: url({ELEMENT_ICON});" }
                            "Matrix"
                        }
                    }
                }
            }

            // About section
            section { class: "about-section",
                h2 { class: "section-title", "// about" }
                div { class: "about-text",
                    p {
                        "Software Engineer with a deep obsession for systems programming, low-level computing, and building "
                        "things that are fast, reliable, and elegant. I spend a lot of my time at the intersection of "
                        "hardware and software, from reading kernel source code and writing assembly routines to building "
                        "scalable cloud-native backends in Go and Rust."
                    }
                    p {
                        "I got into low-level stuff out of curiosity, wanted to understand what was actually happening under the abstractions. "
                        "That rabbit hole never really ended. Now I write assembly when I want to understand something, read kernel source when "
                        "I'm debugging weird behavior, and generally can't look at a C pointer without thinking about what the allocator is doing."
                    }
                    p {
                        "Active open-source contributor with accepted patches to dunst (C, lightweight notification daemon), "
                        "GNOME (modules and documentation), and various Linux projects. Advanced Arch Linux user, minimalist, "
                        "highly customized environment with tiling WMs, custom keybindings, and a Neovim setup that would make "
                        "your IDE jealous. Away from the terminal I play pipe organ for a choir, and I still love writing code "
                        "by hand as a hobby, without leaning on AI for everything."
                    }
                }
            }

            // Expertise section
            section { class: "expertise-section",
                h2 { class: "section-title", "// expertise" }
                div { class: "expertise-grid",
                    ExpertiseCard {
                        icon: "⚙️",
                        title: "Systems & Low-Level",
                        tags: vec![
                            "Assembly (x86/ARM)".to_string(), "C/C++".to_string(),
                            "Memory Management".to_string(), "Stack & Heap internals".to_string(),
                            "Kernel development".to_string(), "Process & Thread models".to_string(),
                            "ELF/PE binary formats".to_string(), "Reverse Engineering".to_string(),
                        ]
                    }
                    ExpertiseCard {
                        icon: "🦀",
                        title: "Languages",
                        tags: vec![
                            "Rust".to_string(), "Go".to_string(), "C/C++".to_string(),
                            "Zig".to_string(), "Python".to_string(), "TypeScript/JavaScript".to_string(),
                            "Java".to_string(), "Dart/Flutter".to_string(), "Assembly".to_string(),
                        ]
                    }
                    ExpertiseCard {
                        icon: "☁️",
                        title: "Cloud & Backend",
                        tags: vec![
                            "AWS (Lambda, DynamoDB, Aurora)".to_string(),
                            "ECS/EC2, S3, CloudFront".to_string(),
                            "API Gateway".to_string(), "Microservices".to_string(),
                            "REST/GraphQL".to_string(), "Clean Architecture".to_string(),
                            "TDD".to_string(), "CI/CD".to_string(),
                        ]
                    }
                    ExpertiseCard {
                        icon: "📊",
                        title: "Data & ML",
                        tags: vec![
                            "Databricks".to_string(), "Apache Spark".to_string(),
                            "Delta Live Tables".to_string(), "MLflow".to_string(),
                            "Pandas/NumPy/Scikit-learn".to_string(), "ETL pipelines".to_string(),
                            "Delta Lake".to_string(),
                        ]
                    }
                    ExpertiseCard {
                        icon: "🗄️",
                        title: "Databases",
                        tags: vec![
                            "MySQL".to_string(), "SQL Server".to_string(),
                            "DynamoDB".to_string(), "Aurora PostgreSQL".to_string(),
                        ]
                    }
                    ExpertiseCard {
                        icon: "🐧",
                        title: "Open Source & Linux",
                        tags: vec![
                            "Arch Linux".to_string(), "Neovim".to_string(),
                            "dunst contributor".to_string(), "GNOME contributor".to_string(),
                            "dotfiles enthusiast".to_string(), "tiling WMs".to_string(),
                        ]
                    }
                }
            }

            // Education section
            section { class: "education-section",
                h2 { class: "section-title", "// education" }
                div { class: "edu-list",
                    div { class: "edu-item",
                        div { class: "edu-dot edu-dot-red" }
                        div {
                            div { class: "edu-name", "FIAP" }
                            div { class: "edu-detail", "Computer Science (2027-2031)" }
                            div { class: "edu-status", "currently enrolled" }
                        }
                    }
                    div { class: "edu-item",
                        div { class: "edu-dot edu-dot-red" }
                        div {
                            div { class: "edu-name", "CS50, Harvard University" }
                            div { class: "edu-detail", "Introduction to Computer Science" }
                            div { class: "edu-status", "currently enrolled" }
                        }
                    }
                    div { class: "edu-item",
                        div { class: "edu-dot" }
                        div {
                            div { class: "edu-name", "CEAP" }
                            div { class: "edu-detail", "Technical Degree in Informatics" }
                        }
                    }
                    div { class: "edu-item",
                        div { class: "edu-dot" }
                        div {
                            div { class: "edu-name", "Univesp" }
                            div { class: "edu-detail", "Software Engineering" }
                        }
                    }
                    div { class: "edu-item",
                        div { class: "edu-dot" }
                        div {
                            div { class: "edu-name", "Kenzie Academy" }
                            div { class: "edu-detail", "Full Stack Development" }
                        }
                    }
                    div { class: "edu-item",
                        div { class: "edu-dot" }
                        div {
                            div { class: "edu-name", "Alura" }
                            div { class: "edu-detail", "Software Engineering" }
                        }
                    }
                }
            }

            // Open Source section
            section { class: "opensource-section",
                h2 { class: "section-title", "// open_source" }
                div { class: "oss-list",
                    div { class: "oss-item",
                        div { class: "oss-name", "Emoji Copy (#1)" }
                        div { class: "oss-desc",
                            "GNOME Shell extension that puts an emoji picker in the top bar: live search, keyboard shortcuts, skin tone and gender modifiers, clipboard merge and 18 locale translations. Published on extensions.gnome.org and used by thousands of Linux desktops."
                        }
                        div { class: "oss-desc",
                            "Revived the abandoned emoji-selector-for-gnome and maintain it as a fork, ported it across GNOME Shell 45 to 51, added preference options (keep open, copy on close, paste on select), rebuilt the emoji database from Unicode data and kept packaging/translations green."
                        }
                        div { class: "oss-desc",
                            "GNOME Shell's private GJS APIs break between releases, so each port means rewriting deprecated St/Clutter code, surviving ESM module resets on screen lock and passing extensions.gnome.org review on every release."
                        }
                        a {
                            href: "https://github.com/FelipeFTN/Emoji-Copy",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            class: "oss-link",
                            "github.com/FelipeFTN/Emoji-Copy"
                        }
                    }
                    div { class: "oss-item",
                        div { class: "oss-name", "MagnusOrgue (#2)" }
                        div { class: "oss-desc",
                            "A MIDI virtual pipe organ for Android: plug a MIDI keyboard through an OTG cable, open the app and play. Kotlin + Jetpack Compose drawknob console on top of a native C++ audio engine, 11 bundled stops from the Giubiasco sample set, combination pistons, tremulant, coupler and transposition. GPL-3.0, no permissions, no network, no analytics."
                        }
                        div { class: "oss-desc",
                            "Designed and built the whole app, from the MIDI parser and JNI bridge to the Compose keyboard and the Oboe audio engine, with a 32-voice polyphony target under 20 ms latency."
                        }
                        div { class: "oss-desc",
                            "Keeping the real-time audio thread allocation-free in C++ while Kotlin drives the UI, handling USB MIDI hotplug and OTG power, and bundling sampled ranks with sane licenses and import tooling."
                        }
                        a {
                            href: "https://github.com/FelipeFTN/MagnusOrgue",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            class: "oss-link",
                            "github.com/FelipeFTN/MagnusOrgue"
                        }
                    }
                    div { class: "oss-item",
                        div { class: "oss-name", "Warfrost (#3)" }
                        div { class: "oss-desc",
                            "A 1v1 real-time strategy and MOBA multiplayer game with four asymmetric races, resource management, base building, unit control and tactical warfare. TypeScript front-end and a Rust game server talking over WebSockets, with Docker and Kubernetes manifests for deployment."
                        }
                        div { class: "oss-desc",
                            "Built the authoritative Rust server, the TypeScript client and the real-time protocol between them, plus the container setup for deploys."
                        }
                        div { class: "oss-desc",
                            "Keeping the simulation deterministic on the server while the client interpolates and predicts movements under latency, syncing dozens of units per tick over WebSockets and balancing four different factions without turning one into the obvious pick."
                        }
                        a {
                            href: "https://github.com/FelipeFTN/Warfrost",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            class: "oss-link",
                            "github.com/FelipeFTN/Warfrost"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ExpertiseCard(icon: String, title: String, tags: Vec<String>) -> Element {
    rsx! {
        div { class: "expertise-card",
            div { class: "card-header",
                span { class: "card-icon", "{icon}" }
                span { class: "card-title", "{title}" }
            }
            div { class: "card-tags",
                {tags.iter().map(|tag| rsx! {
                    span { class: "tag", "{tag}" }
                })}
            }
        }
    }
}
