//! Category standings: the players of one city, up to an age, or women/men, with
//! places counted among themselves (docs/spec.md §7a).
//!
//! Points and tiebreaks always come from the whole tournament; only the places are
//! renumbered.

use serde::{Deserialize, Serialize};

use crate::{Sex, Standings, Tournament, TournamentPlayer, TournamentPlayerId};

/// Which players to show. Every given part must match; none given: everyone.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct CategoryFilter {
    /// Players of this city (upper and lower case count as the same).
    pub city: Option<String>,
    /// "Under 16": players who reach at most this age in the year the tournament
    /// ends (as FIDE counts youth categories).
    pub under: Option<u16>,
    pub sex: Option<Sex>,
}

/// A player's place in a category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct CategoryPlace {
    pub player: TournamentPlayerId,
    /// 1-based place in the category. Players sharing a place in the tournament
    /// share it here too: `place` to `place_to`.
    pub place: u16,
    pub place_to: u16,
    /// The place in the whole tournament.
    pub overall_place: u16,
    pub overall_place_to: u16,
}

/// The standings of one category.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct CategoryStandings {
    pub filter: CategoryFilter,
    /// Best first.
    pub places: Vec<CategoryPlace>,
    /// Ranked players left out only because the city, birth year or sex the filter
    /// needs isn't filled in, so they might belong here.
    pub not_filled_in: u16,
}

impl CategoryFilter {
    /// Whether the player belongs; `None` when it can't be told because a needed
    /// detail isn't filled in.
    fn matches(&self, player: &TournamentPlayer, year: u16) -> Option<bool> {
        let checks = [
            self.city.as_ref().map(|city| {
                let city = city.trim().to_lowercase();
                player
                    .city
                    .as_ref()
                    .map(|c| c.trim().to_lowercase() == city)
            }),
            self.under
                .map(|age| player.birth_year.map(|b| year.saturating_sub(b) <= age)),
            self.sex.map(|sex| player.sex.map(|s| s == sex)),
        ];
        let mut known = true;
        for check in checks.into_iter().flatten() {
            match check {
                Some(false) => return Some(false),
                Some(true) => {}
                None => known = false,
            }
        }
        known.then_some(true)
    }
}

