use chessforge_domain::{HighlightColor, Language, MenuLayout, PrintTemplate, Rating, Theme};

use crate::{Storage, StorageError};

const LANGUAGE_KEY: &str = "language";
const THEME_KEY: &str = "theme";
const PRINT_TEMPLATE_KEY: &str = "print_template";
const MENU_LAYOUT_KEY: &str = "menu_layout";
const HIGHLIGHT_COLOR_KEY: &str = "highlight_color";
const LOCAL_START_RATING_KEY: &str = "local_start_rating";
const SHOW_MEDALS_KEY: &str = "show_medals";

/// The local starting rating for players without a FIDE rating, until changed.
pub const DEFAULT_LOCAL_START_RATING: u16 = 1200;

impl Storage {
    /// The saved UI language, or `None` if it was never set (first launch).
    pub async fn language(&self) -> Result<Option<Language>, StorageError> {
        let Some(value) = self.get_setting(LANGUAGE_KEY).await? else {
            return Ok(None);
        };
        value
            .parse()
            .map(Some)
            .map_err(|_| StorageError::InvalidSetting {
                key: LANGUAGE_KEY,
                value,
            })
    }

    /// Saves the UI language.
    pub async fn set_language(&self, language: Language) -> Result<(), StorageError> {
        self.set_setting(LANGUAGE_KEY, language.code()).await
    }

    /// The saved color theme, or `None` if it was never set (first launch).
    pub async fn theme(&self) -> Result<Option<Theme>, StorageError> {
        let Some(value) = self.get_setting(THEME_KEY).await? else {
            return Ok(None);
        };
        value
            .parse()
            .map(Some)
            .map_err(|_| StorageError::InvalidSetting {
                key: THEME_KEY,
                value,
            })
    }

    /// Saves the color theme.
    pub async fn set_theme(&self, theme: Theme) -> Result<(), StorageError> {
        self.set_setting(THEME_KEY, theme.code()).await
    }

    /// The printout template last chosen; classical until one is.
    pub async fn print_template(&self) -> Result<PrintTemplate, StorageError> {
        let Some(value) = self.get_setting(PRINT_TEMPLATE_KEY).await? else {
            return Ok(PrintTemplate::default());
        };
        value.parse().map_err(|_| StorageError::InvalidSetting {
            key: PRINT_TEMPLATE_KEY,
            value,
        })
    }

    /// Saves the printout template.
    pub async fn set_print_template(&self, template: PrintTemplate) -> Result<(), StorageError> {
        self.set_setting(PRINT_TEMPLATE_KEY, template.code()).await
    }

    /// The color of what is selected; green until changed.
    pub async fn highlight_color(&self) -> Result<HighlightColor, StorageError> {
        let Some(value) = self.get_setting(HIGHLIGHT_COLOR_KEY).await? else {
            return Ok(HighlightColor::default());
        };
        value.parse().map_err(|_| StorageError::InvalidSetting {
            key: HIGHLIGHT_COLOR_KEY,
            value,
        })
    }

    /// Saves the color of what is selected.
    pub async fn set_highlight_color(&self, color: HighlightColor) -> Result<(), StorageError> {
        self.set_setting(HIGHLIGHT_COLOR_KEY, color.code()).await
    }

    /// Where the main menu sits; the icon sidebar until changed.
    pub async fn menu_layout(&self) -> Result<MenuLayout, StorageError> {
        let Some(value) = self.get_setting(MENU_LAYOUT_KEY).await? else {
            return Ok(MenuLayout::default());
        };
        value.parse().map_err(|_| StorageError::InvalidSetting {
            key: MENU_LAYOUT_KEY,
            value,
        })
    }

    /// Saves where the main menu sits.
    pub async fn set_menu_layout(&self, layout: MenuLayout) -> Result<(), StorageError> {
        self.set_setting(MENU_LAYOUT_KEY, layout.code()).await
    }

