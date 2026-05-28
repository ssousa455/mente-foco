use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::{Concurso, NovoConcurso};

pub async fn listar(pool: &DbPool) -> AppResult<Vec<Concurso>> {
    let rows = sqlx::query_as::<_, Concurso>(
        "SELECT id, nome, cargo, data_prova, ativo, criado_em FROM concursos ORDER BY ativo DESC, data_prova ASC"
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn obter_ativo(pool: &DbPool) -> AppResult<Option<Concurso>> {
    let row = sqlx::query_as::<_, Concurso>(
        "SELECT id, nome, cargo, data_prova, ativo, criado_em FROM concursos WHERE ativo = 1 LIMIT 1"
    )
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn criar(pool: &DbPool, novo: &NovoConcurso) -> AppResult<i64> {
    let res = sqlx::query(
        "INSERT INTO concursos (nome, cargo, data_prova, ativo) VALUES (?, ?, ?, 0)"
    )
    .bind(&novo.nome)
    .bind(&novo.cargo)
    .bind(novo.data_prova)
    .execute(pool)
    .await?;
    Ok(res.last_insert_rowid())
}

pub async fn ativar(pool: &DbPool, id: i64) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE concursos SET ativo = 0").execute(&mut *tx).await?;
    sqlx::query("UPDATE concursos SET ativo = 1 WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn atualizar(pool: &DbPool, id: i64, nome: &str, cargo: Option<&str>, data_prova: chrono::NaiveDate) -> AppResult<()> {
    sqlx::query("UPDATE concursos SET nome = ?, cargo = ?, data_prova = ? WHERE id = ?")
        .bind(nome)
        .bind(cargo)
        .bind(data_prova)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn deletar(pool: &DbPool, id: i64) -> AppResult<()> {
    sqlx::query("DELETE FROM concursos WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn obter(pool: &DbPool, id: i64) -> AppResult<Option<Concurso>> {
    let row = sqlx::query_as::<_, Concurso>(
        "SELECT id, nome, cargo, data_prova, ativo, criado_em FROM concursos WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}
