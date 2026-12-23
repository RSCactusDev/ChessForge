use duelio_domain::{
    Absence, CategoryFilter, CategoryStandings, Color, Crosstable, GameKind, GameResult, KFactor,
    RatingReport, RoundDetails, Standings, StartPosition, StartPositionBoard, TournamentDetails,
    TournamentError, TournamentId, TournamentPlayerId, WithdrawalTreatment,
};
use duelio_pairing::{BbpPairer, Pairer, PairingRequest, RoundRobinPairer};
use tauri::State;

use crate::error::ErrorCode;
use crate::state::AppState;

/// Runs a change on a tournament and returns it as saved.
macro_rules! change {
    ($state:expr, $id:expr, |$t:ident, $ctx:ident| $body:expr) => {{
        let (_, tournament) = $state
            .storage()
            .update_tournament($id, |$t, $ctx| -> Result<(), ErrorCode> {
                $body;
                Ok(())
            })
            .await?;
        Ok(tournament.details())
    }};
}

/// Pairs the next round. It starts as pending.
///
/// - Round-robin: from the start numbers (Berger tables); `absences` must be empty.
/// - Swiss (Dutch): by bbpPairings, leaving out `absences` (½-point byes and known
///   absences) and withdrawn players. `lot` is a color drawn by lot in the
///   frontend; it decides the top seed's color in round 1 when the settings say
///   to draw, and is ignored otherwise and in later rounds.
///
/// `drawn_position` is a Chess960 position drawn by lot in the frontend, used only
/// when the tournament has a new one each round.
#[tauri::command]
pub async fn pair_next_round(
    state: State<'_, AppState>,
    id: TournamentId,
    absences: Vec<Absence>,
    lot: Color,
    drawn_position: StartPosition,
) -> Result<TournamentDetails, ErrorCode> {
    let program = bbp_program();
    change!(state, id, |t, _ctx| {
        let players = t.seeded_players().ok_or(TournamentError::NotSeeded)?;
        let round = t.round_to_pair()?;
        if !t.settings().pairing_system().is_swiss() {
            let pairings = RoundRobinPairer::for_settings(t.settings())
                .pair_round(&PairingRequest {
                    round,
                    players: &players,
                    trf: None,
                })
                .map_err(ErrorCode::from)?;
            t.add_round_with_absences(pairings, absences)?
        } else {
            let first_color = t.decide_first_color(lot)?;
            let trf = duelio_trf::pairing_input(t, round, &absences, first_color)?;
            let pairings = BbpPairer::new(&program, t.round_count())
                .pair_round(&PairingRequest {
                    round,
                    players: &players,
                    trf: Some(&trf.to_string()),
                })
                .map_err(ErrorCode::from)?;
            // The domain checks bbpPairings' result: everyone once, no rematch, at
            // most one pairing bye each, the ½-point bye limits.
            t.add_round_with_absences(pairings, absences)?
        };
        t.use_drawn_position(round, drawn_position)?
    })
}

/// Where the bundled bbpPairings is: next to the app's executable (Tauri puts
/// `externalBin` programs there, in development too), `.exe` on Windows.
fn bbp_program() -> std::path::PathBuf {
    let name = format!("bbpPairings{}", std::env::consts::EXE_SUFFIX);
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(&name)))
        .unwrap_or_else(|| name.into())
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

/// Chess + checkers: sets the game one board plays (until the round is closed).
#[tauri::command]
pub async fn set_game_kind(
    state: State<'_, AppState>,
    id: TournamentId,
    round: u16,
    board: u16,
    kind: GameKind,
) -> Result<TournamentDetails, ErrorCode> {
    change!(state, id, |t, _ctx| t.set_game_kind(round, board, kind)?)
}

/// Chess + checkers: sets the game every board of a round plays.
#[tauri::command]
pub async fn set_round_game_kind(
    state: State<'_, AppState>,
    id: TournamentId,
    round: u16,
    kind: GameKind,
) -> Result<TournamentDetails, ErrorCode> {
    change!(state, id, |t, _ctx| t.set_round_game_kind(round, kind)?)
}

/// Chess960: changes a round's starting position (until its first result).
#[tauri::command]
pub async fn set_start_position(
    state: State<'_, AppState>,
    id: TournamentId,
    round: u16,
    position: StartPosition,
) -> Result<TournamentDetails, ErrorCode> {
    change!(state, id, |t, _ctx| t
        .set_start_position(round, position)?)
}

/// The pieces of a Chess960 starting position, to show it on a board.
#[tauri::command]
pub fn get_start_position(position: StartPosition) -> StartPositionBoard {
    position.board()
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
    let t = state.storage().tournament(id).await?;
    Ok(t.suggested_withdrawal_treatment(player)?)
}

/// One round with its boards, scores before it and missing results.
#[tauri::command]
pub async fn get_round(
    state: State<'_, AppState>,
    id: TournamentId,
    round: u16,
) -> Result<RoundDetails, ErrorCode> {
    let t = state.storage().tournament(id).await?;
    Ok(t.round_details(round)?)
}

/// Standings after a closed round (`null`: after the last closed round).
#[tauri::command]
pub async fn get_standings(
    state: State<'_, AppState>,
    id: TournamentId,
    after_round: Option<u16>,
) -> Result<Standings, ErrorCode> {
    let t = state.storage().tournament(id).await?;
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
    let t = state.storage().tournament(id).await?;
    Ok(match after_round {
        Some(round) => t.crosstable_after(round)?,
        None => t.crosstable()?,
    })
}

/// Places among the players a filter matches (city, age, women/men), after a closed
/// round (`null`: after the last closed round).
#[tauri::command]
pub async fn get_category_standings(
    state: State<'_, AppState>,
    id: TournamentId,
    after_round: Option<u16>,
    filter: CategoryFilter,
) -> Result<CategoryStandings, ErrorCode> {
    let t = state.storage().tournament(id).await?;
    let standings = match after_round {
        Some(round) => t.standings_after(round)?,
        None => t.standings()?,
    };
    Ok(t.category_standings(&standings, filter))
}

/// Rating calculations after a closed round (`null`: after the last closed round).
#[tauri::command]
pub async fn get_rating_reports(
    state: State<'_, AppState>,
    id: TournamentId,
    after_round: Option<u16>,
) -> Result<Vec<RatingReport>, ErrorCode> {
    let t = state.storage().tournament(id).await?;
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
) -> Result<duelio_domain::ColorHistory, ErrorCode> {
    Ok(state.storage().tournament(id).await?.color_history())
}
