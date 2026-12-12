//! A tournament as a TRF file: header lines, then one `001` line per player in
//! start-number order with every closed round.

use std::collections::HashMap;

use chessforge_domain::{
    Absence, AbsenceKind, Color, Date, GameResult, PairingSystem, Sex, Title, Tournament,
    TournamentPlayerId, TournamentStatus, WithdrawalTreatment,
};

use crate::{TrfColor, TrfFile, TrfLine, TrfPlayer, TrfResult, TrfRound};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ExportError {
    /// Start numbers are given when the tournament starts.
    #[error("the tournament hasn't started")]
    NotStarted,
    #[error("a player has no start number")]
    MissingStartNumber,
    /// [`pairing_input`] pairs the round after the last closed one.
    #[error("only the round after the last closed round can be paired")]
    NotNextRound,
}

/// The file bbpPairings pairs round `number` from: [`export`] (every closed round),
/// plus
/// - `XXR`: the number of rounds; `XXC`: the top seed's color in round 1;
/// - `BBU`: the pairing-allocated bye's points, when not 1;
/// - in round `number`'s column, the players who aren't to be paired: `H` for a
///   ½-point bye, `Z` for a known absence or a withdrawn player. Their points
///   include it (bbpPairings accepts either way).
pub fn pairing_input(
    tournament: &Tournament,
    number: u16,
    absences: &[Absence],
    first_color: Color,
) -> Result<TrfFile, ExportError> {
    let closed = tournament
        .rounds()
        .iter()
        .take_while(|r| r.status() == chessforge_domain::RoundStatus::Closed)
        .count();
    if closed != tournament.rounds().len() || usize::from(number) != closed + 1 {
        return Err(ExportError::NotNextRound);
    }
    let mut file = export(tournament)?;
    let id_of: HashMap<u16, TournamentPlayerId> = tournament
        .players()
        .iter()
        .filter_map(|p| p.start_number.map(|n| (n.get(), p.id)))
        .collect();
    for line in &mut file.lines {
        let TrfLine::Player(player) = line else {
            continue;
        };
        let Some(&id) = id_of.get(&player.start_number) else {
            continue;
        };
        let withdrawn = tournament
            .withdrawal_of(id)
            .is_some_and(|w| w.from_round <= number);
        let result = match absences.iter().find(|a| a.player == id).map(|a| a.kind) {
            Some(AbsenceKind::HalfPointBye) => Some(TrfResult::HalfPointBye),
            Some(AbsenceKind::ZeroPointBye) => Some(TrfResult::ZeroPointBye),
            None if withdrawn => Some(TrfResult::ZeroPointBye),
            None => None,
        };
        if let Some(result) = result {
            if result == TrfResult::HalfPointBye {
                player.points_tenths = player.points_tenths.map(|p| p + 5);
            }
            player.rounds.push(TrfRound {
                opponent: None,
                color: None,
                result: Some(result),
            });
        }
    }
    let settings = tournament.settings();
    file.lines.push(TrfLine::Other(format!(
        "XXR {}",
        settings.round_count(tournament.players().len())
    )));
    file.lines.push(TrfLine::Other(
        match first_color {
            Color::White => "XXC white1",
            Color::Black => "XXC black1",
        }
        .to_owned(),
    ));
    let bye = settings.bye_points().points().half_points();
    if bye != 2 {
        file.lines.push(TrfLine::Other(format!(
            "BBU {:>4}",
            format!("{}.{}", bye / 2, bye % 2 * 5)
        )));
    }
    Ok(file)
}

