//! ChessForge domain model.
//!
//! Pure logic only: no database, filesystem, clock, randomness or network.
//! Anything like that is passed in as an argument.

mod language;

pub use language::{Language, UnknownLanguage};
