//! Duelio domain model.
//!
//! Pure logic only: no database, filesystem, clock, randomness or network.
//! Anything like that is passed in as an argument.

mod category;
mod chess960;
mod collation;
mod colors;
mod crosstable;
mod data;
mod date;
mod event;
mod fide_list;
mod highlight_color;
mod language;
mod lifecycle;
mod local_rating;
mod marathon;
mod menu_layout;
mod pairing;
mod player;
mod print_template;
mod rating;
mod result;
mod round;
mod round_view;
mod score;
mod seeding;
mod settings;
mod standings;
mod statistics;
mod theme;
mod timestamp;
mod tournament;

pub use category::{CategoryFilter, CategoryPlace, CategoryStandings};
pub use chess960::{
    BackRankPiece, Castling, CastlingMoves, Chess960Settings, InvalidStartPosition, StartPosition,
    StartPositionBoard,
};
pub use collation::compare_lt;
pub use colors::{ColorCell, ColorHistory, ColorRow, LONG_RUN, RoundColor};
pub use crosstable::{
    CrossGame, Crosstable, CrosstableRow, RoundAbsence, RoundCell, RoundCellKind,
};
pub use data::DataSummary;
pub use date::{Date, InvalidDate};
pub use event::{
    Event, EventError, EventGroup, EventId, check_event_name, check_groups, check_join,
    group_tournament_name,
};
pub use fide_list::{
    FideListInfo, FideListPlayer, NameMatch, RatingUpdate, RatingUpdates, name_matches,
    rating_updates, search_key, unlinked_name_keys,
};
pub use highlight_color::{HighlightColor, UnknownHighlightColor};
pub use language::{Language, UnknownLanguage};
pub use lifecycle::MAX_CORRECTION_REASON_LEN;
pub use local_rating::{
    LocalRating, LocalRatingEvent, LocalRatingReport, LocalRatings, LocalStart, RatingPool,
    local_rating_reports, local_ratings, local_ratings_before,
};
pub use marathon::{
    Marathon, MarathonError, MarathonId, MarathonInput, MarathonRow, MarathonScoring,
    MarathonSettings, MarathonStage, MarathonStandings, StageResult, marathon_standings,
};
pub use menu_layout::{MenuLayout, UnknownMenuLayout};
pub use pairing::{
    BoardPairing, RoundPairings, SeededPlayer, StartNumber, is_start_number_permutation,
};
pub use player::{
    FideId, Player, PlayerDetails, PlayerError, PlayerId, PlayerInput, Rating, Ratings, Sex, Title,
};
pub use print_template::{PrintTemplate, UnknownPrintTemplate};
pub use rating::{
    InvalidKFactor, KFactor, RatedGame, RatingReport, expected_score, is_rated_pairing,
    suggested_k_factor,
};
pub use result::{ByePoints, Color, GameResult, Outcome};
pub use round::{
    Absence, AbsenceKind, Correction, Game, GameKind, Round, RoundStatus, Withdrawal,
    WithdrawalTreatment,
};
pub use round_view::{BoardState, EntryRating, PlayerScore, RoundDetails, TournamentDetails};
pub use score::Points;
pub use seeding::{Seeding, SeedingRequest, order_by_rating, order_randomly};
pub use settings::{
    DoubleRoundRobinOrder, FirstColor, PairingSystem, SettingsError, SettingsInput, SwissSettings,
    Tiebreak, TiebreakOrder, TimeControl, TournamentSettings,
};
pub use standings::{Standing, Standings, TiebreakScore, TiebreakValue};
pub use statistics::{
    AgeGroup, ClubStatistics, MIN_GAMES_FOR_BEST_PERFORMANCE, MIN_GAMES_FOR_BEST_SCORE,
    OpponentRecord, Performance, PlayedTournament, PlayerCount, PlayerStatistics, PlayerTotals,
    ResultTotals, RoundTotals, StatisticsFilter, TopLists, TournamentStatistics, Upset,
    WinDrawLoss, WinningStreak, club_statistics, player_statistics, tournament_statistics,
};
pub use theme::{Theme, UnknownTheme};
pub use timestamp::{InvalidTimestamp, UtcTimestamp};
pub use tournament::{
    EntryNameDifference, EntryRef, Tournament, TournamentError, TournamentId, TournamentParts,
    TournamentPlayer, TournamentPlayerId, TournamentStatus, TournamentSummary,
};
