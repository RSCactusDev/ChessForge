use chessforge_domain::{Language, Theme};

use crate::{Storage, StorageError};

const LANGUAGE_KEY: &str = "language";
const THEME_KEY: &str = "theme";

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