    /// The local rating a player without a FIDE rating starts with (spec §8a).
    pub async fn local_start_rating(&self) -> Result<Rating, StorageError> {
        let Some(value) = self.get_setting(LOCAL_START_RATING_KEY).await? else {
            return Rating::new(DEFAULT_LOCAL_START_RATING).map_err(|_| {
                StorageError::InvalidSetting {
                    key: LOCAL_START_RATING_KEY,
                    value: DEFAULT_LOCAL_START_RATING.to_string(),
                }
            });
        };
        value
            .parse::<u16>()
            .ok()
            .and_then(|r| Rating::new(r).ok())
            .ok_or(StorageError::InvalidSetting {
                key: LOCAL_START_RATING_KEY,
                value,
            })
    }

    pub async fn set_local_start_rating(&self, rating: Rating) -> Result<(), StorageError> {
        self.set_setting(LOCAL_START_RATING_KEY, &rating.get().to_string())
            .await
    }

    /// Whether the final standings show medals for the first three places; off until turned on.
    pub async fn show_medals(&self) -> Result<bool, StorageError> {
        match self.get_setting(SHOW_MEDALS_KEY).await?.as_deref() {
            None | Some("false") => Ok(false),
            Some("true") => Ok(true),
            Some(value) => Err(StorageError::InvalidSetting {
                key: SHOW_MEDALS_KEY,
                value: value.to_owned(),
            }),
        }
    }

    pub async fn set_show_medals(&self, show: bool) -> Result<(), StorageError> {
        self.set_setting(SHOW_MEDALS_KEY, if show { "true" } else { "false" })
            .await
    }

    async fn get_setting(&self, key: &str) -> Result<Option<String>, StorageError> {
        let value = sqlx::query_scalar!("SELECT value FROM settings WHERE key = ?", key)
            .fetch_optional(&self.pool)
            .await?;
        Ok(value)
    }

