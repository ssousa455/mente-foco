use crate::db::DbPool;
use crate::errors::AppResult;
use std::collections::HashMap;

pub async fn obter(pool: &DbPool, chave: &str) -> AppResult<Option<String>> {
    let row: Option<(String,)> = sqlx::query_as("SELECT valor FROM config WHERE chave = ?")
        .bind(chave)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(|r| r.0))
}

pub async fn definir(pool: &DbPool, chave: &str, valor: &str) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO config (chave, valor) VALUES (?, ?)
         ON CONFLICT(chave) DO UPDATE SET valor = excluded.valor"
    )
    .bind(chave)
    .bind(valor)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn obter_todas(pool: &DbPool) -> AppResult<HashMap<String, String>> {
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT chave, valor FROM config")
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().collect())
}

pub async fn obter_i64(pool: &DbPool, chave: &str, default: i64) -> AppResult<i64> {
    let v = obter(pool, chave).await?;
    Ok(v.and_then(|s| s.parse().ok()).unwrap_or(default))
}
