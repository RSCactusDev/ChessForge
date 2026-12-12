use chessforge_domain::{
    Crosstable, GameResult, KFactor, RatingReport, RoundDetails, Standings, TournamentDetails,
    TournamentError, TournamentId, TournamentPlayerId, WithdrawalTreatment,
};
use chessforge_pairing::{Pairer, PairingError, PairingRequest, RoundRobinPairer};
use tauri::State;

use crate::error::ErrorCode;
use crate::state::AppState;

/// Runs a change on a tournament and returns it as saved.
macro_rules! change {
    ($state:expr, $id:expr, |$t:ident, $ctx:ident| $body:expr) => {{
        let (_, tournament) = $state
            .storage
            .update_tournament($id, |$t, $ctx| -> Result<(), ErrorCode> {
                $body;
                Ok(())
            })
            .await?;
        Ok(tournament.details())
    }};
}

/// Pairs the next round from the start numbers (Berger tables). It starts as pending.
#[tauri::command]
pub async fn pair_next_round(
    state: State<'_, AppState>,
    id: TournamentId,
) -> Result<TournamentDetails, ErrorCode> {
    change!(state, id, |t, _ctx| {
        let players = t.seeded_players().ok_or(TournamentError::NotSeeded)?;
        let round = u16::try_from(t.rounds().len())
            .map_err(|_| TournamentError::AllRoundsPaired)?
            .saturating_add(1);
        let pairings = RoundRobinPairer::for_settings(t.settings())
            .pair_round(&PairingRequest {
                round,
                players: &players,
            })
            .map_err(|err| match err {
                PairingError::TooFewPlayers => TournamentError::TooFewPlayers,
                PairingError::InvalidStartNumbers => TournamentError::InconsistentStartNumbers,
                PairingError::RoundOutOfRange { .. } => TournamentError::AllRoundsPaired,
            })?;
        t.add_round(pairings)?
    })
}

/// Moves a game to another board (pending rounds only).
#[tauri::command]
pub async fn move_board(
    state: State<'_, AppState>,
    id: TournamentId,
    round: u16,
    from: u16,
    to: u16,
) -> Result<TournamentDetails, ErrorCode> {
    change!(state, id, |t, _ctx| t.move_board(round, from, to)?)
}

/// Swaps the colors of a game (pending rounds only).
#[tauri::command]
pub async fn swap_colors(
    state: State<'_, AppState>,
    id: TournamentId,
    round: u16,
    board: u16,
) -> Result<TournamentDetails, ErrorCode> {
    change!(state, id, |t, _ctx| t.swap_colors(round, board)?)
}

/// Publishes a round: pairings are final and results can be entered.
#[tauri::command]
pub async fn publish_round(
    state: State<'_, AppState>,
    id: TournamentId,
    round: u16,
) -> Result<TournamentDetails, ErrorCode> {
    change!(state, id, |t, _ctx| t.publish_round(round)?)
}

/// Enters (or clears, with `null`) a result in a published round.
#[tauri::command]
pub async fn set_result(
    state: State<'_, AppState>,
    id: TournamentId,
    round: u16,
    board: u16,
    result: Option<GameResult>,
) -> Result<TournamentDetails, ErrorCode> {
    change!(state, id, |t, _ctx| t.set_result(round, board, result)?)
}

/// Closes a round once every game has a result. Its results become final.
#[tauri::command]
pub async fn close_round(
    state: State<'_, AppState>,
    id: TournamentId,
    round: u16,
) -> Result<TournamentDetails, ErrorCode> {
    change!(state, id, |t, _ctx| t.close_round(round)?)
}

/// Corrects a result in a closed round, recording the reason and the time (UTC).
#[tauri::command]
pub async fn correct_result(
    state: State<'_, AppState>,
    id: TournamentId,
    round: u16,
    board: u16,
    corrected: GameResult,
    reason: String,
) -> Result<TournamentDetails, ErrorCode> {
    change!(state, id, |t, ctx| t.correct_result(
        round,
        board,
        corrected,
        &reason,
        ctx.now()
    )?)
}

/// Records a player's withdrawal, with the treatment the arbiter chose.
#[tauri::command]
pub async fn withdraw_player(
    state: State<'_, AppState>,
    id: TournamentId,
    player: TournamentPlayerId,
    treatment: WithdrawalTreatment,
) -> Result<TournamentDetails, ErrorCode> {
    change!(state, id, |t, _ctx| t.withdraw(player, treatment)?)
}

/// FIDE's guideline for a withdrawal, shown to the arbiter as a hint.
#[tauri::command]
pub async fn suggest_withdrawal_treatment(
    state: State<'_, AppState>,
    id: TournamentId,
    player: TournamentPlayerId,
) -> Result<WithdrawalTreatment, ErrorCode> {
    let t = state.storage.tournament(id).await?;
    Ok(t.suggested_withdrawal_treatment(player)?)
}

/// One round with its boards, scores before it and missing results.
#[tauri::command]
pub async fn get_round(
    state: State<'_, AppState>,
    id: TournamentId,
    round: u16,
) -> Result<RoundDetails, ErrorCode> {
    let t = state.storage.tournament(id).await?;
    Ok(t.round_details(round)?)
}

/// Standings after a closed round (`null`: after the last closed round).
#[tauri::command]
pub async fn get_standings(
    state: State<'_, AppState>,
    id: TournamentId,
    after_round: Option<u16>,
) -> Result<Standings, ErrorCode> {
    let t = state.storage.tournament(id).await?;
    Ok(match after_round {
        Some(round) => t.standings_after(round)?,
        None => t.standings()?,
    })
}

/// The crosstable after a closed round (`null`: after the last closed round).
#[tauri::command]
pub async fn get_crosstable(
    state: State<'_, AppState>,
    id: TournamentId,
    after_round: Option<u16>,
) -> Result<Crosstable, ErrorCode> {
    let t = state.storage.tournament(id).await?;
    Ok(match after_round {
        Some(round) => t.crosstable_after(round)?,
        None => t.crosstable()?,
    })
}

/// Rating calculations after a closed round (`null`: after the last closed round).
#[tauri::command]
pub async fn get_rating_reports(
    state: State<'_, AppState>,
    id: TournamentId,
    after_round: Option<u16>,
) -> Result<Vec<RatingReport>, ErrorCode> {
    let t = state.storage.tournament(id).await?;
    Ok(match after_round {
        Some(round) => t.rating_reports_after(round)?,
        None => t.rating_reports()?,
    })
}

/// Confirms a player's K-factor (1–40), or goes back to the app's suggestion (`null`).
/// Allowed at any time: it only changes the rating estimate.
#[tauri::command]
pub async fn set_k_factor(
    state: State<'_, AppState>,
    id: TournamentId,
    player: TournamentPlayerId,
    k_factor: Option<u8>,
) -> Result<TournamentDetails, ErrorCode> {
    let k_factor = k_factor.map(KFactor::new).transpose()?;
    change!(state, id, |t, _ctx| t.set_k_factor(player, k_factor)?)
}

/// Each player's colors round by round, with runs of three or more flagged.
#[tauri::command]
pub async fn get_color_history(
    state: State<'_, AppState>,
    id: TournamentId,
) -> Result<chessforge_domain::ColorHistory, ErrorCode> {
    Ok(state.storage.tournament(id).await?.color_history())
}
