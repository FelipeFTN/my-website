#![allow(non_snake_case)]

use dioxus::prelude::*;
use dioxus_logger::tracing::error;
use crate::integrations::my_api::*;

static STAR_ICON: Asset = asset!("/assets/star.svg");
static FORK_ICON: Asset = asset!("/assets/fork.svg");

#[component]
pub fn Repositories() -> Element {
    let repositories = get_my_repositories()
        .map(|r| r.data)
        .unwrap_or_else(|e| {
            error!("failed to get my repositories: {:?}", e);
            vec![]
        });

    let contr_repositories = get_contributed_repositories()
        .map(|r| r.data)
        .unwrap_or_else(|e| {
            error!("failed to get contributed repositories: {:?}", e);
            vec![]
        });

    rsx! {
        div { class: "repositories fade-in",
            h1 { class: "repos-title", "Repositories" }
            p { class: "repos-subtitle", "My GitHub repositories" }
            div { class: "repos-grid",
                {
                    repositories.iter().map(|repo| rsx!{
                        RepoItem { repo: repo.clone() }
                    })
                }
            }
            p { class: "repos-subtitle", "Projects I've contributed to" }
            div { class: "repos-grid",
                {
                    contr_repositories.iter().map(|repo| rsx!{
                        RepoItem { repo: repo.clone() }
                    })
                }
            }
        }
    }
}

#[component]
fn RepoItem(repo: MyRepositoriesData) -> Element {
    let url = if repo.html_url.is_empty() {
        format!("https://github.com/{}/{}", repo.repo_owner, repo.name)
    } else {
        repo.html_url.clone()
    };
    let language_url = format!("https://github.com/topics/{}", repo.language.to_lowercase().replace("+", "p"));
    let stars_url = format!("https://github.com/{}/{}/stargazers", repo.repo_owner, repo.name);
    let forks_url = format!("https://github.com/{}/{}/forks", repo.repo_owner, repo.name);
    rsx! {
        div { class: "repo-item",
            a { href: "{url}", target: "_blank", rel: "noopener noreferrer",
                h2 { class: "repo-name", "{repo.name}" }
            }
            p { class: "repo-desc", "{repo.description}" }
            div { class: "repo-tags",
                a { class: "repo-language", href: "{language_url}", target: "_blank", rel: "noopener noreferrer",
                    div { class: "repo-language-color {repo.language.to_string().replace(\"+\", \"Plus\")}" }
                    span { class: "repo-language-text", "{repo.language}" }
                }
                a { class: "repo-stars", href: "{stars_url}", target: "_blank", rel: "noopener noreferrer",
                    img { class: "repo-stars-icon", src: STAR_ICON, alt: "Stars" }
                    span { class: "repo-stars-text", "{repo.stargazers_count}" }
                }
                a { class: "repo-forks", href: "{forks_url}", target: "_blank", rel: "noopener noreferrer",
                    img { class: "repo-forks-icon", src: FORK_ICON, alt: "Forks" }
                    span { class: "repo-forks-text", "{repo.forks_count}" }
                }
            }
        }
    }
}
