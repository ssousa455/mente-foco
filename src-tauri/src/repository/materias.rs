use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::{Materia, NovaMateria};

pub async fn listar_por_concurso(pool: &DbPool, concurso_id: i64) -> AppResult<Vec<Materia>> {
    let rows = sqlx::query_as::<_, Materia>(
        "SELECT id, concurso_id, nome, peso, qtd_questoes_edital, ativa
         FROM materias WHERE concurso_id = ? AND ativa = 1 ORDER BY peso DESC, nome ASC"
    )
    .bind(concurso_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn obter(pool: &DbPool, id: i64) -> AppResult<Option<Materia>> {
    let row = sqlx::query_as::<_, Materia>(
        "SELECT id, concurso_id, nome, peso, qtd_questoes_edital, ativa FROM materias WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn criar(pool: &DbPool, nova: &NovaMateria) -> AppResult<i64> {
    let res = sqlx::query(
        "INSERT INTO materias (concurso_id, nome, peso, qtd_questoes_edital, ativa)
         VALUES (?, ?, ?, ?, 1)"
    )
    .bind(nova.concurso_id)
    .bind(&nova.nome)
    .bind(nova.peso)
    .bind(nova.qtd_questoes_edital)
    .execute(pool)
    .await?;
    Ok(res.last_insert_rowid())
}

pub async fn atualizar(pool: &DbPool, id: i64, nome: &str, peso: f64, qtd: i64) -> AppResult<()> {
    sqlx::query("UPDATE materias SET nome = ?, peso = ?, qtd_questoes_edital = ? WHERE id = ?")
        .bind(nome)
        .bind(peso)
        .bind(qtd)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn desativar(pool: &DbPool, id: i64) -> AppResult<()> {
    sqlx::query("UPDATE materias SET ativa = 0 WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
