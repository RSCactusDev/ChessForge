//! Running a tournament: starting it, adding rounds, entering results,
//! closing rounds, corrections and withdrawals.

use std::collections::HashMap;

use crate::round::{
    Absence, AbsenceKind, Correction, Game, GameKind, Round, RoundStatus, Withdrawal,
    WithdrawalTreatment,
};
use crate::{
    Color, FirstColor, GameResult, PairingSystem, RoundPairings, StartPosition, Tournament,
    TournamentError, TournamentPlayerId, TournamentStatus, UtcTimestamp,
};

/// Longest accepted correction reason, in characters.
pub const MAX_CORRECTION_REASON_LEN: usize = 500;

impl Tournament {
    /// Starts the tournament: the player list and fixed settings are locked.
    /// Needs at least 2 players with start numbers.
    pub fn start(&mut self) -> Result<(), TournamentError> {
        self.check_draft()?;
        if self.players.len() < 2 {
            return Err(TournamentError::TooFewPlayers);
        }
        if self.seeded_players().is_none() {
            return Err(TournamentError::NotSeeded);
        }
        // Each round needs a new opponent for everyone.
        if self.settings.pairing_system().is_swiss()
            && self.round_count() > PairingSystem::SingleRoundRobin.round_count(self.players.len())
        {
            return Err(TournamentError::TooManyRounds);
        }
        self.status = TournamentStatus::Started;
        Ok(())
    }

    /// Takes a started tournament back to a draft, as long as no round is closed:
    /// the open round's pairings and results, withdrawals and the Swiss first color
    /// are dropped. Players, start numbers and settings stay.
    pub fn undo_start(&mut self) -> Result<(), TournamentError> {
        if self.status == TournamentStatus::Draft {
            return Err(TournamentError::NotStarted);
        }
        if self.rounds.iter().any(|r| r.status == RoundStatus::Closed) {
            return Err(TournamentError::StartCannotBeUndone);
        }
        self.rounds.clear();
        self.withdrawals.clear();
        self.first_color = None;
        self.status = TournamentStatus::Draft;
        Ok(())
    }

    /// The number of the round that can be paired now, or why none can.
    pub fn round_to_pair(&self) -> Result<u16, TournamentError> {
        self.check_started()?;
        if self
            .rounds
            .last()
            .is_some_and(|r| r.status != RoundStatus::Closed)
        {
            return Err(TournamentError::PreviousRoundNotClosed);
        }
        self.next_round_number()
            .ok_or(TournamentError::AllRoundsPaired)
    }

    /// Swiss: decides the top seed's color in round 1, before round 1 is paired.
    /// `lot` is a color drawn by lot (randomness comes from the caller); it's used
    /// only when the settings say to draw. Once decided, it never changes.
    pub fn decide_first_color(&mut self, lot: Color) -> Result<Color, TournamentError> {
        self.check_started()?;
        if let Some(color) = self.first_color {
            return Ok(color);
        }
        let color = match self.settings.swiss().first_color {
            FirstColor::Lot => lot,
            FirstColor::White => Color::White,
            FirstColor::Black => Color::Black,
        };
        self.first_color = Some(color);
        Ok(color)
    }

    /// The number of the next round to pair, or `None` if a round is still open
    /// or all rounds are paired.
    pub fn next_round_number(&self) -> Option<u16> {
        if self.status != TournamentStatus::Started {
            return None;
        }
        if self
            .rounds
            .last()
            .is_some_and(|r| r.status != RoundStatus::Closed)
        {
            return None;
        }
        let next = u16::try_from(self.rounds.len()).ok()? + 1;
        (next <= self.round_count()).then_some(next)
    }

    /// Adds the next round from a pairer's output. The round starts as Pending.
    ///
    /// The pairings are checked against the tournament rules: every player exactly once,
    /// a bye only with an odd count, no pair meeting more often than the system allows
    /// (in double round-robin, never twice with the same colors), and at most one bye
    /// per cycle. Games of withdrawn players get their result straight away.
    pub fn add_round(&mut self, pairings: RoundPairings) -> Result<&Round, TournamentError> {
        self.add_round_with_absences(pairings, Vec::new())
    }

    /// Pairs the next round with some players left out by request or absence
    /// (½-point and zero-point byes). Every other player must be in the pairings.
    pub fn add_round_with_absences(
        &mut self,
        pairings: RoundPairings,
        mut absences: Vec<Absence>,
    ) -> Result<&Round, TournamentError> {
        self.check_started()?;
        if self
            .rounds
            .last()
            .is_some_and(|r| r.status != RoundStatus::Closed)
        {
            return Err(TournamentError::PreviousRoundNotClosed);
        }
        let number =
            u16::try_from(self.rounds.len()).map_err(|_| TournamentError::AllRoundsPaired)? + 1;
        if number > self.round_count() {
            return Err(TournamentError::AllRoundsPaired);
        }
        self.check_absences(number, &absences)?;
        self.check_pairings(number, &pairings, &absences)?;
        let start_number = |a: &Absence| {
            self.player(a.player)
                .and_then(|p| p.start_number)
                .map_or(u16::MAX, |n| n.get())
        };
        absences.sort_by_key(start_number);

        // A chess + checkers round starts as the previous round: checkers if every
        // board played checkers, else chess.
        let previous_all_checkers = self.rounds.last().is_some_and(|r| {
            !r.games.is_empty() && r.games.iter().all(|g| g.kind == GameKind::Checkers)
        });
        let kind = if self.settings.mixed_games() && previous_all_checkers {
            GameKind::Checkers
        } else {
            GameKind::Chess
        };
        let games = pairings
            .games
            .iter()
            .map(|p| Game {
                white: p.white,
                black: p.black,
                result: self.result_from_withdrawals(number, p.white, p.black),
                kind,
            })
            .collect();
        self.rounds.push(Round {
            number,
            status: RoundStatus::Pending,
            games,
            bye: pairings.bye,
            absences,
            corrections: Vec::new(),
            start_position: self.settings.chess960().and_then(|c| c.same_position),
        });
        Ok(&self.rounds[self.rounds.len() - 1])
    }

    /// Gives a round just paired its Chess960 position, `drawn` by lot, if the
    /// tournament draws a new one for each round; else does nothing.
    pub fn use_drawn_position(
        &mut self,
        round: u16,
        drawn: StartPosition,
    ) -> Result<(), TournamentError> {
        if self.draws_each_round() {
            self.set_start_position(round, drawn)?;
        }
        Ok(())
    }

    /// Changes a round's Chess960 position: only when each round has its own, and
    /// until the round's first result is entered.
    pub fn set_start_position(
        &mut self,
        round: u16,
        position: StartPosition,
    ) -> Result<(), TournamentError> {
        self.check_started()?;
        if self.settings.chess960().is_none() {
            return Err(TournamentError::NotChess960);
        }
        if !self.start_position_editable(self.round(round).ok_or(TournamentError::RoundNotFound)?) {
            return Err(TournamentError::StartPositionFixed);
        }
        self.round_mut(round)?.start_position = Some(position);
        Ok(())
    }

    fn draws_each_round(&self) -> bool {
        self.settings
            .chess960()
            .is_some_and(|c| c.same_position.is_none())
    }

    /// Whether the round's Chess960 position can still change. Results a withdrawal
    /// set don't count: nothing was played.
    pub fn start_position_editable(&self, round: &Round) -> bool {
        self.draws_each_round()
            && round.status != RoundStatus::Closed
            && round
                .games
                .iter()
                .all(|g| g.result.is_none() || self.set_by_withdrawal(round.number, g))
    }

    /// Moves a game to another board (Pending rounds only). Other games shift up or down.
    pub fn move_board(&mut self, round: u16, from: u16, to: u16) -> Result<(), TournamentError> {
        let round = self.pending_round_mut(round)?;
        let len = round.games.len();
        let index = |board: u16| {
            board
                .checked_sub(1)
                .map(usize::from)
                .filter(|&i| i < len)
                .ok_or(TournamentError::BoardNotFound)
        };
        let (from, to) = (index(from)?, index(to)?);
        let game = round.games.remove(from);
        round.games.insert(to, game);
        Ok(())
    }

    /// Swaps colors in a game (Pending rounds only). This upsets the Berger color
    /// balance, so the UI should warn before doing it.
    pub fn swap_colors(&mut self, round: u16, board: u16) -> Result<(), TournamentError> {
        let round = self.pending_round_mut(round)?;
        let game = round
            .game_mut(board)
            .ok_or(TournamentError::BoardNotFound)?;
        std::mem::swap(&mut game.white, &mut game.black);
        game.result = game.result.map(GameResult::swapped);
        Ok(())
    }

    /// Publishes a round: pairings are final and results can be entered.
    pub fn publish_round(&mut self, round: u16) -> Result<(), TournamentError> {
        self.pending_round_mut(round)?.status = RoundStatus::Published;
        Ok(())
    }

