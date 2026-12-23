//! Tauri commands: validate input → call crates → return result. No business logic here.

pub mod data;
pub mod events;
pub mod fide_list;
pub mod local_ratings;
pub mod marathons;
pub mod players;
pub mod print;
pub mod rounds;
pub mod settings;
pub mod statistics;
pub mod tournaments;
pub mod trf;

use tauri_specta::{Builder, collect_commands};

/// Path of the generated TypeScript bindings. Never edit that file by hand.
#[cfg(any(debug_assertions, test))]
const BINDINGS_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../frontend/src/lib/bindings.ts"
);

/// All commands and events exposed to the frontend.
pub fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new().commands(collect_commands![
        settings::get_language,
        settings::set_language,
        settings::get_theme,
        settings::set_theme,
        settings::get_show_medals,
        settings::set_show_medals,
        settings::get_highlight_color,
        settings::set_highlight_color,
        settings::get_menu_layout,
        settings::set_menu_layout,
        settings::get_print_template,
        settings::set_print_template,
        statistics::get_club_statistics,
        statistics::get_player_statistics,
        statistics::get_tournament_statistics,
        events::list_events,
        events::tournament_event,
        events::join_tournaments,
        events::split_into_groups,
        events::update_event,
        events::add_event_group,
        events::remove_event_group,
        events::separate_event,
        players::list_players,
        players::create_player,
        players::update_player,
        players::entry_name_differences,
        players::sync_entry_names,
        players::delete_player,
        fide_list::get_fide_list_info,
        fide_list::search_fide_list,
        fide_list::import_fide_list,
        fide_list::preview_fide_rating_updates,
        fide_list::apply_fide_rating_updates,
        fide_list::link_fide_players,
        data::data_summary,
        data::export_data,
        data::prepare_import,
        data::cancel_import,
        data::apply_import,
        local_ratings::get_local_ratings,
        local_ratings::get_local_rating_reports,
        local_ratings::get_local_ratings_before,
        local_ratings::get_local_start_rating,
        local_ratings::set_local_start_rating,
        marathons::list_marathons,
        marathons::get_marathon,
        marathons::default_marathon_place_points,
        marathons::create_marathon,
        marathons::update_marathon,
        marathons::delete_marathon,
        marathons::add_marathon_stage,
        marathons::remove_marathon_stage,
        marathons::get_marathon_standings,
        tournaments::list_tournaments,
        tournaments::get_tournament,
        tournaments::create_tournament,
        tournaments::update_tournament_settings,
        tournaments::delete_tournament,
        tournaments::add_tournament_players,
        tournaments::remove_tournament_player,
        tournaments::assign_start_numbers,
        tournaments::start_tournament,
        tournaments::undo_start_tournament,
        rounds::pair_next_round,
        rounds::move_board,
        rounds::swap_colors,
        rounds::publish_round,
        rounds::set_result,
        rounds::set_game_kind,
        rounds::set_round_game_kind,
        rounds::set_start_position,
        rounds::get_start_position,
        rounds::close_round,
        rounds::correct_result,
        rounds::withdraw_player,
        rounds::suggest_withdrawal_treatment,
        rounds::get_round,
        rounds::get_standings,
        rounds::get_crosstable,
        rounds::get_category_standings,
        rounds::get_rating_reports,
        rounds::set_k_factor,
        rounds::get_color_history,
        print::print_pairings,
        print::print_result_slips,
        print::print_player_list,
        print::print_colors,
        print::print_all_pairings,
        print::print_standings,
        print::print_crosstable,
        print::save_pdf,
        trf::export_trf,
    ])
}

/// Writes `frontend/src/lib/bindings.ts` from the registered commands and types.
#[cfg(any(debug_assertions, test))]
pub fn export_bindings(builder: &Builder<tauri::Wry>) -> Result<(), String> {
    builder
        .export(
            specta_typescript::Typescript::default().header("// @ts-nocheck"),
            BINDINGS_PATH,
        )
        .map_err(|err| err.to_string())
}

#[cfg(test)]
mod tests {
    /// `cargo test` keeps the frontend bindings up to date without launching the app.
    #[test]
    fn export_typescript_bindings() {
        super::export_bindings(&super::specta_builder()).unwrap();
    }
}
