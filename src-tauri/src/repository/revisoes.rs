use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::Revisao;
use chrono::NaiveDate;

pub async fn criar(pool: &DbPool, topico_id: i64, nivel: &str, data_prevista: NaiveDate) -> AppResult<i64> {
    let res = sqlx::query(
        "INSERT INTO revisoes (topico_id, nivel, data_prevista, status) VALUES (?, ?, ?, 'pendente')"
    )
    .bind(topico_id)
    .bind(nivel)
    .bind(data_prevista)
    .execute(pool)
    .await?;
    Ok(res.last_insert_rowid())
}

pub async fn obter(pool: &DbPool, id: i64) -> AppResult<Option<Revisao>> {
    let row = sqlx::query_as::<_, Revisao>(
        "SELECT id, topico_id, nivel, data_prevista, data_feita, status FROM revisoes WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn pendentes_ate(pool: &DbPool, data: NaiveDate) -> AppResult<Vec<Revisao>> {
    let rows = sqlx::query_as::<_, Revisao>(
        "SELECT id, topico_id, nivel, data_prevista, data_feita, status
         FROM revisoes WHERE status = 'pendente' AND data_prevista <= ?
         ORDER BY data_prevista ASC"
    )
    .bind(data)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn pendentes_concurso(pool: &DbPool, concurso_id: i64) -> AppResult<Vec<Revisao>> {
    let rows = sqlx::query_as::<_, Revisao>(
        "SELECT r.id, r.topico_id, r.nivel, r.data_prevista, r.data_feita, r.status
         FROM revisoes r
         JOIN topicos t ON t.id = r.topico_id
         JOIN materias m ON m.id = t.materia_id
         WHERE m.concurso_id = ? AND r.status = 'pendente'
         ORDER BY r.data_prevista ASC"
    )
    .bind(concurso_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn proximas_concurso(pool: &DbPool, concurso_id: i64, dias: i64) -> AppResult<Vec<Revisao>> {
    let rows = sqlx::query_as::<_, Revisao>(
        "SELECT r.id, r.topico_id, r.nivel, r.data_prevista, r.data_feita, r.status
         FROM revisoes r
         JOIN topicos t ON t.id = r.topico_id
         JOIN materias m ON m.id = t.materia_id
         WHERE m.concurso_id = ? AND r.status = 'pendente'
           AND r.data_prevista BETWEEN DATE('now') AND DATE('now', '+' || ? || ' days')
         ORDER BY r.data_prevista ASC"
    )
    .bind(concurso_id)
    .bind(dias)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn contar_pendentes(pool: &DbPool, concurso_id: i64) -> AppResult<i64> {
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM revisoes r
         JOIN topicos t ON t.id = r.topico_id
         JOIN materias m ON m.id = t.materia_id
         WHERE m.concurso_id = ? AND r.status = 'pendente' AND r.data_prevista <= DATE('now')"
    )
    .bind(concurso_id)
    .fetch_one(pool)
    .await
    .unwrap_or(0);
    Ok(n)
}

pub async fn marcar_feita(pool: &DbPool, id: i64, data_feita: NaiveDate) -> AppResult<()> {
    sqlx::query("UPDATE revisoes SET status = 'feita', data_feita = ? WHERE id = ?")
        .bind(data_feita)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn marcar_pulada(pool: &DbPool, id: i64) -> AppResult<()> {
    sqlx::query("UPDATE revisoes SET status = 'pulada' WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn atualizar_data_prevista(pool: &DbPool, id: i64, nova_data: NaiveDate) -> AppResult<()> {
    sqlx::query("UPDATE revisoes SET data_prevista = ? WHERE id = ?")
        .bind(nova_data)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn obter_por_topico_nivel(pool: &DbPool, topico_id: i64, nivel: &str) -> AppResult<Option<Revisao>> {
    let row = sqlx::query_as::<_, Revisao>(
        "SELECT id, topico_id, nivel, data_prevista, data_feita, status
         FROM revisoes WHERE topico_id = ? AND nivel = ?"
    )
    .bind(topico_id)
    .bind(nivel)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}
