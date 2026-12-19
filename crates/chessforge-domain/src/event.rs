//! Tournaments with groups (spec §4a): one event, such as a Christmas cup, made
//! of several groups (adults, children …). Each group stays its own tournament,
//! with its own players, rounds and standings; the event only gives them a
//! shared name and puts them side by side. A group's tournament is named
//! "event – group", so printouts, TRF files and marathons show both.

use serde::{Deserialize, Serialize};

use crate::{TournamentId, TournamentSettings};

/// ID of an event. Assigned by storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(transparent)]
pub struct EventId(
    // Exported to TypeScript as `number`: SQLite row IDs stay far below 2^53.
    #[cfg_attr(feature = "specta", specta(type = u32))] pub i64,
);

/// One group: its tournament and its name within the event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct EventGroup {
    pub tournament: TournamentId,
    pub name: String,
}

/// An event and its groups, in tab order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub id: EventId,
    pub name: String,
    pub groups: Vec<EventGroup>,
}

/// Why an event or a group name was rejected. Sent to the frontend as a code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, thiserror::Error)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum EventError {
    #[error("the tournament name is empty")]
    EventNameEmpty,
    #[error("a group name is empty")]
    GroupNameEmpty,
    #[error("two groups have the same name")]
    DuplicateGroupName,
    #[error("the tournament and group names together are too long")]
    EventNameTooLong,
    #[error("joining needs at least two tournaments")]
    TooFewGroups,
    #[error("a tournament is listed twice")]
    TournamentListedTwice,
    #[error("a tournament is already in a tournament with groups")]
    AlreadyInEvent,
}

/// The name a group's tournament gets: "event – group".
pub fn group_tournament_name(event: &str, group: &str) -> String {
    format!("{event} – {group}")
}

/// Checks an event name: trimmed and not empty.
pub fn check_event_name(name: &str) -> Result<String, EventError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(EventError::EventNameEmpty);
    }
    Ok(name.to_owned())
}

/// Checks a set of group names for an event (trimmed, not empty, different from
/// each other ignoring case) and that every "event – group" name fits a
/// tournament name. Returns the trimmed names, in order.
pub fn check_groups(event: &str, groups: &[EventGroup]) -> Result<Vec<EventGroup>, EventError> {
    let event = check_event_name(event)?;
    let mut checked: Vec<EventGroup> = Vec::with_capacity(groups.len());
    for g in groups {
        let name = g.name.trim();
        if name.is_empty() {
            return Err(EventError::GroupNameEmpty);
        }
        if checked.iter().any(|c| c.tournament == g.tournament) {
            return Err(EventError::TournamentListedTwice);
        }
        if checked
            .iter()
            .any(|c| c.name.to_lowercase() == name.to_lowercase())
        {
            return Err(EventError::DuplicateGroupName);
        }
        if group_tournament_name(&event, name).chars().count() > TournamentSettings::MAX_TEXT_LEN {
            return Err(EventError::EventNameTooLong);
        }
        checked.push(EventGroup {
            tournament: g.tournament,
            name: name.to_owned(),
        });
    }
    Ok(checked)
}

/// Checks the groups for joining tournaments into one event: at least two.
pub fn check_join(event: &str, groups: &[EventGroup]) -> Result<Vec<EventGroup>, EventError> {
    if groups.len() < 2 {
        return Err(EventError::TooFewGroups);
    }
    check_groups(event, groups)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(id: i64, name: &str) -> EventGroup {
        EventGroup {
            tournament: TournamentId(id),
            name: name.into(),
        }
    }

    const CUP: &str = "Kalėdinis šaškių turnyras R. Granausko taurei laimėti";

    #[test]
    fn a_group_tournament_is_named_event_dash_group() {
        assert_eq!(
            group_tournament_name(CUP, "Vaikų grupė"),
            "Kalėdinis šaškių turnyras R. Granausko taurei laimėti – Vaikų grupė"
        );
    }

    #[test]
    fn joining_trims_and_checks_names() {
        let groups = check_join(
            &format!("  {CUP} "),
            &[group(1, " Suaugusių grupė "), group(3, "Vaikų grupė")],
        )
        .unwrap();
        assert_eq!(
            groups,
            vec![group(1, "Suaugusių grupė"), group(3, "Vaikų grupė")]
        );

        assert_eq!(
            check_join(CUP, &[group(1, "A")]),
            Err(EventError::TooFewGroups)
        );
        assert_eq!(
            check_join("  ", &[group(1, "A"), group(2, "B")]),
            Err(EventError::EventNameEmpty)
        );
        assert_eq!(
            check_join(CUP, &[group(1, "A"), group(2, " ")]),
            Err(EventError::GroupNameEmpty)
        );
        assert_eq!(
            check_join(CUP, &[group(1, "Vaikų grupė"), group(2, "VAIKŲ GRUPĖ")]),
            Err(EventError::DuplicateGroupName)
        );
        assert_eq!(
            check_join(CUP, &[group(1, "A"), group(1, "B")]),
            Err(EventError::TournamentListedTwice)
        );
        let long = "x".repeat(TournamentSettings::MAX_TEXT_LEN);
        assert_eq!(
            check_join(CUP, &[group(1, &long), group(2, "B")]),
            Err(EventError::EventNameTooLong)
        );
    }

    #[test]
    fn one_group_is_fine_once_the_event_exists() {
        assert_eq!(check_groups(CUP, &[group(1, "A")]), Ok(vec![group(1, "A")]));
    }
}
