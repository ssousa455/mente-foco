use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::Simulado;

pub async fn criar(
    pool: &DbPool,
    data: chrono::NaiveDate,
    banca: &str,
    materia_id: Option<i64>,
    assunto: Option<&str>,
    acertos: i64,
    erros: i64,
    branco: i64,
    total: i64,
    percentual: f64,
    nota_liquida: Option<f64>,
) -> AppResult<i64> {
    let res = sqlx::query(
        "INSERT INTO simulados (data, banca, materia_id, assunto, acertos, erros, branco, total, percentual, nota_liquida)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(data)
    .bind(banca)
    .bind(materia_id)
    .bind(assunto)
    .bind(acertos)
    .bind(erros)
    .bind(branco)
    .bind(total)
    .bind(percentual)
    .bind(nota_liquida)
    .execute(pool)
    .await?;
    Ok(res.last_insert_rowid())
}

pub async fn listar_concurso(pool: &DbPool, concurso_id: i64, limit: i64) -> AppResult<Vec<Simulado>> {
    let rows = sqlx::query_as::<_, Simulado>(
        "SELECT s.id, s.data, s.banca, s.materia_id, s.assunto, s.acertos, s.erros, s.branco, s.total, s.percentual, s.nota_liquida
         FROM simulados s
         LEFT JOIN materias m ON m.id = s.materia_id
         WHERE m.concurso_id = ? OR s.materia_id IS NULL
         ORDER BY s.data DESC, s.id DESC
         LIMIT ?"
    )
    .bind(concurso_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn deletar(pool: &DbPool, id: i64) -> AppResult<()> {
    sqlx::query("DELETE FROM simulados WHERE id = ?").bind(id).execute(pool).await?;
    Ok(())
}

pub async fn acerto_30d_materia(pool: &DbPool, materia_id: i64) -> AppResult<Option<f64>> {
    let row: Option<(Option<i64>, Option<i64>)> = sqlx::query_as(
        "SELECT SUM(acertos), SUM(total) FROM simulados
         WHERE materia_id = ? AND data >= DATE('now', '-30 days')"
    )
    .bind(materia_id)
    .fetch_optional(pool)
    .await?;

    if let Some((Some(a), Some(t))) = row {
        if t > 0 {
            return Ok(Some(a as f64 / t as f64));
        }
    }
    Ok(None)
}

pub async fn acerto_30d_concurso(pool: &DbPool, concurso_id: i64) -> AppResult<f64> {
    let row: Option<(Option<i64>, Option<i64>)> = sqlx::query_as(
        "SELECT SUM(s.acertos), SUM(s.total) FROM simulados s
         LEFT JOIN materias m ON m.id = s.materia_id
         WHERE (m.concurso_id = ? OR s.materia_id IS NULL)
           AND s.data >= DATE('now', '-30 days')"
    )
    .bind(concurso_id)
    .fetch_optional(pool)
    .await?;

    if let Some((Some(a), Some(t))) = row {
        if t > 0 {
            return Ok(a as f64 / t as f64);
        }
    }
    Ok(0.0)
}
