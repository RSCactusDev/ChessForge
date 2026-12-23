//! One round as the arbiter sees it: each board's state and each player's score
//! before the round. Everything here is computed from the tournament.

use serde::Serialize;

use crate::round::{Absence, Correction, RoundStatus};
use crate::{
    GameKind, GameResult, Points, Rating, StartPositionBoard, SwissSettings, Tournament,
    TournamentError, TournamentPlayerId,
};

/// One board of a round.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct BoardState {
    /// 1-based.
    pub board: u16,
    pub white: TournamentPlayerId,
    pub black: TournamentPlayerId,
    /// The result that counts (corrections applied).
    pub result: Option<GameResult>,
    /// The result entered before the round closed, if a correction changed it.
    pub original: Option<GameResult>,
    /// The result comes from a withdrawal and can't be entered by hand.
    pub set_by_withdrawal: bool,
    /// Not played: a player withdrew with their games annulled. Needs no result.
    pub not_played: bool,
    /// Chess, checkers or Chess960 (the tournament's game unless it's chess + checkers).
    pub kind: GameKind,
}

/// A player's score before a round.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct PlayerScore {
    pub player: TournamentPlayerId,
    pub points: Points,
}

/// A round with everything its screen shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct RoundDetails {
    pub number: u16,
    pub status: RoundStatus,
    pub boards: Vec<BoardState>,
    pub bye: Option<TournamentPlayerId>,
    /// What the bye scores in this tournament.
    pub bye_points: Points,
    /// Players left out by request (½ point) or absence (0), in start-number order.
    pub absences: Vec<Absence>,
    /// In the order they were made.
    pub corrections: Vec<Correction>,
    /// Scores after the previous round, for ranked players (players whose games
    /// are annulled have no score).
    pub scores_before: Vec<PlayerScore>,
    /// Games that still need a result before the round can close.
    pub missing_results: u16,
    /// Chess960: the starting position every board plays.
    pub start_position: Option<StartPositionBoard>,
    /// The position can still change ([`Tournament::start_position_editable`]).
    pub start_position_editable: bool,
}

/// A tournament with its progress, as the app shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct TournamentDetails {
    #[serde(flatten)]
    pub tournament: Tournament,
    /// How many rounds the tournament has (0 before players are entered).
    pub round_count: u16,
    /// The round that can be paired now, if any.
    pub next_round: Option<u16>,
    /// A Swiss with more rounds than suit its players (half of them): a warning
    /// shown before the start, since late rounds may have no legal pairing.
    pub too_many_swiss_rounds: bool,
    /// The most rounds that comfortably suit the players entered (Swiss).
    pub recommended_max_rounds: u16,
    /// Checkers and chess + checkers: each player's local checkers rating before the
    /// tournament (empty for chess).
    pub checkers_ratings: Vec<EntryRating>,
}

/// A player's rating in a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct EntryRating {
    pub player: TournamentPlayerId,
    pub rating: Rating,
}

impl Tournament {
    /// Whether this is a Swiss with more rounds than suit its players
    /// ([`SwissSettings::too_many_rounds_for`]).
    pub fn too_many_swiss_rounds(&self) -> bool {
        let settings = self.settings();
        settings.pairing_system().is_swiss()
            && settings.swiss().too_many_rounds_for(self.players().len())
    }

    /// The tournament with its round count and the next round to pair.
    pub fn details(&self) -> TournamentDetails {
        let mut tournament = self.clone();
        // Checkers shows the local checkers rating where chess shows a FIDE one: as
        // each entry's standard rating (the one checkers reads).
        if self.settings().time_control() == crate::TimeControl::Checkers {
            for p in &mut tournament.players {
                p.ratings.standard = self.rating_of(p);
            }
        }
        let checkers_ratings = self
            .players()
            .iter()
            .filter_map(|p| {
                self.checkers_rating_of(p).map(|rating| EntryRating {
                    player: p.id,
                    rating,
                })
            })
            .collect();
        TournamentDetails {
            checkers_ratings,
            tournament,
            round_count: self.round_count(),
            next_round: self.next_round_number(),
            too_many_swiss_rounds: self.too_many_swiss_rounds(),
            recommended_max_rounds: SwissSettings::recommended_max_rounds(self.players().len()),
        }
    }

    /// The round's boards, scores before it, and how many results are missing.
    pub fn round_details(&self, number: u16) -> Result<RoundDetails, TournamentError> {
        let round = self.round(number).ok_or(TournamentError::RoundNotFound)?;
        let boards: Vec<BoardState> = (1u16..)
            .zip(round.games())
            .map(|(board, game)| {
                let result = round.result(board);
                BoardState {
                    board,
                    white: game.white,
                    black: game.black,
                    result,
                    original: game.result.filter(|&entered| Some(entered) != result),
                    set_by_withdrawal: self.set_by_withdrawal(number, game),
                    not_played: self.annulled_unplayed(number, game),
                    kind: self.game_kind(game),
                }
            })
            .collect();
        let missing = boards
            .iter()
            .filter(|b| b.result.is_none() && !b.not_played)
            .count();
        // Rounds close in order, so every earlier round is closed.
        let scores_before = self
            .standings_after(number - 1)?
            .ranked
            .into_iter()
            .map(|s| PlayerScore {
                player: s.player,
                points: s.points,
            })
            .collect();
        Ok(RoundDetails {
            number,
            status: round.status(),
            boards,
            bye: round.bye(),
            absences: round.absences().to_vec(),
            bye_points: self.settings().bye_points().points(),
            corrections: round.corrections().to_vec(),
            scores_before,
            missing_results: u16::try_from(missing).unwrap_or(u16::MAX),
            start_position: round.start_position().map(|p| p.board()),
            start_position_editable: self.start_position_editable(round),
        })
    }
}
