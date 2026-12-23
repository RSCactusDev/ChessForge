//! TRF (FIDE Tournament Report File), the TRF16 layout ("Format of TRF", approved
//! Elista 2015): reading and writing ([`TrfFile`]) and export from a tournament
//! ([`export`]). Also FIDE's monthly rating list ([`FideListLayout`]).
//!
//! Column positions are counted in characters (not bytes), so names with
//! Lithuanian letters keep their columns. Lines end with CR LF, as the format asks
//! for a carriage return at the end of each line.

mod export;
mod fide_list;
mod file;

pub use export::{ExportError, export, pairing_input};
pub use fide_list::{FideLineError, FideListError, FideListLayout};
pub use file::{TrfColor, TrfError, TrfFile, TrfLine, TrfPlayer, TrfResult, TrfRound};
