//! ChessForge domain model.
//!
//! Pure logic only: no database, filesystem, clock, randomness or network.
//! Anything like that is passed in as an argument.

mod date;
mod language;
mod player;
mod result;
mod score;
mod settings;
mod tournament;

pub use date::{Date, InvalidDate};
pub use language::{Language, UnknownLanguage};
pub use player::{
    FideId, Player, PlayerDetails, PlayerError, PlayerId, PlayerInput, Rating, Ratings, Sex, Title,
};
pub use result::{ByePoints, Color, GameResult, Outcome};
pub use score::Points;
pub use settings::{
    PairingSystem, SettingsError, SettingsInput, Tiebreak, TiebreakOrder, TimeControl,
    TournamentSettings,
};
pub use tournament::{
    Tournament, TournamentError, TournamentId, TournamentPlayer, TournamentPlayerId,
    TournamentStatus,
};