/// The tournament as a TRF file, counting closed rounds only.
///
/// - Results are written with corrections applied; forfeits from withdrawals as
///   `+` / `-`.
/// - The pairing-allocated bye is written as `U`; a requested ½-point bye as `H`
///   and a known absence as `Z`.
/// - A player who withdrew with their games annulled is written as not paired
///   (`0000 - Z`) from that round on, and so are their opponents in those rounds.
///   Their earlier games stay as played.
/// - Points (columns 81–84) are the sum of the results written in the file;
///   rank (86–89) is the place in the standings.
pub fn export(tournament: &Tournament) -> Result<TrfFile, ExportError> {
    if tournament.status() == TournamentStatus::Draft {
        return Err(ExportError::NotStarted);
    }
    let settings = tournament.settings();

    let mut numbered = Vec::new();
    for player in tournament.players() {
        let number = player.start_number.ok_or(ExportError::MissingStartNumber)?;
        numbered.push((number.get(), player));
    }
    numbered.sort_by_key(|&(n, _)| n);
    let number_of: HashMap<TournamentPlayerId, u16> =
        numbered.iter().map(|&(n, p)| (p.id, n)).collect();

    // Ranks from the standings; empty before the first closed round's standings exist.
    let rank_of: HashMap<TournamentPlayerId, u16> = tournament
        .standings()
        .map(|s| s.ranked.iter().map(|r| (r.player, r.place)).collect())
        .unwrap_or_default();

    let bye_half_points = settings.bye_points().points().half_points();
    let closed: Vec<_> = tournament
        .rounds()
        .iter()
        .filter(|r| r.status() == chessforge_domain::RoundStatus::Closed)
        .collect();

    let not_paired = TrfRound {
        opponent: None,
        color: None,
        result: Some(TrfResult::ZeroPointBye),
    };
    let mut players = Vec::new();
    for &(number, player) in &numbered {
        let mut half_points = 0u32;
        let mut rounds = Vec::new();
        for round in &closed {
            let annulled = tournament.withdrawal_of(player.id).is_some_and(|w| {
                w.treatment == WithdrawalTreatment::Annul && w.from_round <= round.number()
            });
            let entry = if annulled {
                not_paired
            } else if let Some(kind) = round.absence_of(player.id) {
                half_points += kind.points().half_points();
                TrfRound {
                    opponent: None,
                    color: None,
                    result: Some(match kind {
                        AbsenceKind::HalfPointBye => TrfResult::HalfPointBye,
                        AbsenceKind::ZeroPointBye => TrfResult::ZeroPointBye,
                    }),
                }
            } else if round.bye() == Some(player.id) {
                half_points += bye_half_points;
                TrfRound {
                    opponent: None,
                    color: None,
                    result: Some(TrfResult::PairingAllocatedBye),
                }
            } else if let Some(board) = round.board_of(player.id) {
                let game = &round.games()[usize::from(board - 1)];
                let (color, opponent) = if game.white == player.id {
                    (Color::White, game.black)
                } else {
                    (Color::Black, game.white)
                };
                match round.result(board) {
                    Some(result) if !tournament.annulled_unplayed(round.number(), game) => {
                        half_points += result.points(color).half_points();
                        TrfRound {
                            opponent: number_of.get(&opponent).copied(),
                            color: Some(match color {
                                Color::White => TrfColor::White,
                                Color::Black => TrfColor::Black,
                            }),
                            result: Some(result_code(result, color)),
                        }
                    }
                    _ => not_paired,
                }
            } else {
                not_paired
            };
            rounds.push(entry);
        }
        players.push(TrfPlayer {
            start_number: number,
            sex: player.sex.map(|s| match s {
                Sex::Male => 'm',
                Sex::Female => 'w',
            }),
            title: player.title.map(title_code).unwrap_or_default().to_owned(),
            name: format!("{}, {}", player.surname, player.first_name),
            rating: tournament.rating_of(player).map(|r| r.get()),
            federation: String::new(),
            fide_id: player.fide_id.map(|id| u64::from(id.get())),
            birth_date: player
                .birth_year
                .map(|y| format!("{y:04}/00/00"))
                .unwrap_or_default(),
            points_tenths: Some(half_points * 5),
            rank: rank_of.get(&player.id).copied(),
            rounds,
        });
    }

    let mut lines = Vec::new();
    let mut header = |code: &str, value: String| {
        if !value.is_empty() {
            lines.push(TrfLine::Tournament {
                code: code.to_owned(),
                value,
            });
        }
    };
    header("012", settings.name().to_owned());
    header("022", settings.place().unwrap_or_default().to_owned());
    header("042", trf_date(settings.start_date()));
    header("052", trf_date(settings.end_date()));
    header("062", players.len().to_string());
    header(
        "072",
        players
            .iter()
            .filter(|p| p.rating.is_some())
            .count()
            .to_string(),
    );
    header(
        "092",
        match settings.pairing_system() {
            PairingSystem::SingleRoundRobin => "Round robin",
            PairingSystem::DoubleRoundRobin => "Double round robin",
            PairingSystem::SwissDutch => "Individual: Swiss-System",
        }
        .to_owned(),
    );
    header(
        "122",
        settings.time_control_text().unwrap_or_default().to_owned(),
    );
    lines.extend(players.into_iter().map(TrfLine::Player));
    Ok(TrfFile { lines })
}

fn result_code(result: GameResult, color: Color) -> TrfResult {
    use chessforge_domain::Outcome;
    match (result.is_played(), result.outcome(color)) {
        (true, Outcome::Win) => TrfResult::Win,
        (true, Outcome::Draw) => TrfResult::Draw,
        (true, Outcome::Loss) => TrfResult::Loss,
        (false, Outcome::Win) => TrfResult::ForfeitWin,
        // A double forfeit is a forfeit loss for both; forfeits are never drawn.
        (false, _) => TrfResult::ForfeitLoss,
    }
}

fn title_code(title: Title) -> &'static str {
    match title {
        Title::GM => "GM",
        Title::IM => "IM",
        Title::FM => "FM",
        Title::CM => "CM",
        Title::WGM => "WGM",
        Title::WIM => "WIM",
        Title::WFM => "WFM",
        Title::WCM => "WCM",
    }
}

fn trf_date(date: Date) -> String {
    format!("{:04}/{:02}/{:02}", date.year(), date.month(), date.day())
}
