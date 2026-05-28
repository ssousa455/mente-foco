use crate::errors::AppResult;
use sqlx::sqlite::{SqlitePool, SqlitePoolOptions, SqliteConnectOptions};
use std::path::PathBuf;
use std::str::FromStr;

pub type DbPool = SqlitePool;

/// Retorna o diretório de dados da aplicação:
/// Windows: %APPDATA%/MenteFoco
/// Linux/Mac (dev): ~/.local/share/MenteFoco
pub fn app_data_dir() -> PathBuf {
    if let Some(dir) = dirs::data_dir() {
        return dir.join("MenteFoco");
    }
    // fallback
    PathBuf::from("./mente-foco-data")
}

pub fn db_path() -> PathBuf {
    app_data_dir().join("mente-foco.db")
}

pub fn backups_dir() -> PathBuf {
    app_data_dir().join("backups")
}

/// Inicializa o pool de conexões SQLite e executa migrations.
/// Cria diretórios necessários se não existirem.
pub async fn init_pool() -> AppResult<DbPool> {
    let data_dir = app_data_dir();
    std::fs::create_dir_all(&data_dir)?;
    std::fs::create_dir_all(backups_dir())?;

    let db_file = db_path();
    let url = format!("sqlite://{}", db_file.to_string_lossy());

    let options = SqliteConnectOptions::from_str(&url)?
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    // Roda migrations embarcadas
    sqlx::migrate!("./migrations").run(&pool).await?;

    Ok(pool)
}
