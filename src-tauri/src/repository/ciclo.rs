use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::{CicloDia, BlocoCicloDetalhado};
use chrono::NaiveDate;

pub async fn limpar_data(pool: &DbPool, data: NaiveDate) -> AppResult<()> {
    sqlx::query("DELETE FROM ciclo_dia WHERE data = ?")
        .bind(data)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn criar_bloco(
    pool: &DbPool,
    data: NaiveDate,
    topico_id: i64,
    ordem: i64,
    duracao_planejada: i64,
    origem: &str,
) -> AppResult<i64> {
    let res = sqlx::query(
        "INSERT INTO ciclo_dia (data, topico_id, ordem, duracao_planejada, status, origem)
         VALUES (?, ?, ?, ?, 'pendente', ?)"
    )
    .bind(data)
    .bind(topico_id)
    .bind(ordem)
    .bind(duracao_planejada)
    .bind(origem)
    .execute(pool)
    .await?;
    Ok(res.last_insert_rowid())
}

pub async fn listar_data_detalhado(pool: &DbPool, data: NaiveDate) -> AppResult<Vec<BlocoCicloDetalhado>> {
    let rows = sqlx::query_as::<_, CicloDia>(
        "SELECT id, data, topico_id, ordem, duracao_planejada, status, sessao_id, origem
         FROM ciclo_dia WHERE data = ? ORDER BY ordem ASC"
    )
    .bind(data)
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for c in rows {
        let (topico_nome, materia_nome): (String, String) = sqlx::query_as(
            "SELECT t.nome, m.nome FROM topicos t JOIN materias m ON m.id = t.materia_id WHERE t.id = ?"
        )
        .bind(c.topico_id)
        .fetch_one(pool)
        .await
        .unwrap_or_else(|_| ("?".into(), "?".into()));

        // tenta achar revisão pendente do topico
        let (revisao_id, revisao_nivel, atraso_dias): (Option<i64>, Option<String>, Option<i64>) =
            if c.origem == "revisao" {
                let r: Option<(i64, String, NaiveDate)> = sqlx::query_as(
                    "SELECT id, nivel, data_prevista FROM revisoes
                     WHERE topico_id = ? AND status = 'pendente'
                     ORDER BY data_prevista ASC LIMIT 1"
                )
                .bind(c.topico_id)
                .fetch_optional(pool)
                .await
                .unwrap_or(None);

                match r {
                    Some((id, nivel, dp)) => {
                        let atraso = (data - dp).num_days();
                        (Some(id), Some(nivel), Some(atraso.max(0)))
                    }
                    None => (None, None, None),
                }
            } else {
                (None, None, None)
            };

        out.push(BlocoCicloDetalhado {
            ciclo: c,
            topico_nome,
            materia_nome,
            revisao_id,
            revisao_nivel,
            atraso_dias,
        });
    }
    Ok(out)
}

pub async fn marcar_em_andamento(pool: &DbPool, id: i64, sessao_id: i64) -> AppResult<()> {
    sqlx::query("UPDATE ciclo_dia SET status = 'em_andamento', sessao_id = ? WHERE id = ?")
        .bind(sessao_id)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn marcar_concluido(pool: &DbPool, id: i64) -> AppResult<()> {
    sqlx::query("UPDATE ciclo_dia SET status = 'concluido' WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn marcar_pulado(pool: &DbPool, id: i64) -> AppResult<()> {
    sqlx::query("UPDATE ciclo_dia SET status = 'pulado' WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