    /// Enters (`Some`) or clears (`None`) a result in a published round.
    pub fn set_result(
        &mut self,
        round: u16,
        board: u16,
        result: Option<GameResult>,
    ) -> Result<(), TournamentError> {
        self.check_started()?;
        let r = self.round(round).ok_or(TournamentError::RoundNotFound)?;
        match r.status {
            RoundStatus::Published => {}
            RoundStatus::Pending => return Err(TournamentError::RoundNotOpenForResults),
            RoundStatus::Closed => return Err(TournamentError::RoundClosed),
        }
        let game = r.game(board).ok_or(TournamentError::BoardNotFound)?;
        if self.set_by_withdrawal(round, game) {
            return Err(TournamentError::ResultSetByWithdrawal);
        }
        if let Some(game) = self.round_mut(round)?.game_mut(board) {
            game.result = result;
        }
        Ok(())
    }

    /// Chess + checkers: sets the game one board plays (until the round is closed).
    pub fn set_game_kind(
        &mut self,
        round: u16,
        board: u16,
        kind: GameKind,
    ) -> Result<(), TournamentError> {
        self.check_kind_editable(round, kind)?;
        let game = self
            .round_mut(round)?
            .game_mut(board)
            .ok_or(TournamentError::BoardNotFound)?;
        game.kind = kind;
        Ok(())
    }

    /// Chess + checkers: sets the game every board of a round plays (until it's closed).
    pub fn set_round_game_kind(
        &mut self,
        round: u16,
        kind: GameKind,
    ) -> Result<(), TournamentError> {
        self.check_kind_editable(round, kind)?;
        for game in &mut self.round_mut(round)?.games {
            game.kind = kind;
        }
        Ok(())
    }

    fn check_kind_editable(&self, round: u16, kind: GameKind) -> Result<(), TournamentError> {
        self.check_started()?;
        if !self.settings.mixed_games() || kind == GameKind::Chess960 {
            return Err(TournamentError::NotMixedGames);
        }
        let r = self.round(round).ok_or(TournamentError::RoundNotFound)?;
        if r.status == RoundStatus::Closed {
            return Err(TournamentError::RoundClosed);
        }
        Ok(())
    }

    /// Closes a published round. Every game needs a result, except games
    /// that aren't played because a player withdrew with their games annulled.
    /// Closing the last round finishes the tournament.
    pub fn close_round(&mut self, round: u16) -> Result<(), TournamentError> {
        self.check_started()?;
        let r = self.round(round).ok_or(TournamentError::RoundNotFound)?;
        match r.status {
            RoundStatus::Published => {}
            RoundStatus::Pending => return Err(TournamentError::RoundNotOpenForResults),
            RoundStatus::Closed => return Err(TournamentError::RoundClosed),
        }
        let complete = r
            .games
            .iter()
            .all(|g| g.result.is_some() || self.annulled_unplayed(round, g));
        if !complete {
            return Err(TournamentError::MissingResults);
        }
        self.round_mut(round)?.status = RoundStatus::Closed;
        if round == self.round_count() {
            self.status = TournamentStatus::Finished;
        }
        Ok(())
    }

    /// Corrects a result in a closed round. The original result is kept; the
    /// correction is recorded with its reason and time (UTC, passed in by the caller).
    pub fn correct_result(
        &mut self,
        round: u16,
        board: u16,
        corrected: GameResult,
        reason: &str,
        at: UtcTimestamp,
    ) -> Result<&Correction, TournamentError> {
        if self.status == TournamentStatus::Draft {
            return Err(TournamentError::NotStarted);
        }
        let r = self.round(round).ok_or(TournamentError::RoundNotFound)?;
        if r.status != RoundStatus::Closed {
            return Err(TournamentError::RoundNotClosed);
        }
        r.game(board).ok_or(TournamentError::BoardNotFound)?;
        let previous = r.result(board).ok_or(TournamentError::NoResultToCorrect)?;
        if previous == corrected {
            return Err(TournamentError::CorrectionUnchanged);
        }
        let reason = reason.trim();
        if reason.is_empty() {
            return Err(TournamentError::CorrectionReasonEmpty);
        }
        if reason.chars().count() > MAX_CORRECTION_REASON_LEN {
            return Err(TournamentError::CorrectionReasonTooLong);
        }

        let r = self.round_mut(round)?;
        r.corrections.push(Correction {
            board,
            previous,
            corrected,
            reason: reason.to_owned(),
            at,
        });
        Ok(&r.corrections[r.corrections.len() - 1])
    }

