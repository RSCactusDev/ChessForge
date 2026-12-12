//! Pairing: the [`Pairer`] trait and its implementations.
//!
//! - [`RoundRobinPairer`]: FIDE Berger tables (single and double round-robin).
//! - [`BbpPairer`]: FIDE Dutch Swiss, by running the bundled bbpPairings program.

mod bbp;
mod berger;
mod round_robin;

use chessforge_domain::{RoundPairings, SeededPlayer};

pub use bbp::{BbpPairer, parse_output as parse_bbp_output};
pub use berger::berger_table;
pub use round_robin::RoundRobinPairer;

/// What a pairer needs to pair one round.
#[derive(Debug, Clone, Copy)]
pub struct PairingRequest<'a> {
    /// 1-based round number.
    pub round: u16,
    /// Every player in the tournament with their start number.
    pub players: &'a [SeededPlayer],
    /// The tournament as a TRF file, for pairers that run an external program
    /// (bbpPairings). Round-robin ignores it.
    pub trf: Option<&'a str>,
}

/// Makes the pairings for a round.
pub trait Pairer {
    /// Number of rounds for a tournament with `player_count` players.
    fn round_count(&self, player_count: usize) -> u16;

    /// The pairings for one round. Board 1 is the first game.
    fn pair_round(&self, request: &PairingRequest<'_>) -> Result<RoundPairings, PairingError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PairingError {
    #[error("at least 2 players are needed")]
    TooFewPlayers,
    #[error("start numbers must be 1 to n, one per player")]
    InvalidStartNumbers,
    #[error("round {round} doesn't exist (the tournament has {rounds} rounds)")]
    RoundOutOfRange { round: u16, rounds: u16 },
    #[error("this pairing system needs the tournament as a TRF file")]
    MissingTournamentFile,
    #[error("the pairing program can't be found")]
    PairingProgramMissing,
    #[error("the pairing program failed")]
    PairingProgramFailed,
    #[error("no valid pairing exists for this round")]
    NoValidPairing,
    #[error("the pairing program refused the tournament file")]
    InvalidTournamentFile,
    #[error("the pairing program's output couldn't be read")]
    InvalidPairingOutput,
}
