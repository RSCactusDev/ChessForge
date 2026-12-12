//! FIDE Dutch Swiss pairing by running bbpPairings (a separate program bundled with
//! the app) on the tournament's TRF file.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use chessforge_domain::{BoardPairing, RoundPairings, SeededPlayer};

use crate::{Pairer, PairingError, PairingRequest};

/// Runs `bbpPairings --dutch <file> -p <output>`.
///
/// The request must carry the tournament as a TRF file ([`PairingRequest::trf`])
/// with every finished round, the number of rounds (`XXR`) and, for the round
/// being paired, the players who aren't to be paired.
#[derive(Debug, Clone)]
pub struct BbpPairer {
    program: PathBuf,
    rounds: u16,
}

impl BbpPairer {
    /// `program`: path of the bbpPairings executable. `rounds`: the tournament's
    /// number of rounds.
    pub fn new(program: impl Into<PathBuf>, rounds: u16) -> Self {
        BbpPairer {
            program: program.into(),
            rounds,
        }
    }
}

impl Pairer for BbpPairer {
    fn round_count(&self, _player_count: usize) -> u16 {
        self.rounds
    }

    fn pair_round(&self, request: &PairingRequest<'_>) -> Result<RoundPairings, PairingError> {
        if request.players.len() < 2 {
            return Err(PairingError::TooFewPlayers);
        }
        if request.round == 0 || request.round > self.rounds {
            return Err(PairingError::RoundOutOfRange {
                round: request.round,
                rounds: self.rounds,
            });
        }
        let trf = request.trf.ok_or(PairingError::MissingTournamentFile)?;
        let dir = WorkDir::new().map_err(|_| PairingError::PairingProgramFailed)?;
        let input = dir.0.join("tournament.trf");
        let output = dir.0.join("pairings.txt");
        std::fs::write(&input, trf).map_err(|_| PairingError::PairingProgramFailed)?;

        let status = Command::new(&self.program)
            .arg("--dutch")
            .arg(&input)
            .arg("-p")
            .arg(&output)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|err| match err.kind() {
                std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied => {
                    PairingError::PairingProgramMissing
                }
                _ => PairingError::PairingProgramFailed,
            })?;
        match status.code() {
            Some(0) => {}
            Some(1) => return Err(PairingError::NoValidPairing),
            Some(3) => return Err(PairingError::InvalidTournamentFile),
            _ => return Err(PairingError::PairingProgramFailed),
        }
        let text =
            std::fs::read_to_string(&output).map_err(|_| PairingError::PairingProgramFailed)?;
        parse_output(&text, request.players)
    }
}

/// Reads bbpPairings' output: the number of pairs, then one `white black` line per
/// board in board order; `n 0` is a pairing-allocated bye.
pub fn parse_output(text: &str, players: &[SeededPlayer]) -> Result<RoundPairings, PairingError> {
    let invalid = PairingError::InvalidPairingOutput;
    let id = |number: &str| {
        let number: u16 = number.parse().map_err(|_| invalid)?;
        players
            .iter()
            .find(|p| p.start_number.get() == number)
            .map(|p| p.id)
            .ok_or(invalid)
    };
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let count: usize = lines.next().and_then(|l| l.parse().ok()).ok_or(invalid)?;
    let mut pairings = RoundPairings {
        games: Vec::new(),
        bye: None,
    };
    let mut pairs = 0;
    for line in lines {
        let mut parts = line.split_whitespace();
        let (Some(white), Some(black), None) = (parts.next(), parts.next(), parts.next()) else {
            return Err(invalid);
        };
        if black == "0" {
            if pairings.bye.replace(id(white)?).is_some() {
                return Err(invalid);
            }
        } else {
            pairings.games.push(BoardPairing {
                white: id(white)?,
                black: id(black)?,
            });
        }
        pairs += 1;
    }
    if pairs != count {
        return Err(invalid);
    }
    Ok(pairings)
}

/// A fresh temporary folder, removed when dropped.
struct WorkDir(PathBuf);

impl WorkDir {
    fn new() -> std::io::Result<WorkDir> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "chessforge-bbp-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        if Path::exists(&dir) {
            std::fs::remove_dir_all(&dir)?;
        }
        std::fs::create_dir(&dir)?;
        Ok(WorkDir(dir))
    }
}

impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use chessforge_domain::{StartNumber, TournamentPlayerId};

    use super::*;

    fn players(n: u16) -> Vec<SeededPlayer> {
        (1..=n)
            .map(|i| SeededPlayer {
                id: TournamentPlayerId(i64::from(i) * 10),
                start_number: StartNumber::new(i).unwrap(),
            })
            .collect()
    }

    fn id(n: i64) -> TournamentPlayerId {
        TournamentPlayerId(n * 10)
    }

    #[test]
    fn reads_pairs_in_board_order_and_the_bye() {
        let p = parse_output("3\n1 5\n3 2\n6 0\n", &players(6)).unwrap();
        assert_eq!(
            p.games,
            [
                BoardPairing {
                    white: id(1),
                    black: id(5)
                },
                BoardPairing {
                    white: id(3),
                    black: id(2)
                },
            ]
        );
        assert_eq!(p.bye, Some(id(6)));
        // CR LF line ends are fine too.
        assert_eq!(
            parse_output("1\r\n2 1\r\n", &players(2))
                .unwrap()
                .games
                .len(),
            1
        );
    }

    #[test]
    fn refuses_output_that_doesnt_add_up() {
        let bad = |text: &str| parse_output(text, &players(4)).unwrap_err();
        assert_eq!(bad(""), PairingError::InvalidPairingOutput);
        assert_eq!(bad("2\n1 2\n"), PairingError::InvalidPairingOutput); // too few
        assert_eq!(bad("1\n1 9\n"), PairingError::InvalidPairingOutput); // unknown player
        assert_eq!(bad("2\n1 0\n2 0\n"), PairingError::InvalidPairingOutput); // two byes
        assert_eq!(bad("1\n1 2 3\n"), PairingError::InvalidPairingOutput);
    }

    #[test]
    fn checks_the_request_before_running_anything() {
        let pairer = BbpPairer::new("/nonexistent/bbpPairings", 5);
        let p = players(4);
        let request = |round, trf| PairingRequest {
            round,
            players: &p,
            trf,
        };
        assert_eq!(
            pairer.pair_round(&request(1, None)).unwrap_err(),
            PairingError::MissingTournamentFile
        );
        assert_eq!(
            pairer.pair_round(&request(6, Some("012 x"))).unwrap_err(),
            PairingError::RoundOutOfRange {
                round: 6,
                rounds: 5
            }
        );
        assert_eq!(
            pairer.pair_round(&request(1, Some("012 x"))).unwrap_err(),
            PairingError::PairingProgramMissing
        );
        assert_eq!(pairer.round_count(40), 5);
    }
}