    /// Records a withdrawal. The player stops playing from the first round in which
    /// their game has no result yet. With [`WithdrawalTreatment::ForfeitRemaining`],
    /// their open and future games are lost by forfeit; with
    /// [`WithdrawalTreatment::Annul`], those games aren't played and all of the
    /// player's games are left out of standings.
    pub fn withdraw(
        &mut self,
        player: TournamentPlayerId,
        treatment: WithdrawalTreatment,
    ) -> Result<&Withdrawal, TournamentError> {
        self.check_started()?;
        if self.player(player).is_none() {
            return Err(TournamentError::PlayerNotInTournament);
        }
        if self.withdrawal_of(player).is_some() {
            return Err(TournamentError::AlreadyWithdrawn);
        }
        // Annulling is for round-robin; in a Swiss the games played stand.
        if self.settings.pairing_system().is_swiss() && treatment == WithdrawalTreatment::Annul {
            return Err(TournamentError::AnnulOnlyInRoundRobin);
        }

        let from_round = self
            .rounds
            .iter()
            .filter(|r| r.status != RoundStatus::Closed)
            .find(|r| {
                r.games
                    .iter()
                    .any(|g| g.involves(player) && g.result.is_none())
            })
            .map(|r| r.number)
            .unwrap_or_else(|| u16::try_from(self.rounds.len()).unwrap_or(u16::MAX - 1) + 1);
        self.withdrawals.push(Withdrawal {
            player,
            treatment,
            from_round,
        });

        // Apply to games already paired but not played.
        let updates: Vec<(u16, u16, Option<GameResult>)> = self
            .rounds
            .iter()
            .filter(|r| r.status != RoundStatus::Closed && r.number >= from_round)
            .flat_map(|r| {
                r.games
                    .iter()
                    .zip(1u16..)
                    .filter(|(g, _)| g.involves(player) && g.result.is_none())
                    .map(|(g, board)| {
                        (
                            r.number,
                            board,
                            self.result_from_withdrawals(r.number, g.white, g.black),
                        )
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        for (round, board, result) in updates {
            if let Some(game) = self.round_mut(round)?.game_mut(board) {
                game.result = result;
            }
        }
        Ok(&self.withdrawals[self.withdrawals.len() - 1])
    }

    /// The FIDE guideline as a hint for the arbiter: annul the player's games if
    /// they completed fewer than 50% of their games, otherwise forfeit the rest.
    /// "Completed" counts every game of theirs with a result so far (forfeits included).
    /// The arbiter decides; this is not enforced.
    pub fn suggested_withdrawal_treatment(
        &self,
        player: TournamentPlayerId,
    ) -> Result<WithdrawalTreatment, TournamentError> {
        if self.player(player).is_none() {
            return Err(TournamentError::PlayerNotInTournament);
        }
        // A Swiss keeps the games played; the player is just no longer paired.
        if self.settings.pairing_system().is_swiss() {
            return Ok(WithdrawalTreatment::ForfeitRemaining);
        }
        let completed = self
            .rounds
            .iter()
            .filter(|r| {
                r.board_of(player)
                    .is_some_and(|board| r.result(board).is_some())
            })
            .count();
        let opponents = self.players.len().saturating_sub(1);
        let scheduled = opponents * usize::from(self.settings.pairing_system().cycles());
        Ok(if completed * 2 < scheduled {
            WithdrawalTreatment::Annul
        } else {
            WithdrawalTreatment::ForfeitRemaining
        })
    }

    /// Whether a game's result comes from a withdrawal (so it can't be entered by hand).
    pub fn set_by_withdrawal(&self, round: u16, game: &Game) -> bool {
        [game.white, game.black]
            .into_iter()
            .any(|p| self.withdrawal_of(p).is_some_and(|w| w.from_round <= round))
    }

    /// Whether a game isn't played because a player withdrew with games annulled.
    pub fn annulled_unplayed(&self, round: u16, game: &Game) -> bool {
        [game.white, game.black].into_iter().any(|p| {
            self.withdrawal_of(p)
                .is_some_and(|w| w.treatment == WithdrawalTreatment::Annul && w.from_round <= round)
        })
    }

    /// The result a withdrawal forces on a game, if any.
    fn result_from_withdrawals(
        &self,
        round: u16,
        white: TournamentPlayerId,
        black: TournamentPlayerId,
    ) -> Option<GameResult> {
        let treatment = |p| {
            self.withdrawal_of(p)
                .filter(|w| w.from_round <= round)
                .map(|w| w.treatment)
        };
        match (treatment(white), treatment(black)) {
            // An annulled player's game isn't played at all.
            (Some(WithdrawalTreatment::Annul), _) | (_, Some(WithdrawalTreatment::Annul)) => None,
            (Some(_), Some(_)) => Some(GameResult::DoubleForfeit),
            (Some(_), None) => Some(GameResult::BlackForfeitWin),
            (None, Some(_)) => Some(GameResult::WhiteForfeitWin),
            (None, None) => None,
        }
    }

    /// Whether `player` has withdrawn before round `number`.
    fn withdrawn_by(&self, player: TournamentPlayerId, number: u16) -> bool {
        self.withdrawal_of(player)
            .is_some_and(|w| w.from_round <= number)
    }

    /// Absences (Swiss only) name players of this tournament who haven't
    /// withdrawn, each at most once, within the ½-point bye limits.
    fn check_absences(&self, number: u16, absences: &[Absence]) -> Result<(), TournamentError> {
        if absences.is_empty() {
            return Ok(());
        }
        if !self.settings.pairing_system().is_swiss() {
            return Err(TournamentError::AbsencesOnlyInSwiss);
        }
        let swiss = self.settings.swiss();
        let mut seen = std::collections::HashSet::new();
        for a in absences {
            if self.player(a.player).is_none() {
                return Err(TournamentError::PlayerNotInTournament);
            }
            if !seen.insert(a.player) {
                return Err(TournamentError::InvalidPairings);
            }
            if self.withdrawn_by(a.player, number) {
                return Err(TournamentError::PlayerWithdrawn);
            }
            if a.kind == AbsenceKind::HalfPointBye {
                if number + swiss.no_half_byes_last > self.round_count() {
                    return Err(TournamentError::HalfByeNotAllowed);
                }
                let earlier = self
                    .rounds
                    .iter()
                    .filter(|r| r.absence_of(a.player) == Some(AbsenceKind::HalfPointBye))
                    .count();
                if earlier >= usize::from(swiss.max_half_byes) {
                    return Err(TournamentError::TooManyHalfByes);
                }
            }
        }
        Ok(())
    }

    fn check_pairings(
        &self,
        number: u16,
        pairings: &RoundPairings,
        absences: &[Absence],
    ) -> Result<(), TournamentError> {
        let invalid = Err(TournamentError::InvalidPairings);

        // Every player exactly once (in a game, the bye or an absence), nobody else.
        let mut seen: Vec<TournamentPlayerId> = pairings
            .games
            .iter()
            .flat_map(|g| [g.white, g.black])
            .chain(pairings.bye)
            .chain(absences.iter().map(|a| a.player))
            .collect();
        seen.sort_unstable();
        // Swiss leaves withdrawn players out; a round-robin keeps them in its table
        // (their games are decided by the withdrawal).
        let swiss = self.settings.pairing_system().is_swiss();
        let mut everyone: Vec<TournamentPlayerId> = self
            .players
            .iter()
            .map(|p| p.id)
            .filter(|&p| !(swiss && self.withdrawn_by(p, number)))
            .collect();
        everyone.sort_unstable();
        if swiss && seen.iter().any(|&p| self.withdrawn_by(p, number)) {
            return Err(TournamentError::PlayerWithdrawn);
        }
        if seen != everyone {
            return invalid;
        }

        let cycles = self.settings.pairing_system().cycles();
        let mut meetings: HashMap<(TournamentPlayerId, TournamentPlayerId), u16> = HashMap::new();
        let mut byes: HashMap<TournamentPlayerId, u16> = HashMap::new();
        for round in &self.rounds {
            for (g, board) in round.games.iter().zip(1u16..) {
                // Swiss: a game that wasn't played (forfeit) isn't a meeting, so the
                // two may be paired again (FIDE C.04.1 b, as bbpPairings does).
                let unplayed = round.result(board).is_some_and(|r| !r.is_played());
                if swiss && unplayed {
                    continue;
                }
                *meetings.entry((g.white, g.black)).or_default() += 1;
            }
            if let Some(bye) = round.bye {
                *byes.entry(bye).or_default() += 1;
            }
        }
        for g in &pairings.games {
            let same_colors = meetings.get(&(g.white, g.black)).copied().unwrap_or(0);
            let reversed = meetings.get(&(g.black, g.white)).copied().unwrap_or(0);
            if same_colors + reversed >= cycles {
                return invalid;
            }
            // In double round-robin each pair plays once with each color.
            if cycles == 2 && same_colors > 0 {
                return invalid;
            }
        }
        if let Some(bye) = pairings.bye
            && byes.get(&bye).copied().unwrap_or(0) >= cycles
        {
            return invalid;
        }
        Ok(())
    }

    fn check_started(&self) -> Result<(), TournamentError> {
        if self.status == TournamentStatus::Started {
            Ok(())
        } else {
            Err(TournamentError::NotStarted)
        }
    }

    fn round_mut(&mut self, number: u16) -> Result<&mut Round, TournamentError> {
        number
            .checked_sub(1)
            .and_then(|i| self.rounds.get_mut(usize::from(i)))
            .ok_or(TournamentError::RoundNotFound)
    }

    fn pending_round_mut(&mut self, number: u16) -> Result<&mut Round, TournamentError> {
        self.check_started()?;
        let round = self.round_mut(number)?;
        if round.status != RoundStatus::Pending {
            return Err(TournamentError::RoundAlreadyPublished);
        }
        Ok(round)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::{PlayerDetails, PlayerInput};
    use crate::settings::tests::input as settings_input;
    use crate::{
        BoardPairing, PairingSystem, Player, PlayerId, SeededPlayer, SeedingRequest, SettingsInput,
        StartNumber, TimeControl, TournamentId, TournamentParts, TournamentSettings,
    };

    use GameResult::*;

    /// Player with start number `n` has entry ID `10 * n`.
    fn id(n: u16) -> TournamentPlayerId {
        TournamentPlayerId(i64::from(n) * 10)
    }

    fn ts() -> UtcTimestamp {
        "2026-12-12T10:00:00.000Z".parse().unwrap()
    }

    /// A started tournament with `count` players, start numbers 1..=count.
    fn started(count: u16, system: PairingSystem) -> Tournament {
        let settings = TournamentSettings::new(SettingsInput {
            pairing_system: system,
            // Swiss: as many rounds as a round-robin of the players.
            swiss: crate::SwissSettings {
                rounds: PairingSystem::SingleRoundRobin.round_count(usize::from(count)),
                ..Default::default()
            },
            ..settings_input()
        })
        .unwrap();
        let mut t = Tournament::new(TournamentId(1), settings);
        for n in 1..=count {
            let player = Player {
                id: PlayerId(i64::from(n)),
                details: PlayerDetails::new(PlayerInput {
                    surname: format!("Žaidėjas {n}"),
                    first_name: "Jonas".into(),
                    ..Default::default()
                })
                .unwrap(),
            };
            t.add_player(id(n), &player).unwrap();
        }
        let numbers = (1..=count)
            .map(|n| SeededPlayer {
                id: id(n),
                start_number: StartNumber::new(n).unwrap(),
            })
            .collect();
        t.assign_start_numbers(SeedingRequest::Manual { numbers })
            .unwrap();
        t.start().unwrap();
        t
    }

    /// Pairings from `(white, black)` start numbers; `bye` is a start number.
    fn pairings(games: &[(u16, u16)], bye: Option<u16>) -> RoundPairings {
        RoundPairings {
            games: games
                .iter()
                .map(|&(w, b)| BoardPairing {
                    white: id(w),
                    black: id(b),
                })
                .collect(),
            bye: bye.map(id),
        }
    }

    /// FIDE Berger table for 3–4 players.
    const BERGER_4: [[(u16, u16); 2]; 3] = [[(1, 4), (2, 3)], [(4, 3), (1, 2)], [(2, 4), (3, 1)]];

    fn add_berger_4(t: &mut Tournament, round: usize) {
        t.add_round(pairings(&BERGER_4[round - 1], None)).unwrap();
    }

    /// Adds, publishes, fills with `results` and closes the next round of a 4-player event.
    fn play_round(t: &mut Tournament, round: u16, results: [GameResult; 2]) {
        add_berger_4(t, usize::from(round));
        t.publish_round(round).unwrap();
        for (board, result) in (1..).zip(results) {
            t.set_result(round, board, Some(result)).unwrap();
        }
        t.close_round(round).unwrap();
    }

    fn results(t: &Tournament, round: u16) -> Vec<Option<GameResult>> {
        let r = t.round(round).unwrap();
        (1..=r.games().len() as u16).map(|b| r.result(b)).collect()
    }

    // ---- Starting ----

    #[test]
    fn start_can_be_undone_until_a_round_is_closed() {
        // Round 1 paired, published, one result in: back to a draft.
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        let numbers: Vec<_> = t.players().iter().map(|p| p.start_number).collect();
        add_berger_4(&mut t, 1);
        t.publish_round(1).unwrap();
        t.set_result(1, 1, Some(WhiteWin)).unwrap();
        t.undo_start().unwrap();
        assert_eq!(t.status(), TournamentStatus::Draft);
        assert!(t.rounds().is_empty());
        assert!(t.withdrawals().is_empty());
        assert_eq!(
            t.players()
                .iter()
                .map(|p| p.start_number)
                .collect::<Vec<_>>(),
            numbers
        );
        // A draft can't undo a start, and it can start again.
        assert_eq!(t.undo_start(), Err(TournamentError::NotStarted));
        t.start().unwrap();
        add_berger_4(&mut t, 1);

        // Once round 1 is closed, the start stays.
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        play_round(&mut t, 1, [WhiteWin, Draw]);
        assert_eq!(t.undo_start(), Err(TournamentError::StartCannotBeUndone));
        assert_eq!(t.status(), TournamentStatus::Started);
        assert_eq!(t.rounds().len(), 1);
    }

    fn chess960(same_position: Option<StartPosition>) -> Tournament {
        let t = started(4, PairingSystem::SingleRoundRobin);
        let settings = TournamentSettings::new(SettingsInput {
            chess960: Some(crate::Chess960Settings { same_position }),
            ..t.settings().input()
        })
        .unwrap();
        // Which game is played is fixed after the start: change it as a draft.
        let mut t = t;
        assert_eq!(
            t.update_settings(settings.clone()),
            Err(TournamentError::SettingsFixedAfterStart)
        );
        t.undo_start().unwrap();
        t.update_settings(settings).unwrap();
        t.start().unwrap();
        t
    }

    #[test]
    fn chess960_position_changes_until_the_first_result() {
        let position = |n| StartPosition::new(n).unwrap();
        let mut t = chess960(None);
        add_berger_4(&mut t, 1);
        t.use_drawn_position(1, position(100)).unwrap();
        assert_eq!(t.round(1).unwrap().start_position(), Some(position(100)));
        t.publish_round(1).unwrap();
        t.set_start_position(1, position(518)).unwrap();
        let details = t.round_details(1).unwrap();
        assert!(details.start_position_editable);
        assert_eq!(details.start_position, Some(position(518).board()));
        assert_eq!(details.boards[0].kind, GameKind::Chess960);

        t.set_result(1, 1, Some(WhiteWin)).unwrap();
        assert_eq!(
            t.set_start_position(1, position(1)),
            Err(TournamentError::StartPositionFixed)
        );
        // Clearing the only result opens it again.
        t.set_result(1, 1, None).unwrap();
        t.set_start_position(1, position(1)).unwrap();
        t.set_result(1, 1, Some(WhiteWin)).unwrap();
        t.set_result(1, 2, Some(Draw)).unwrap();
        t.close_round(1).unwrap();
        assert_eq!(
            t.set_start_position(1, position(2)),
            Err(TournamentError::StartPositionFixed)
        );
        assert_eq!(t.round(1).unwrap().start_position(), Some(position(1)));
    }

    #[test]
    fn chess960_same_position_every_round() {
        let position = |n| StartPosition::new(n).unwrap();
        let mut t = chess960(Some(position(7)));
        add_berger_4(&mut t, 1);
        t.use_drawn_position(1, position(100)).unwrap();
        assert_eq!(t.round(1).unwrap().start_position(), Some(position(7)));
        assert_eq!(
            t.set_start_position(1, position(8)),
            Err(TournamentError::StartPositionFixed)
        );
        // Other games have no position; Chess960 isn't combined with checkers.
        let mut chess = started(4, PairingSystem::SingleRoundRobin);
        add_berger_4(&mut chess, 1);
        chess.use_drawn_position(1, position(100)).unwrap();
        assert_eq!(chess.round(1).unwrap().start_position(), None);
        assert_eq!(
            chess.set_start_position(1, position(8)),
            Err(TournamentError::NotChess960)
        );
        for (time_control, mixed_games) in
            [(TimeControl::Checkers, false), (TimeControl::Rapid, true)]
        {
            assert_eq!(
                TournamentSettings::new(SettingsInput {
                    time_control,
                    mixed_games,
                    ..t.settings().input()
                }),
                Err(crate::SettingsError::Chess960NotWithCheckers)
            );
        }
        assert!(!t.settings().fide_rated());
    }

    #[test]
    fn chess_and_checkers_boards_until_the_round_is_closed() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        // A plain chess tournament can't choose.
        add_berger_4(&mut t, 1);
        assert_eq!(
            t.set_game_kind(1, 1, GameKind::Checkers),
            Err(TournamentError::NotMixedGames)
        );
        let mixed = TournamentSettings::new(SettingsInput {
            mixed_games: true,
            ..t.settings().clone().input()
        })
        .unwrap();
        t.update_settings(mixed).unwrap();

        // Round 1 plays chess; board 2 switched to checkers.
        t.set_game_kind(1, 2, GameKind::Checkers).unwrap();
        let kinds = |t: &Tournament, r: u16| -> Vec<GameKind> {
            t.round(r)
                .unwrap()
                .games()
                .iter()
                .map(|g| t.game_kind(g))
                .collect()
        };
        assert_eq!(kinds(&t, 1), [GameKind::Chess, GameKind::Checkers]);
        assert_eq!(
            t.rating_pool(&t.round(1).unwrap().games()[1]),
            crate::RatingPool::Checkers
        );
        assert_eq!(
            t.rating_pool(&t.round(1).unwrap().games()[0]),
            crate::RatingPool::Standard
        );
        // Leaving chess + checkers needs every game to be the new single game.
        let chess_only = TournamentSettings::new(SettingsInput {
            mixed_games: false,
            ..t.settings().clone().input()
        })
        .unwrap();
        assert_eq!(
            t.update_settings(chess_only.clone()),
            Err(TournamentError::MixedGamesInUse)
        );
        t.publish_round(1).unwrap();
        t.set_result(1, 1, Some(WhiteWin)).unwrap();
        t.set_result(1, 2, Some(Draw)).unwrap();
        t.close_round(1).unwrap();
        // Closed: fixed.
        assert_eq!(
            t.set_round_game_kind(1, GameKind::Chess),
            Err(TournamentError::RoundClosed)
        );

        // Round 2 starts as chess (round 1 wasn't all checkers); whole round to checkers.
        add_berger_4(&mut t, 2);
        assert_eq!(kinds(&t, 2), [GameKind::Chess, GameKind::Chess]);
        t.set_round_game_kind(2, GameKind::Checkers).unwrap();
        assert_eq!(kinds(&t, 2), [GameKind::Checkers, GameKind::Checkers]);
        assert_eq!(
            t.set_game_kind(2, 3, GameKind::Chess),
            Err(TournamentError::BoardNotFound)
        );
        play_round_published(&mut t, 2, [Draw, Draw]);
        // Round 3 copies an all-checkers round.
        add_berger_4(&mut t, 3);
        assert_eq!(kinds(&t, 3), [GameKind::Checkers, GameKind::Checkers]);
        assert_eq!(
            t.update_settings(chess_only),
            Err(TournamentError::MixedGamesInUse)
        );
    }

    #[test]
    fn a_checkers_tournament_becoming_chess_and_checkers_keeps_its_games_checkers() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        let checkers = TournamentSettings::new(SettingsInput {
            time_control: TimeControl::Checkers,
            ..t.settings().clone().input()
        })
        .unwrap();
        t.update_settings(checkers).unwrap();
        play_round(&mut t, 1, [WhiteWin, Draw]);
        let mixed = TournamentSettings::new(SettingsInput {
            time_control: TimeControl::Rapid,
            mixed_games: true,
            ..t.settings().clone().input()
        })
        .unwrap();
        t.update_settings(mixed).unwrap();
        let r1 = t.round(1).unwrap();
        assert!(
            r1.games()
                .iter()
                .all(|g| t.game_kind(g) == GameKind::Checkers)
        );
        // A chess + checkers tournament needs a chess time control.
        assert_eq!(
            TournamentSettings::new(SettingsInput {
                time_control: TimeControl::Checkers,
                mixed_games: true,
                ..settings_input()
            }),
            Err(crate::SettingsError::MixedGamesNeedChessTimeControl)
        );
    }

    /// Publishes, fills and closes round `round` (already paired).
    fn play_round_published(t: &mut Tournament, round: u16, results: [GameResult; 2]) {
        t.publish_round(round).unwrap();
        for (board, result) in (1..).zip(results) {
            t.set_result(round, board, Some(result)).unwrap();
        }
        t.close_round(round).unwrap();
    }

    #[test]
    fn start_needs_seeded_players() {
        let settings = TournamentSettings::new(settings_input()).unwrap();
        let mut t = Tournament::new(TournamentId(1), settings);
        assert_eq!(t.start().unwrap_err(), TournamentError::TooFewPlayers);

        for n in 1..=2 {
            let player = Player {
                id: PlayerId(n),
                details: PlayerDetails::new(PlayerInput {
                    surname: "X".into(),
                    first_name: "Y".into(),
                    ..Default::default()
                })
                .unwrap(),
            };
            t.add_player(TournamentPlayerId(n), &player).unwrap();
        }
        assert_eq!(t.start().unwrap_err(), TournamentError::NotSeeded);

        t.assign_start_numbers(SeedingRequest::ByRating).unwrap();
        t.start().unwrap();
        assert_eq!(t.status(), TournamentStatus::Started);
        assert_eq!(t.start().unwrap_err(), TournamentError::NotDraft);
    }

    // ---- Adding rounds ----

    #[test]
    fn rounds_are_added_one_at_a_time() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        assert_eq!(t.next_round_number(), Some(1));
        add_berger_4(&mut t, 1);
        assert_eq!(t.round(1).unwrap().status(), RoundStatus::Pending);
        assert_eq!(t.next_round_number(), None);
        assert_eq!(
            t.add_round(pairings(&BERGER_4[1], None)).unwrap_err(),
            TournamentError::PreviousRoundNotClosed
        );
    }

    #[test]
    fn cannot_add_more_rounds_than_the_system_has() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        play_round(&mut t, 1, [Draw, Draw]);
        play_round(&mut t, 2, [Draw, Draw]);
        play_round(&mut t, 3, [Draw, Draw]);
        assert_eq!(t.status(), TournamentStatus::Finished);
        assert_eq!(t.next_round_number(), None);
        assert_eq!(
            t.add_round(pairings(&BERGER_4[0], None)).unwrap_err(),
            TournamentError::NotStarted
        );
    }

    #[test]
    fn rejects_pairings_that_break_the_rules() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        let bad = [
            pairings(&[(1, 4)], None),                 // players 2 and 3 missing
            pairings(&[(1, 4), (2, 2)], None),         // player 2 twice, 3 missing
            pairings(&[(1, 4), (2, 9)], None),         // stranger
            pairings(&[(1, 4)], Some(2)),              // bye with an even count
            pairings(&[(1, 4), (2, 3), (1, 2)], None), // player 1 twice
        ];
        for p in bad {
            assert_eq!(
                t.add_round(p).unwrap_err(),
                TournamentError::InvalidPairings
            );
        }
        assert!(t.rounds().is_empty());
    }

