#![allow(non_snake_case)]

use dioxus::prelude::*;

static BIOSHOCK:    Asset = asset!("/assets/games/bioshock.png");
static AOE2:        Asset = asset!("/assets/games/age_of_empires_ii.png");
static WITCHER:     Asset = asset!("/assets/games/the_witcher.png");
static PORTAL:      Asset = asset!("/assets/games/portal.png");
static AMNESIA:     Asset = asset!("/assets/games/amnesia.png");
static FALLOUT:     Asset = asset!("/assets/games/fallout.png");
static GRIM:        Asset = asset!("/assets/games/grim_fandango.png");
static CYBERPUNK:   Asset = asset!("/assets/games/cyberpunk_2077.webp");
static HALF_LIFE:   Asset = asset!("/assets/games/half_life.png");
static OBLIVION:    Asset = asset!("/assets/games/the_elder_scrolls_oblivion.png");
static AC2:         Asset = asset!("/assets/games/assassins_creed_ii.png");
static WARCRAFT3:   Asset = asset!("/assets/games/warcraft_iii.png");
static DETROIT:     Asset = asset!("/assets/games/detroit_become_human.webp");
static ALIEN:       Asset = asset!("/assets/games/alien_isolation.webp");
static HALO3:       Asset = asset!("/assets/games/halo_3.webp");
static SPIDERMAN:   Asset = asset!("/assets/games/spider_man_friend_or_foe.webp");
static LEGO_BATMAN: Asset = asset!("/assets/games/lego_batman.webp");
static MONKEY_ISLAND: Asset = asset!("/assets/games/the_secret_of_monkey_island.webp");
static SYBERIA:     Asset = asset!("/assets/games/syberia.webp");
static BLOOD_MONEY: Asset = asset!("/assets/games/hitman_blood_money.webp");
static CRASH:       Asset = asset!("/assets/games/crash_twinsanity.webp");

struct Game {
    title: &'static str,
    cover: Asset,
}

fn get_games() -> Vec<Game> {
    vec![
        Game { title: "Bioshock",                        cover: BIOSHOCK },
        Game { title: "Age of Empires II",               cover: AOE2 },
        Game { title: "The Witcher",                     cover: WITCHER },
        Game { title: "Portal",                          cover: PORTAL },
        Game { title: "Amnesia: The Dark Descent",       cover: AMNESIA },
        Game { title: "Fallout 3",                       cover: FALLOUT },
        Game { title: "Grim Fandango",                   cover: GRIM },
        Game { title: "Cyberpunk 2077",                  cover: CYBERPUNK },
        Game { title: "Half-Life",                       cover: HALF_LIFE },
        Game { title: "The Elder Scrolls IV: Oblivion",  cover: OBLIVION },
        Game { title: "Assassin's Creed II",             cover: AC2 },
        Game { title: "Warcraft III",                    cover: WARCRAFT3 },
        Game { title: "Detroit: Become Human",           cover: DETROIT },
        Game { title: "Alien: Isolation",                cover: ALIEN },
        Game { title: "Halo 3",                          cover: HALO3 },
        Game { title: "Spider-Man: Friend or Foe",       cover: SPIDERMAN },
        Game { title: "LEGO Batman: The Videogame",      cover: LEGO_BATMAN },
        Game { title: "The Secret of Monkey Island",     cover: MONKEY_ISLAND },
        Game { title: "Syberia",                         cover: SYBERIA },
        Game { title: "Hitman: Blood Money",             cover: BLOOD_MONEY },
        Game { title: "Crash Twinsanity",                cover: CRASH },
    ]
}

#[component]
pub fn GamesContent() -> Element {
    rsx! {
        div { class: "games fade-in",
            h1 { class: "games-title", "Games" }
            p { class: "games-subtitle", "Top games I have played." }
            div { class: "games-list",
                {get_games().into_iter().map(|game| rsx!{
                    GameItem { title: game.title, cover: game.cover }
                })}
            }
        }
    }
}

#[component]
fn GameItem(title: &'static str, cover: Asset) -> Element {
    rsx! {
        div { class: "game",
            div { class: "game-wrapper",
                img { class: "cover", src: "{cover}", alt: "{title}" }
                div { class: "gradient" }
            }
        }
    }
}
