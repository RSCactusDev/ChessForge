//! Where the app's main menu sits, chosen in Settings.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// The main menu: tabs across the top, or a sidebar down the left.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum MenuLayout {
    /// Tabs in the header across the top.
    Horizontal,
    /// A sidebar down the left, with the menu's names.
    Vertical,
    /// A narrow sidebar down the left: the app icon and the menu as icons only —
    /// the default.
    #[default]
    VerticalIcons,
}

impl MenuLayout {
    pub const ALL: [MenuLayout; 3] = [
        MenuLayout::Horizontal,
        MenuLayout::Vertical,
        MenuLayout::VerticalIcons,
    ];

    /// The code used in settings.
    pub fn code(self) -> &'static str {
        match self {
            MenuLayout::Horizontal => "horizontal",
            MenuLayout::Vertical => "vertical",
            MenuLayout::VerticalIcons => "verticalIcons",
        }
    }
}

impl fmt::Display for MenuLayout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// The code isn't a known menu layout.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown menu layout code: {0}")]
pub struct UnknownMenuLayout(pub String);

impl FromStr for MenuLayout {
    type Err = UnknownMenuLayout;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        MenuLayout::ALL
            .into_iter()
            .find(|l| l.code() == s)
            .ok_or_else(|| UnknownMenuLayout(s.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip_and_unknown_ones_are_refused() {
        for layout in MenuLayout::ALL {
            assert_eq!(layout.code().parse::<MenuLayout>(), Ok(layout));
        }
        assert_eq!(MenuLayout::default(), MenuLayout::VerticalIcons);
        assert!("diagonal".parse::<MenuLayout>().is_err());
    }
}
