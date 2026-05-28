use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::Sessao;
use chrono::{NaiveDate, NaiveDateTime, Utc};

pub async fn iniciar(pool: &DbPool, topico_id: i64) -> AppResult<i64> {
    let agora: NaiveDateTime = Utc::now().naive_utc();
    let res = sqlx::query(
        "INSERT INTO sessoes (topico_id, inicio, duracao_segundos, concluida) VALUES (?, ?, 0, 0)"
    )
    .bind(topico_id)
    .bind(agora)
    .execute(pool)
    .await?;
    Ok(res.last_insert_rowid())
}

pub async fn finalizar(pool: &DbPool, id: i64, duracao_segundos: i64, observacoes: Option<&str>) -> AppResult<()> {
    let agora: NaiveDateTime = Utc::now().naive_utc();
    sqlx::query(
        "UPDATE sessoes SET fim = ?, duracao_segundos = ?, concluida = 1, observacoes = ? WHERE id = ?"
    )
    .bind(agora)
    .bind(duracao_segundos)
    .bind(observacoes)
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn sessao_aberta(pool: &DbPool) -> AppResult<Option<Sessao>> {
    let row = sqlx::query_as::<_, Sessao>(
        "SELECT id, topico_id, inicio, fim, duracao_segundos, concluida, observacoes
         FROM sessoes WHERE concluida = 0 ORDER BY inicio DESC LIMIT 1"
    )
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn horas_estudadas_topico(pool: &DbPool, topico_id: i64) -> AppResult<f64> {
    let s: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(duracao_segundos), 0) FROM sessoes WHERE topico_id = ? AND concluida = 1"
    )
    .bind(topico_id)
    .fetch_one(pool)
    .await
    .unwrap_or(0);
    Ok(s as f64 / 3600.0)
}

pub async fn horas_estudadas_materia(pool: &DbPool, materia_id: i64) -> AppResult<f64> {
    let s: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(s.duracao_segundos), 0) FROM sessoes s
         JOIN topicos t ON t.id = s.topico_id WHERE t.materia_id = ? AND s.concluida = 1"
    )
    .bind(materia_id)
    .fetch_one(pool)
    .await
    .unwrap_or(0);
    Ok(s as f64 / 3600.0)
}

pub async fn horas_por_dia(pool: &DbPool, dias: i64) -> AppResult<Vec<(String, f64)>> {
    let rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT DATE(inicio) AS dia, COALESCE(SUM(duracao_segundos), 0) AS s
         FROM sessoes WHERE concluida = 1 AND DATE(inicio) >= DATE('now', '-' || ? || ' days')
         GROUP BY DATE(inicio) ORDER BY dia"
    )
    .bind(dias)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    Ok(rows.into_iter().map(|(d, s)| (d, s as f64 / 3600.0)).collect())
}

pub async fn segundos_estudados_hoje(pool: &DbPool) -> AppResult<i64> {
    let s: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(duracao_segundos), 0) FROM sessoes
         WHERE concluida = 1 AND DATE(inicio) = DATE('now', 'localtime')"
    )
    .fetch_one(pool)
    .await
    .unwrap_or(0);
    Ok(s)
}

pub async fn listar_recentes(pool: &DbPool, limit: i64) -> AppResult<Vec<Sessao>> {
    let rows = sqlx::query_as::<_, Sessao>(
        "SELECT id, topico_id, inicio, fim, duracao_segundos, concluida, observacoes
         FROM sessoes WHERE concluida = 1 ORDER BY inicio DESC LIMIT ?"
    )
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn descartar_abertas(pool: &DbPool) -> AppResult<()> {
    sqlx::query("DELETE FROM sessoes WHERE concluida = 0").execute(pool).await?;
    Ok(())
}

#[allow(dead_code)]
pub async fn horas_totais_concurso(pool: &DbPool, concurso_id: i64) -> AppResult<f64> {
    let s: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(s.duracao_segundos), 0) FROM sessoes s
         JOIN topicos t ON t.id = s.topico_id
         JOIN materias m ON m.id = t.materia_id
         WHERE m.concurso_id = ? AND s.concluida = 1"
    )
    .bind(concurso_id)
    .fetch_one(pool)
    .await
    .unwrap_or(0);
    Ok(s as f64 / 3600.0)
}

#[allow(dead_code)]
pub fn _hoje() -> NaiveDate {
    Utc::now().date_naive()
}
