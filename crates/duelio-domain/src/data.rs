//! Moving all data between computers: what an export holds.

use serde::Serialize;

/// What a database (or a copy of one) holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct DataSummary {
    pub tournaments: u32,
    pub players: u32,
    pub marathons: u32,
    /// Players in the FIDE list (0 if none was imported or it was left out).
    pub fide_players: u32,
    /// The FIDE list's file name, e.g. "players_list.zip".
    pub fide_list_file: Option<String>,
}
