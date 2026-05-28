use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::{Topico, NovoTopico};

pub async fn listar_por_materia(pool: &DbPool, materia_id: i64) -> AppResult<Vec<Topico>> {
    let rows = sqlx::query_as::<_, Topico>(
        "SELECT id, materia_id, nome, formato, total_paginas, paginas_estudadas, concluido, ordem
         FROM topicos WHERE materia_id = ? ORDER BY ordem ASC, id ASC"
    )
    .bind(materia_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn obter(pool: &DbPool, id: i64) -> AppResult<Option<Topico>> {
    let row = sqlx::query_as::<_, Topico>(
        "SELECT id, materia_id, nome, formato, total_paginas, paginas_estudadas, concluido, ordem
         FROM topicos WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn proximo_nao_concluido(pool: &DbPool, materia_id: i64) -> AppResult<Option<Topico>> {
    let row = sqlx::query_as::<_, Topico>(
        "SELECT id, materia_id, nome, formato, total_paginas, paginas_estudadas, concluido, ordem
         FROM topicos WHERE materia_id = ? AND concluido = 0
         ORDER BY ordem ASC, id ASC LIMIT 1"
    )
    .bind(materia_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn criar(pool: &DbPool, novo: &NovoTopico) -> AppResult<i64> {
    let ordem: i64 = sqlx::query_scalar("SELECT COALESCE(MAX(ordem), 0) + 1 FROM topicos WHERE materia_id = ?")
        .bind(novo.materia_id)
        .fetch_one(pool)
        .await?;

    let res = sqlx::query(
        "INSERT INTO topicos (materia_id, nome, formato, total_paginas, paginas_estudadas, concluido, ordem)
         VALUES (?, ?, ?, ?, 0, 0, ?)"
    )
    .bind(novo.materia_id)
    .bind(&novo.nome)
    .bind(&novo.formato)
    .bind(novo.total_paginas)
    .bind(ordem)
    .execute(pool)
    .await?;
    Ok(res.last_insert_rowid())
}

pub async fn marcar_concluido(pool: &DbPool, id: i64, concluido: bool) -> AppResult<()> {
    sqlx::query("UPDATE topicos SET concluido = ? WHERE id = ?")
        .bind(concluido as i64)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn atualizar(pool: &DbPool, id: i64, nome: &str, formato: Option<&str>, total_paginas: Option<i64>, paginas_estudadas: i64) -> AppResult<()> {
    sqlx::query("UPDATE topicos SET nome = ?, formato = ?, total_paginas = ?, paginas_estudadas = ? WHERE id = ?")
        .bind(nome)
        .bind(formato)
        .bind(total_paginas)
        .bind(paginas_estudadas)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn deletar(pool: &DbPool, id: i64) -> AppResult<()> {
    sqlx::query("DELETE FROM topicos WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn contar_concluidos_concurso(pool: &DbPool, concurso_id: i64) -> AppResult<(i64, i64)> {
    let row: (i64, i64) = sqlx::query_as(
        "SELECT
            SUM(CASE WHEN t.concluido = 1 THEN 1 ELSE 0 END) AS concluidos,
            COUNT(*) AS total
         FROM topicos t
         JOIN materias m ON m.id = t.materia_id
         WHERE m.concurso_id = ? AND m.ativa = 1"
    )
    .bind(concurso_id)
    .fetch_one(pool)
    .await
    .unwrap_or((0, 0));
    Ok(row)
}
