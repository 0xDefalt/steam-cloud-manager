use std::num::NonZeroU32;
use std::time::Duration;

use serde::Deserialize;

use crate::i18n::Locale;

const SEARCH_URL: &str = "https://store.steampowered.com/api/storesearch/";

pub struct Game {
    pub id: NonZeroU32,
    pub name: String,
}

#[derive(Deserialize)]
struct SearchResponse {
    items: Vec<StoreItem>,
}

#[derive(Deserialize)]
struct StoreItem {
    id: u32,
    name: String,
    #[serde(rename = "type")]
    kind: String,
}

impl SearchResponse {
    fn games(self) -> Vec<Game> {
        self.items
            .into_iter()
            .filter_map(|item| {
                if item.kind != "app" || item.name.trim().is_empty() {
                    return None;
                }
                Some(Game {
                    id: NonZeroU32::new(item.id)?,
                    name: item.name,
                })
            })
            .collect()
    }
}

pub fn search(query: &str, locale: Locale) -> reqwest::Result<Vec<Game>> {
    // The Store returns an empty catalog when the country parameter is absent.
    let (language, country) = locale.choose(("english", "US"), ("brazilian", "BR"));
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(8))
        .build()?
        .get(SEARCH_URL)
        .query(&[("term", query), ("l", language), ("cc", country)])
        .send()?
        .error_for_status()?
        .json::<SearchResponse>()
        .map(SearchResponse::games)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_app_ids_and_keeps_store_order() {
        let response = SearchResponse {
            items: [
                (620, "Portal 2", "app"),
                (9, "Portal Collection", "bundle"),
                (0, "Invalid", "app"),
                (22, " ", "app"),
                (400, "Portal", "app"),
            ]
            .into_iter()
            .map(|(id, name, kind)| StoreItem {
                id,
                name: name.into(),
                kind: kind.into(),
            })
            .collect(),
        };
        let games = response.games();
        let titles: Vec<_> = games
            .iter()
            .map(|game| (game.id.get(), game.name.as_str()))
            .collect();
        assert_eq!(titles, [(620, "Portal 2"), (400, "Portal")]);
    }

    #[test]
    #[ignore = "uses the live Steam Store"]
    fn finds_portal_2_in_both_store_locales() {
        for locale in [Locale::English, Locale::PortugueseBrazil] {
            let games = search("Portal 2", locale).unwrap();
            assert!(
                games
                    .iter()
                    .any(|game| game.id.get() == 620 && game.name == "Portal 2")
            );
        }
    }
}