impl Tournament {
    /// The given standings of this tournament, only for the players `filter` matches.
    pub fn category_standings(
        &self,
        standings: &Standings,
        filter: CategoryFilter,
    ) -> CategoryStandings {
        let year = self.settings().end_date().year();
        let mut places: Vec<CategoryPlace> = Vec::new();
        let mut not_filled_in = 0;
        for s in &standings.ranked {
            let Some(player) = self.players().iter().find(|p| p.id == s.player) else {
                continue;
            };
            match filter.matches(player, year) {
                Some(false) => continue,
                None => {
                    not_filled_in += 1;
                    continue;
                }
                Some(true) => {}
            }
            let position = u16::try_from(places.len() + 1).unwrap_or(u16::MAX);
            let place = match places.last() {
                Some(last) if last.overall_place == s.place => last.place,
                _ => position,
            };
            places.push(CategoryPlace {
                player: s.player,
                place,
                place_to: position,
                overall_place: s.place,
                overall_place_to: s.place_to,
            });
            // Everyone sharing the place shares its last number too.
            for p in places.iter_mut().rev().take_while(|p| p.place == place) {
                p.place_to = position;
            }
        }
        CategoryStandings {
            filter,
            places,
            not_filled_in,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::tests::input as settings_input;
    use crate::{
        Date, Player, PlayerDetails, PlayerId, PlayerInput, Points, SettingsInput, Standing,
        TournamentId, TournamentSettings,
    };

    type Row = (Option<&'static str>, Option<u16>, Option<Sex>);

    /// Player n (from 1) with city, birth year and sex; the tournament ends in 2026.
    fn tournament(rows: &[Row]) -> Tournament {
        let end: Date = "2026-01-02".parse().unwrap();
        let settings = TournamentSettings::new(SettingsInput {
            start_date: "2025-12-30".parse().unwrap(),
            end_date: end,
            ..settings_input()
        })
        .unwrap();
        let mut t = Tournament::new(TournamentId(1), settings);
        for (n, &(city, birth_year, sex)) in (1i64..).zip(rows) {
            let details = PlayerDetails::new(PlayerInput {
                surname: format!("Žaidėjas {n}"),
                first_name: "Ona".into(),
                city: city.map(str::to_owned),
                birth_year,
                sex,
                ..Default::default()
            })
            .unwrap();
            let id = PlayerId(n);
            t.add_player(TournamentPlayerId(n), &Player { id, details })
                .unwrap();
        }
        t
    }

    /// Standings with players in order, given each one's (place, place to).
    fn standings(places: &[(u16, u16)]) -> Standings {
        Standings {
            after_round: 1,
            ranked: (1i64..)
                .zip(places)
                .map(|(n, &(place, place_to))| Standing {
                    player: TournamentPlayerId(n),
                    place,
                    place_to,
                    points: Points::default(),
                    tiebreaks: vec![],
                })
                .collect(),
            annulled: vec![],
        }
    }

    /// (player, place, place to, overall place) and how many aren't filled in.
    fn result(
        t: &Tournament,
        s: &Standings,
        filter: CategoryFilter,
    ) -> (Vec<(i64, u16, u16, u16)>, u16) {
        let c = t.category_standings(s, filter);
        let rows = c
            .places
            .iter()
            .map(|p| (p.player.0, p.place, p.place_to, p.overall_place))
            .collect();
        (rows, c.not_filled_in)
    }

    fn city(name: &str) -> CategoryFilter {
        CategoryFilter {
            city: Some(name.into()),
            ..Default::default()
        }
    }

    fn under(age: u16) -> CategoryFilter {
        CategoryFilter {
            under: Some(age),
            ..Default::default()
        }
    }

    #[test]
    fn places_are_renumbered_and_the_overall_place_kept() {
        let t = tournament(&[
            (Some("Vilnius"), None, None),
            (Some("Šiauliai"), None, None),
            (None, None, None),
            (Some("ŠIAULIAI"), None, None),
        ]);
        let s = standings(&[(1, 1), (2, 2), (3, 3), (4, 4)]);
        assert_eq!(
            result(&t, &s, city("Šiauliai")),
            (vec![(2, 1, 1, 2), (4, 2, 2, 4)], 1)
        );
        assert_eq!(result(&t, &s, CategoryFilter::default()).0.len(), 4);
        assert_eq!(result(&t, &s, city("Kaunas")), (vec![], 1));
    }

    #[test]
    fn shared_places_stay_shared_only_among_the_shown() {
        let a = (Some("A"), None, None);
        let b = (Some("B"), None, None);
        // 1; 2–5 shared by four; 6.
        let t = tournament(&[b, a, b, a, a, a]);
        let s = standings(&[(1, 1), (2, 5), (2, 5), (2, 5), (2, 5), (6, 6)]);
        assert_eq!(
            result(&t, &s, city("A")).0,
            [(2, 1, 3, 2), (4, 1, 3, 2), (5, 1, 3, 2), (6, 4, 4, 6)]
        );
        // The only one left of a shared place has it alone.
        assert_eq!(result(&t, &s, city("B")).0, [(1, 1, 1, 1), (3, 2, 2, 2)]);
    }

    #[test]
    fn under_16_counts_the_year_the_tournament_ends() {
        // Ends in 2026: born 2010 turns 16 that year, born 2009 turns 17.
        let t = tournament(&[
            (None, Some(2010), None),
            (None, Some(2009), None),
            (None, Some(2019), None),
            (None, None, None),
        ]);
        let s = standings(&[(1, 1), (2, 2), (3, 3), (4, 4)]);
        assert_eq!(
            result(&t, &s, under(16)),
            (vec![(1, 1, 1, 1), (3, 2, 2, 3)], 1)
        );
        assert_eq!(result(&t, &s, under(7)), (vec![(3, 1, 1, 3)], 1));
        assert_eq!(result(&t, &s, under(6)), (vec![], 1));
    }

    #[test]
    fn filters_combine_and_missing_counts_only_possible_players() {
        let t = tournament(&[
            (Some("A"), Some(2015), Some(Sex::Female)),
            (Some("A"), Some(2015), Some(Sex::Male)),
            // Wrong city: out for sure, whatever the birth year.
            (Some("B"), None, Some(Sex::Female)),
            // Might belong: only the birth year is missing.
            (Some("A"), None, Some(Sex::Female)),
        ]);
        let s = standings(&[(1, 1), (2, 2), (3, 3), (4, 4)]);
        let filter = CategoryFilter {
            city: Some("a".into()),
            under: Some(12),
            sex: Some(Sex::Female),
        };
        assert_eq!(result(&t, &s, filter), (vec![(1, 1, 1, 1)], 1));
    }
}