    #[test]
    fn a_pair_cannot_meet_twice_in_single_round_robin() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        play_round(&mut t, 1, [Draw, Draw]);
        // 4-1 repeats round 1's 1-4 with colors reversed.
        assert_eq!(
            t.add_round(pairings(&[(4, 1), (3, 2)], None)).unwrap_err(),
            TournamentError::InvalidPairings
        );
    }

    #[test]
    fn double_round_robin_pairs_meet_once_with_each_color() {
        let mut t = started(4, PairingSystem::DoubleRoundRobin);
        assert_eq!(t.round_count(), 6);
        play_round(&mut t, 1, [Draw, Draw]);
        // Same colors again: refused.
        assert_eq!(
            t.add_round(pairings(&[(1, 4), (2, 3)], None)).unwrap_err(),
            TournamentError::InvalidPairings
        );
        // Colors reversed: fine.
        t.add_round(pairings(&[(4, 1), (3, 2)], None)).unwrap();
    }

    #[test]
    fn odd_count_needs_a_bye_once_per_cycle() {
        let mut t = started(3, PairingSystem::SingleRoundRobin);
        assert_eq!(t.round_count(), 3);
        assert_eq!(
            t.add_round(pairings(&[(2, 3)], None)).unwrap_err(),
            TournamentError::InvalidPairings
        );
        t.add_round(pairings(&[(2, 3)], Some(1))).unwrap();
        t.publish_round(1).unwrap();
        t.set_result(1, 1, Some(WhiteWin)).unwrap();
        t.close_round(1).unwrap();
        // Player 1 already had the bye.
        assert_eq!(
            t.add_round(pairings(&[(3, 2)], Some(1))).unwrap_err(),
            TournamentError::InvalidPairings
        );
        t.add_round(pairings(&[(1, 2)], Some(3))).unwrap();
        assert_eq!(t.round(2).unwrap().bye(), Some(id(3)));
    }

    // ---- Editing before publishing ----

    #[test]
    fn boards_and_colors_can_change_before_publishing() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        add_berger_4(&mut t, 1); // 1-4, 2-3

        t.move_board(1, 2, 1).unwrap(); // 2-3, 1-4
        t.swap_colors(1, 2).unwrap(); // 2-3, 4-1
        let games: Vec<_> = t
            .round(1)
            .unwrap()
            .games()
            .iter()
            .map(|g| (g.white, g.black))
            .collect();
        assert_eq!(games, [(id(2), id(3)), (id(4), id(1))]);

        assert_eq!(
            t.move_board(1, 1, 3).unwrap_err(),
            TournamentError::BoardNotFound
        );
        assert_eq!(
            t.swap_colors(1, 0).unwrap_err(),
            TournamentError::BoardNotFound
        );

        t.publish_round(1).unwrap();
        assert_eq!(
            t.move_board(1, 1, 2).unwrap_err(),
            TournamentError::RoundAlreadyPublished
        );
        assert_eq!(
            t.swap_colors(1, 1).unwrap_err(),
            TournamentError::RoundAlreadyPublished
        );
        assert_eq!(
            t.publish_round(1).unwrap_err(),
            TournamentError::RoundAlreadyPublished
        );
    }

    // ---- Results and closing ----

    #[test]
    fn results_only_in_published_rounds() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        add_berger_4(&mut t, 1);
        assert_eq!(
            t.set_result(1, 1, Some(WhiteWin)).unwrap_err(),
            TournamentError::RoundNotOpenForResults
        );
        t.publish_round(1).unwrap();
        t.set_result(1, 1, Some(WhiteWin)).unwrap();
        t.set_result(1, 1, None).unwrap();
        assert_eq!(results(&t, 1), [None, None]);
        assert_eq!(
            t.set_result(1, 3, Some(Draw)).unwrap_err(),
            TournamentError::BoardNotFound
        );
        assert_eq!(
            t.set_result(2, 1, Some(Draw)).unwrap_err(),
            TournamentError::RoundNotFound
        );
    }

    #[test]
    fn closing_needs_every_result_and_locks_the_round() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        add_berger_4(&mut t, 1);
        assert_eq!(
            t.close_round(1).unwrap_err(),
            TournamentError::RoundNotOpenForResults
        );
        t.publish_round(1).unwrap();
        t.set_result(1, 1, Some(WhiteForfeitWin)).unwrap();
        assert_eq!(
            t.close_round(1).unwrap_err(),
            TournamentError::MissingResults
        );
        t.set_result(1, 2, Some(Draw)).unwrap();
        t.close_round(1).unwrap();

        assert_eq!(
            t.set_result(1, 1, Some(BlackWin)).unwrap_err(),
            TournamentError::RoundClosed
        );
        assert_eq!(t.close_round(1).unwrap_err(), TournamentError::RoundClosed);
        assert_eq!(t.next_round_number(), Some(2));
    }

    #[test]
    fn closing_the_last_round_finishes_the_tournament() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        play_round(&mut t, 1, [WhiteWin, Draw]);
        play_round(&mut t, 2, [BlackWin, Draw]);
        assert_eq!(t.status(), TournamentStatus::Started);
        play_round(&mut t, 3, [Draw, DoubleForfeit]);
        assert_eq!(t.status(), TournamentStatus::Finished);
    }

    // ---- Corrections ----

    #[test]
    fn corrections_keep_the_original_and_record_why() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        play_round(&mut t, 1, [WhiteWin, Draw]);

        let c = t
            .correct_result(1, 1, Draw, "  Scoresheet showed a draw ", ts())
            .unwrap();
        assert_eq!(c.previous, WhiteWin);
        assert_eq!(c.reason, "Scoresheet showed a draw");
        assert_eq!(c.at, ts());

        assert_eq!(results(&t, 1), [Some(Draw), Some(Draw)]);
        assert_eq!(t.round(1).unwrap().games()[0].result, Some(WhiteWin));

        // A second correction starts from the corrected result.
        let c = t
            .correct_result(1, 1, BlackWin, "Arbiter decision", ts())
            .unwrap();
        assert_eq!(c.previous, Draw);
        assert_eq!(t.round(1).unwrap().corrections().len(), 2);
    }

    #[test]
    fn corrections_are_validated() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        add_berger_4(&mut t, 1);
        t.publish_round(1).unwrap();
        t.set_result(1, 1, Some(WhiteWin)).unwrap();
        assert_eq!(
            t.correct_result(1, 1, Draw, "x", ts()).unwrap_err(),
            TournamentError::RoundNotClosed
        );
        t.set_result(1, 2, Some(Draw)).unwrap();
        t.close_round(1).unwrap();

        let err = |t: &mut Tournament, board, result, reason: &str| {
            t.correct_result(1, board, result, reason, ts())
                .unwrap_err()
        };
        assert_eq!(
            err(&mut t, 1, WhiteWin, "x"),
            TournamentError::CorrectionUnchanged
        );
        assert_eq!(
            err(&mut t, 1, Draw, "   "),
            TournamentError::CorrectionReasonEmpty
        );
        assert_eq!(
            err(&mut t, 1, Draw, &"x".repeat(501)),
            TournamentError::CorrectionReasonTooLong
        );
        assert_eq!(err(&mut t, 3, Draw, "x"), TournamentError::BoardNotFound);
        assert!(t.round(1).unwrap().corrections().is_empty());
    }

    #[test]
    fn corrections_are_allowed_after_the_tournament_finishes() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        play_round(&mut t, 1, [Draw, Draw]);
        play_round(&mut t, 2, [Draw, Draw]);
        play_round(&mut t, 3, [Draw, Draw]);
        assert_eq!(t.status(), TournamentStatus::Finished);
        t.correct_result(2, 1, WhiteWin, "Late appeal upheld", ts())
            .unwrap();
        assert_eq!(results(&t, 2), [Some(WhiteWin), Some(Draw)]);
    }

    // ---- Withdrawals ----

    #[test]
    fn forfeit_remaining_fills_open_and_future_games() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        play_round(&mut t, 1, [WhiteWin, Draw]);
        add_berger_4(&mut t, 2); // 4-3, 1-2
        t.publish_round(2).unwrap();

        let w = t
            .withdraw(id(3), WithdrawalTreatment::ForfeitRemaining)
            .unwrap();
        assert_eq!(w.from_round, 2);
        // 4-3: player 3 (Black) forfeits.
        assert_eq!(results(&t, 2), [Some(WhiteForfeitWin), None]);
        assert_eq!(
            t.set_result(2, 1, Some(Draw)).unwrap_err(),
            TournamentError::ResultSetByWithdrawal
        );
        t.set_result(2, 2, Some(Draw)).unwrap();
        t.close_round(2).unwrap();

        // Round 3 (2-4, 3-1): player 3 (White) forfeits as soon as it's paired.
        add_berger_4(&mut t, 3);
        assert_eq!(results(&t, 3), [None, Some(BlackForfeitWin)]);
        // Round 1, played before the withdrawal, is untouched.
        assert_eq!(results(&t, 1), [Some(WhiteWin), Some(Draw)]);
    }

    #[test]
    fn annul_leaves_remaining_games_unplayed() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        play_round(&mut t, 1, [WhiteWin, Draw]);
        add_berger_4(&mut t, 2); // 4-3, 1-2
        t.publish_round(2).unwrap();

        t.withdraw(id(4), WithdrawalTreatment::Annul).unwrap();
        assert_eq!(results(&t, 2), [None, None]);
        assert_eq!(
            t.set_result(2, 1, Some(Draw)).unwrap_err(),
            TournamentError::ResultSetByWithdrawal
        );
        // The annulled game doesn't block closing; the other game does.
        assert_eq!(
            t.close_round(2).unwrap_err(),
            TournamentError::MissingResults
        );
        t.set_result(2, 2, Some(BlackWin)).unwrap();
        t.close_round(2).unwrap();

        add_berger_4(&mut t, 3); // 2-4, 3-1
        assert_eq!(results(&t, 3), [None, None]);
        let round3 = t.round(3).unwrap();
        assert!(t.annulled_unplayed(3, &round3.games()[0]));
        assert!(!t.annulled_unplayed(3, &round3.games()[1]));
    }

    #[test]
    fn withdrawing_after_finishing_this_rounds_game_starts_next_round() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        add_berger_4(&mut t, 1); // 1-4, 2-3
        t.publish_round(1).unwrap();
        t.set_result(1, 1, Some(BlackWin)).unwrap();

        let w = t
            .withdraw(id(1), WithdrawalTreatment::ForfeitRemaining)
            .unwrap();
        assert_eq!(w.from_round, 2);
        // The game already played keeps its result and can still be changed
        // while the round is open.
        t.set_result(1, 1, Some(Draw)).unwrap();
    }

    #[test]
    fn both_players_withdrawn_is_a_double_forfeit() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        play_round(&mut t, 1, [Draw, Draw]);
        t.withdraw(id(1), WithdrawalTreatment::ForfeitRemaining)
            .unwrap();
        t.withdraw(id(2), WithdrawalTreatment::ForfeitRemaining)
            .unwrap();
        add_berger_4(&mut t, 2); // 4-3, 1-2
        assert_eq!(results(&t, 2), [None, Some(DoubleForfeit)]);
    }

    #[test]
    fn withdrawal_rules() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        t.withdraw(id(1), WithdrawalTreatment::Annul).unwrap();
        assert_eq!(
            t.withdraw(id(1), WithdrawalTreatment::Annul).unwrap_err(),
            TournamentError::AlreadyWithdrawn
        );
        assert_eq!(
            t.withdraw(TournamentPlayerId(999), WithdrawalTreatment::Annul)
                .unwrap_err(),
            TournamentError::PlayerNotInTournament
        );
    }

    #[test]
    fn suggestion_follows_the_fifty_percent_guideline() {
        // 5 players: 4 games each (single round-robin).
        let mut t = started(5, PairingSystem::SingleRoundRobin);
        let berger_6 = [
            [(1, 6), (2, 5), (3, 4)],
            [(6, 4), (5, 3), (1, 2)],
            [(2, 6), (3, 1), (4, 5)],
        ];
        let suggest = |t: &Tournament| t.suggested_withdrawal_treatment(id(2)).unwrap();
        assert_eq!(suggest(&t), WithdrawalTreatment::Annul);

        for (number, round) in (1u16..).zip(berger_6) {
            let (games, bye): (Vec<_>, Vec<_>) =
                round.iter().partition(|(w, b)| *w != 6 && *b != 6);
            let bye = bye.first().map(|&(w, b)| if w == 6 { b } else { w });
            t.add_round(pairings(&games, bye)).unwrap();
            t.publish_round(number).unwrap();
            for board in 1..=2 {
                t.set_result(number, board, Some(Draw)).unwrap();
            }
            t.close_round(number).unwrap();
            // Player 2 plays in rounds 1 and 2, sits out round 3 (bye).
            let expected = if number == 1 {
                WithdrawalTreatment::Annul // 1 of 4
            } else {
                WithdrawalTreatment::ForfeitRemaining // 2 of 4 = 50%
            };
            assert_eq!(suggest(&t), expected, "after round {number}");
        }
    }

    // ---- Loading ----

    // ---- Round details ----

    #[test]
    fn round_details_show_boards_scores_and_missing_results() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        play_round(&mut t, 1, [WhiteWin, Draw]);
        add_berger_4(&mut t, 2);
        t.publish_round(2).unwrap();
        t.set_result(2, 2, Some(BlackWin)).unwrap();

        let d = t.round_details(2).unwrap();
        assert_eq!(d.status, RoundStatus::Published);
        assert_eq!(d.missing_results, 1);
        assert_eq!((d.boards[0].white, d.boards[0].black), (id(4), id(3)));
        assert_eq!(d.boards[1].result, Some(BlackWin));
        let score = |n| {
            d.scores_before
                .iter()
                .find(|s| s.player == id(n))
                .map(|s| s.points.half_points())
        };
        // Round 1: 1-4 1-0, 2-3 ½-½.
        assert_eq!(
            (score(1), score(2), score(3), score(4)),
            (Some(2), Some(1), Some(1), Some(0))
        );
        assert_eq!(
            t.round_details(3).unwrap_err(),
            TournamentError::RoundNotFound
        );
    }

    #[test]
    fn round_details_show_corrections_and_withdrawals() {
        let mut t = started(4, PairingSystem::SingleRoundRobin);
        play_round(&mut t, 1, [WhiteWin, Draw]);
        t.correct_result(1, 1, BlackWin, "Wrong slip", ts())
            .unwrap();
        let d = t.round_details(1).unwrap();
        assert_eq!(d.boards[0].result, Some(BlackWin));
        assert_eq!(d.boards[0].original, Some(WhiteWin));
        assert_eq!(d.boards[1].original, None);
        assert_eq!(d.corrections.len(), 1);

        add_berger_4(&mut t, 2);
        t.withdraw(id(3), WithdrawalTreatment::Annul).unwrap();
        let d = t.round_details(2).unwrap();
        // Board 1 is 4-3: not played; board 2 is 1-2: still to be played.
        assert!(d.boards[0].not_played && d.boards[0].set_by_withdrawal);
        assert!(!d.boards[1].not_played && !d.boards[1].set_by_withdrawal);
        assert_eq!(d.missing_results, 1);
        assert!(d.scores_before.iter().all(|s| s.player != id(3)));
    }

    #[test]
    fn from_parts_checks_round_numbering() {
        let t = started(4, PairingSystem::SingleRoundRobin);
        let base = TournamentParts {
            id: t.id(),
            settings: t.settings().clone(),
            status: TournamentStatus::Started,
            players: t.players().to_vec(),
            seeding: t.seeding(),
            rounds: vec![],
            withdrawals: vec![],
            first_color: None,
        };
        let round = |n| Round::from_parts(n, RoundStatus::Closed, vec![], None, vec![]);

        let ok = TournamentParts {
            rounds: vec![round(1), round(2)],
            ..base.clone()
        };
        assert!(Tournament::from_parts(ok).is_ok());

        let gap = TournamentParts {
            rounds: vec![round(1), round(3)],
            ..base.clone()
        };
        assert_eq!(
            Tournament::from_parts(gap).unwrap_err(),
            TournamentError::InconsistentRounds
        );

        let draft_with_rounds = TournamentParts {
            status: TournamentStatus::Draft,
            rounds: vec![round(1)],
            ..base
        };
        assert_eq!(
            Tournament::from_parts(draft_with_rounds).unwrap_err(),
            TournamentError::InconsistentRounds
        );
    }

    // ---- Absences (requested ½-point byes and known absences) ----

    fn absent(n: u16, kind: crate::AbsenceKind) -> Absence {
        Absence {
            player: id(n),
            kind,
        }
    }

    /// A 5-player event: round 1 with player 5 on a ½-point bye, round 2 with
    /// player 2 absent (0), both closed.
    fn with_absences() -> Tournament {
        use crate::AbsenceKind::*;
        let mut t = started(5, PairingSystem::SwissDutch);
        t.add_round_with_absences(
            pairings(&[(1, 4), (2, 3)], None),
            vec![absent(5, HalfPointBye)],
        )
        .unwrap();
        t.publish_round(1).unwrap();
        t.set_result(1, 1, Some(WhiteWin)).unwrap();
        t.set_result(1, 2, Some(Draw)).unwrap();
        t.close_round(1).unwrap();
        t.add_round_with_absences(
            pairings(&[(5, 1), (3, 4)], None),
            vec![absent(2, ZeroPointBye)],
        )
        .unwrap();
        t.publish_round(2).unwrap();
        t.set_result(2, 1, Some(WhiteWin)).unwrap();
        t.set_result(2, 2, Some(BlackWin)).unwrap();
        t.close_round(2).unwrap();
        t
    }

    #[test]
    fn absent_players_are_left_out_of_the_pairing() {
        use crate::AbsenceKind::*;
        let t = with_absences();
        let round = t.round(1).unwrap();
        assert_eq!(round.absence_of(id(5)), Some(HalfPointBye));
        assert_eq!(round.absence_of(id(1)), None);
        assert_eq!(round.bye(), None);
        assert_eq!(t.round(2).unwrap().absences(), [absent(2, ZeroPointBye)]);
        // Kept in start-number order whatever order they're given in.
        let mut u = started(6, PairingSystem::SwissDutch);
        u.add_round_with_absences(
            pairings(&[(1, 2), (3, 4)], None),
            vec![absent(6, ZeroPointBye), absent(5, HalfPointBye)],
        )
        .unwrap();
        assert_eq!(
            u.round(1).unwrap().absences(),
            [absent(5, HalfPointBye), absent(6, ZeroPointBye)]
        );
    }

    #[test]
    fn every_player_once_per_round_with_absences() {
        use crate::AbsenceKind::*;
        let try_round = |games: &[(u16, u16)], bye, absences| {
            let mut t = started(5, PairingSystem::SwissDutch);
            t.add_round_with_absences(pairings(games, bye), absences)
                .map(|_| ())
        };
        let invalid = Err(TournamentError::InvalidPairings);
        // Absent and paired at once.
        assert_eq!(
            try_round(&[(1, 4), (2, 3)], Some(5), vec![absent(1, HalfPointBye)]),
            invalid
        );
        // Absent twice.
        assert_eq!(
            try_round(
                &[(1, 4)],
                None,
                vec![
                    absent(2, HalfPointBye),
                    absent(2, ZeroPointBye),
                    absent(3, ZeroPointBye)
                ]
            ),
            invalid
        );
        // Two absent: the other three are paired with a pairing bye…
        assert_eq!(
            try_round(
                &[(1, 4)],
                Some(2),
                vec![absent(5, HalfPointBye), absent(3, ZeroPointBye)]
            ),
            Ok(())
        );
        // …and can't all be paired without one.
        assert_eq!(
            try_round(
                &[(1, 4)],
                None,
                vec![absent(5, HalfPointBye), absent(3, ZeroPointBye)]
            ),
            invalid
        );
        // One absent: the other four are paired without a bye.
        assert_eq!(
            try_round(&[(1, 4), (2, 3)], None, vec![absent(5, HalfPointBye)]),
            Ok(())
        );
        assert_eq!(
            try_round(&[(1, 4), (2, 3)], None, vec![absent(9, HalfPointBye)]),
            Err(TournamentError::PlayerNotInTournament)
        );
    }

    #[test]
    fn absences_score_without_a_game() {
        let t = with_absences();
        let s = t.standings().unwrap();
        let of = |n| s.ranked.iter().find(|r| r.player == id(n)).unwrap();
        // Player 5: ½ (bye asked for) + 1 (beat player 1).
        assert_eq!(of(5).points, crate::Points::from_half_points(3));
        // Player 2: ½ (draw) + 0 (absent).
        assert_eq!(of(2).points, crate::Points::HALF);
        // A ½-point bye is not a win.
        let wins = |n: u16| {
            of(n)
                .tiebreaks
                .iter()
                .find(|tb| tb.tiebreak == crate::Tiebreak::Wins)
                .and_then(|tb| tb.value)
        };
        assert_eq!(wins(5), Some(crate::TiebreakValue::Count(1)));
    }

    #[test]
    fn absences_show_in_colors_crosstable_and_round_details() {
        use crate::AbsenceKind::*;
        use crate::RoundColor;
        let t = with_absences();
        let colors = t.color_history();
        let row = |n| colors.rows.iter().find(|r| r.player == id(n)).unwrap();
        let of = |n: u16| row(n).cells.iter().map(|c| c.color).collect::<Vec<_>>();
        assert_eq!(of(5), [RoundColor::HalfPointBye, RoundColor::White]);
        assert_eq!(of(2), [RoundColor::White, RoundColor::ZeroPointBye]);

        let table = t.crosstable().unwrap();
        let line = |n| {
            table
                .rows
                .iter()
                .find(|r| r.standing.player == id(n))
                .unwrap()
        };
        assert_eq!(
            line(5).absences,
            [crate::RoundAbsence {
                round: 1,
                kind: HalfPointBye
            }]
        );
        assert!(line(5).byes.is_empty());

        assert_eq!(
            t.round_details(2).unwrap().absences,
            [absent(2, ZeroPointBye)]
        );
    }

    // ---- Swiss rules ----

    /// Pairs, publishes, fills (White wins) and closes the next round.
    fn play_swiss(
        t: &mut Tournament,
        games: &[(u16, u16)],
        bye: Option<u16>,
        absences: Vec<Absence>,
    ) {
        let number = u16::try_from(t.rounds().len() + 1).unwrap();
        t.add_round_with_absences(pairings(games, bye), absences)
            .unwrap();
        t.publish_round(number).unwrap();
        for board in 1..=u16::try_from(games.len()).unwrap() {
            let game = t.round(number).unwrap().game(board).unwrap().clone();
            if !t.set_by_withdrawal(number, &game) {
                t.set_result(number, board, Some(WhiteWin)).unwrap();
            }
        }
        t.close_round(number).unwrap();
    }

    #[test]
    fn swiss_has_its_own_round_count_within_a_round_robin() {
        let t = started(6, PairingSystem::SwissDutch);
        assert_eq!(t.round_count(), 5);
        // More rounds than a round-robin of the players can't start.
        let mut t = Tournament::new(
            TournamentId(2),
            TournamentSettings::new(SettingsInput {
                pairing_system: PairingSystem::SwissDutch,
                swiss: crate::SwissSettings {
                    rounds: 4,
                    ..Default::default()
                },
                ..settings_input()
            })
            .unwrap(),
        );
        for n in 1..=4u16 {
            let player = Player {
                id: PlayerId(i64::from(n)),
                details: PlayerDetails::new(PlayerInput {
                    surname: format!("P{n}"),
                    first_name: "A".into(),
                    ..Default::default()
                })
                .unwrap(),
            };
            t.add_player(id(n), &player).unwrap();
        }
        t.assign_start_numbers(SeedingRequest::ByRating).unwrap();
        assert_eq!(t.start(), Err(TournamentError::TooManyRounds));
    }

    #[test]
    fn the_first_color_is_decided_once() {
        let mut t = started(6, PairingSystem::SwissDutch);
        assert_eq!(t.first_color(), None);
        // Drawn by lot (the default): the drawn color is used, then kept.
        assert_eq!(t.decide_first_color(Color::Black), Ok(Color::Black));
        assert_eq!(t.decide_first_color(Color::White), Ok(Color::Black));
        assert_eq!(t.first_color(), Some(Color::Black));

        // Set in the settings: the lot is ignored.
        let mut white = Tournament::new(
            TournamentId(3),
            TournamentSettings::new(SettingsInput {
                pairing_system: PairingSystem::SwissDutch,
                swiss: crate::SwissSettings {
                    first_color: FirstColor::White,
                    ..Default::default()
                },
                ..settings_input()
            })
            .unwrap(),
        );
        assert_eq!(
            white.decide_first_color(Color::Black),
            Err(TournamentError::NotStarted)
        );
        white.status = TournamentStatus::Started;
        assert_eq!(white.decide_first_color(Color::Black), Ok(Color::White));
    }

    #[test]
    fn swiss_refuses_rematches_and_a_second_pairing_bye() {
        let mut t = started(5, PairingSystem::SwissDutch);
        play_swiss(&mut t, &[(1, 2), (3, 4)], Some(5), vec![]);
        // 1 and 2 have met.
        assert_eq!(
            t.add_round(pairings(&[(2, 1), (3, 5)], Some(4)))
                .map(|_| ()),
            Err(TournamentError::InvalidPairings)
        );
        // 5 already had the pairing bye.
        assert_eq!(
            t.add_round(pairings(&[(1, 3), (2, 4)], Some(5)))
                .map(|_| ()),
            Err(TournamentError::InvalidPairings)
        );
        assert!(t.add_round(pairings(&[(1, 3), (2, 5)], Some(4))).is_ok());
    }

    #[test]
    fn swiss_leaves_withdrawn_players_out() {
        let mut t = started(6, PairingSystem::SwissDutch);
        play_swiss(&mut t, &[(1, 2), (3, 4), (5, 6)], None, vec![]);
        t.withdraw(id(6), WithdrawalTreatment::ForfeitRemaining)
            .unwrap();
        // Player 6 may not be paired, given the bye or marked absent…
        assert_eq!(
            t.add_round(pairings(&[(1, 3), (2, 6), (4, 5)], None))
                .map(|_| ()),
            Err(TournamentError::PlayerWithdrawn)
        );
        assert_eq!(
            t.add_round(pairings(&[(1, 3), (2, 4)], Some(6)))
                .map(|_| ()),
            Err(TournamentError::PlayerWithdrawn)
        );
        assert_eq!(
            t.add_round_with_absences(
                pairings(&[(1, 3), (2, 4)], Some(5)),
                vec![absent(6, crate::AbsenceKind::ZeroPointBye)]
            )
            .map(|_| ()),
            Err(TournamentError::PlayerWithdrawn)
        );
        // …and the other five are paired with a bye.
        assert!(t.add_round(pairings(&[(1, 3), (2, 4)], Some(5))).is_ok());
    }

    #[test]
    fn half_point_byes_stay_within_the_limits() {
        use crate::AbsenceKind::*;
        // 6 players, 5 rounds; at most 1 ½-point bye each, none in rounds 4–5.
        let mut t = started(6, PairingSystem::SwissDutch);
        play_swiss(
            &mut t,
            &[(1, 2), (3, 4)],
            None,
            vec![absent(5, HalfPointBye), absent(6, ZeroPointBye)],
        );
        // Player 5 has used their ½-point bye; absences (0) have no limit.
        assert_eq!(
            t.add_round_with_absences(
                pairings(&[(1, 3), (2, 4)], None),
                vec![absent(5, HalfPointBye), absent(6, ZeroPointBye)]
            )
            .map(|_| ()),
            Err(TournamentError::TooManyHalfByes)
        );
        play_swiss(
            &mut t,
            &[(1, 3), (2, 4)],
            None,
            vec![absent(5, ZeroPointBye), absent(6, ZeroPointBye)],
        );
        play_swiss(&mut t, &[(1, 4), (2, 3), (5, 6)], None, vec![]);
        // Round 4 is one of the last two: no ½-point byes.
        assert_eq!(
            t.add_round_with_absences(
                pairings(&[(1, 5), (2, 6)], None),
                vec![absent(3, HalfPointBye), absent(4, ZeroPointBye)]
            )
            .map(|_| ()),
            Err(TournamentError::HalfByeNotAllowed)
        );
        assert!(
            t.add_round_with_absences(
                pairings(&[(1, 5), (2, 6)], None),
                vec![absent(3, ZeroPointBye), absent(4, ZeroPointBye)]
            )
            .is_ok()
        );
    }

    #[test]
    fn only_swiss_leaves_players_out() {
        let mut t = started(5, PairingSystem::SingleRoundRobin);
        assert_eq!(
            t.add_round_with_absences(
                pairings(&[(1, 4), (2, 3)], None),
                vec![absent(5, crate::AbsenceKind::HalfPointBye)]
            )
            .map(|_| ()),
            Err(TournamentError::AbsencesOnlyInSwiss)
        );
    }

    #[test]
    fn says_why_no_round_can_be_paired() {
        let mut t = started(4, PairingSystem::SwissDutch);
        assert_eq!(t.round_to_pair(), Ok(1));
        t.add_round(pairings(&[(1, 2), (3, 4)], None)).unwrap();
        assert_eq!(
            t.round_to_pair(),
            Err(TournamentError::PreviousRoundNotClosed)
        );
        t.publish_round(1).unwrap();
        t.set_result(1, 1, Some(WhiteWin)).unwrap();
        t.set_result(1, 2, Some(WhiteWin)).unwrap();
        t.close_round(1).unwrap();
        assert_eq!(t.round_to_pair(), Ok(2));
        for (number, games) in [(2, [(1, 3), (2, 4)]), (3, [(1, 4), (2, 3)])] {
            play_swiss(&mut t, &games, None, vec![]);
            assert_eq!(t.rounds().len(), number);
        }
        assert_eq!(t.status(), TournamentStatus::Finished);
        assert_eq!(t.round_to_pair(), Err(TournamentError::NotStarted));
    }

    #[test]
    fn swiss_may_pair_again_after_a_forfeit() {
        let mut t = started(6, PairingSystem::SwissDutch);
        t.add_round(pairings(&[(1, 2), (3, 4), (5, 6)], None))
            .unwrap();
        t.publish_round(1).unwrap();
        t.set_result(1, 1, Some(WhiteForfeitWin)).unwrap();
        t.set_result(1, 2, Some(WhiteWin)).unwrap();
        t.set_result(1, 3, Some(Draw)).unwrap();
        t.close_round(1).unwrap();
        // 3–4 was played: no rematch.
        assert_eq!(
            t.add_round(pairings(&[(2, 1), (4, 3), (5, 6)], None))
                .map(|_| ()),
            Err(TournamentError::InvalidPairings)
        );
        // 1–2 wasn't played (forfeit), so they may meet.
        assert!(
            t.add_round(pairings(&[(2, 1), (3, 5), (4, 6)], None))
                .is_ok()
        );
    }

    #[test]
    fn swiss_withdrawals_keep_the_games_played() {
        let mut t = started(6, PairingSystem::SwissDutch);
        assert_eq!(
            t.withdraw(id(3), WithdrawalTreatment::Annul).map(|_| ()),
            Err(TournamentError::AnnulOnlyInRoundRobin)
        );
        assert!(
            t.withdraw(id(3), WithdrawalTreatment::ForfeitRemaining)
                .is_ok()
        );
    }

    #[test]
    fn swiss_crosstable_lists_each_round() {
        use crate::{AbsenceKind, Points, RoundCellKind};
        let mut t = started(5, PairingSystem::SwissDutch);
        play_swiss(
            &mut t,
            &[(1, 2), (3, 4)],
            None,
            vec![absent(5, AbsenceKind::HalfPointBye)],
        );
        play_swiss(&mut t, &[(4, 1), (2, 5)], Some(3), vec![]);
        let table = t.crosstable().unwrap();
        assert!(table.swiss);
        let row_of = |n: u16| {
            table
                .rows
                .iter()
                .position(|r| r.standing.player == id(n))
                .unwrap()
        };
        // Every game appears from both sides, pointing at each other's row.
        for (r, row) in table.rows.iter().enumerate() {
            assert_eq!(row.rounds.len(), 2);
            for cell in &row.rounds {
                let Some(opponent) = cell.opponent else {
                    continue;
                };
                let other =
                    table.rows[usize::from(opponent) - 1].rounds[usize::from(cell.round) - 1];
                assert_eq!(other.opponent, Some(u16::try_from(r + 1).unwrap()));
                assert_ne!(other.color, cell.color);
                assert_eq!(other.points.half_points() + cell.points.half_points(), 2);
            }
        }
        let five = &table.rows[row_of(5)].rounds;
        assert_eq!(five[0].kind, RoundCellKind::HalfPointBye);
        assert_eq!(five[0].points, Points::HALF);
        assert_eq!(five[1].kind, RoundCellKind::Game);
        let three = &table.rows[row_of(3)].rounds;
        assert_eq!(three[1].kind, RoundCellKind::PairingBye);
        assert_eq!(three[1].opponent, None);
        let one = &table.rows[row_of(1)].rounds;
        assert_eq!(one[0].opponent, Some(u16::try_from(row_of(2) + 1).unwrap()));
        assert_eq!(one[0].color, Some(Color::White));
    }
}