    async fn set_setting(&self, key: &str, value: &str) -> Result<(), StorageError> {
        sqlx::query!(
            r#"
            INSERT INTO settings (key, value, updated_at)
            VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
            ON CONFLICT (key) DO UPDATE
                SET value = excluded.value,
                    updated_at = excluded.updated_at
            "#,
            key,
            value
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn local_start_rating_defaults_to_1200_and_is_saved() {
        let storage = Storage::in_memory().await.unwrap();
        assert_eq!(storage.local_start_rating().await.unwrap().get(), 1200);
        storage
            .set_local_start_rating(Rating::new(1000).unwrap())
            .await
            .unwrap();
        assert_eq!(storage.local_start_rating().await.unwrap().get(), 1000);
        storage
            .set_setting(LOCAL_START_RATING_KEY, "abc")
            .await
            .unwrap();
        assert!(storage.local_start_rating().await.is_err());
    }

    #[tokio::test]
    async fn show_medals_is_off_until_turned_on() {
        let storage = Storage::in_memory().await.unwrap();
        assert!(!storage.show_medals().await.unwrap());
        storage.set_show_medals(true).await.unwrap();
        assert!(storage.show_medals().await.unwrap());
        storage.set_show_medals(false).await.unwrap();
        assert!(!storage.show_medals().await.unwrap());
        storage.set_setting(SHOW_MEDALS_KEY, "yes").await.unwrap();
        assert!(storage.show_medals().await.is_err());
    }

    #[tokio::test]
    async fn language_is_unset_on_first_launch() {
        let storage = Storage::in_memory().await.unwrap();
        assert_eq!(storage.language().await.unwrap(), None);
    }

    #[tokio::test]
    async fn language_round_trips_and_overwrites() {
        let storage = Storage::in_memory().await.unwrap();

        storage.set_language(Language::En).await.unwrap();
        assert_eq!(storage.language().await.unwrap(), Some(Language::En));

        storage.set_language(Language::Lt).await.unwrap();
        assert_eq!(storage.language().await.unwrap(), Some(Language::Lt));
    }

    #[tokio::test]
    async fn updated_at_is_utc_iso8601() {
        let storage = Storage::in_memory().await.unwrap();
        storage.set_language(Language::En).await.unwrap();

        let updated_at: String =
            sqlx::query_scalar("SELECT updated_at FROM settings WHERE key = 'language'")
                .fetch_one(&storage.pool)
                .await
                .unwrap();
        // e.g. 2026-12-12T09:30:00.000Z
        assert_eq!(updated_at.len(), 24, "{updated_at}");
        assert!(updated_at.ends_with('Z'), "{updated_at}");
        assert_eq!(&updated_at[10..11], "T", "{updated_at}");
    }

    #[tokio::test]
    async fn corrupt_language_value_is_an_error() {
        let storage = Storage::in_memory().await.unwrap();
        storage.set_setting(LANGUAGE_KEY, "xx").await.unwrap();

        let err = storage.language().await.unwrap_err();
        assert!(matches!(
            err,
            StorageError::InvalidSetting { key: "language", ref value } if value == "xx"
        ));
    }

    #[tokio::test]
    async fn print_template_defaults_to_classical_then_round_trips() {
        let storage = Storage::in_memory().await.unwrap();
        assert_eq!(
            storage.print_template().await.unwrap(),
            PrintTemplate::Classical
        );
        storage
            .set_print_template(PrintTemplate::Charming)
            .await
            .unwrap();
        assert_eq!(
            storage.print_template().await.unwrap(),
            PrintTemplate::Charming
        );
    }

    #[tokio::test]
    async fn menu_layout_defaults_to_the_icon_sidebar_then_round_trips() {
        let storage = Storage::in_memory().await.unwrap();
        assert_eq!(
            storage.menu_layout().await.unwrap(),
            MenuLayout::VerticalIcons
        );
        storage.set_menu_layout(MenuLayout::Vertical).await.unwrap();
        assert_eq!(storage.menu_layout().await.unwrap(), MenuLayout::Vertical);
    }

    #[tokio::test]
    async fn highlight_color_defaults_to_green_then_round_trips() {
        let storage = Storage::in_memory().await.unwrap();
        assert_eq!(
            storage.highlight_color().await.unwrap(),
            HighlightColor::Green
        );
        storage
            .set_highlight_color(HighlightColor::Blue)
            .await
            .unwrap();
        assert_eq!(
            storage.highlight_color().await.unwrap(),
            HighlightColor::Blue
        );
    }

    #[tokio::test]
    async fn theme_is_unset_then_round_trips() {
        let storage = Storage::in_memory().await.unwrap();
        assert_eq!(storage.theme().await.unwrap(), None);

        storage.set_theme(Theme::Light).await.unwrap();
        assert_eq!(storage.theme().await.unwrap(), Some(Theme::Light));
        storage.set_theme(Theme::Dark).await.unwrap();
        assert_eq!(storage.theme().await.unwrap(), Some(Theme::Dark));
        // Independent of the language setting.
        assert_eq!(storage.language().await.unwrap(), None);
    }

    #[tokio::test]
    async fn corrupt_theme_value_is_an_error() {
        let storage = Storage::in_memory().await.unwrap();
        storage.set_setting(THEME_KEY, "purple").await.unwrap();

        let err = storage.theme().await.unwrap_err();
        assert!(matches!(
            err,
            StorageError::InvalidSetting { key: "theme", ref value } if value == "purple"
        ));
    }

    #[tokio::test]
    async fn open_creates_file_and_keeps_data() {
        let dir = std::env::temp_dir().join(format!(
            "chessforge-storage-test-{}-{}",
            std::process::id(),
            line!()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.db");
        let _ = std::fs::remove_file(&path);

        {
            let storage = Storage::open(&path).await.unwrap();
            storage.set_language(Language::En).await.unwrap();
            storage.pool.close().await;
        }
        let storage = Storage::open(&path).await.unwrap();
        assert_eq!(storage.language().await.unwrap(), Some(Language::En));

        storage.pool.close().await;
        let _ = std::fs::remove_dir_all(&dir);
    }
}
