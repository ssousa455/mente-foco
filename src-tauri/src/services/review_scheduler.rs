use chrono::{Duration, NaiveDate};
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::repository::revisoes as repo;

/// Cria R1/R2/R3 provisórios a partir da data do estudo inicial.
pub async fn criar_iniciais(pool: &DbPool, topico_id: i64, data_estudo: NaiveDate) -> AppResult<()> {
    // Evita duplicação se já existem
    if repo::obter_por_topico_nivel(pool, topico_id, "R1").await?.is_some() {
        return Ok(());
    }
    repo::criar(pool, topico_id, "R1", data_estudo + Duration::days(1)).await?;
    repo::criar(pool, topico_id, "R2", data_estudo + Duration::days(7)).await?;
    repo::criar(pool, topico_id, "R3", data_estudo + Duration::days(30)).await?;
    Ok(())
}

/// Marca uma revisão como feita e recalcula a próxima.
/// R1 feita -> R2 = data_feita + 6 dias
/// R2 feita -> R3 = data_feita + 23 dias
/// Edge case: pular um nível NÃO recalcula subsequentes.
pub async fn marcar_feita(pool: &DbPool, revisao_id: i64, data_feita: NaiveDate) -> AppResult<()> {
    let r = repo::obter(pool, revisao_id).await?
        .ok_or_else(|| crate::errors::AppError::NotFound(format!("revisao {}", revisao_id)))?;

    repo::marcar_feita(pool, revisao_id, data_feita).await?;

    match r.nivel.as_str() {
        "R1" => {
            if let Some(r2) = repo::obter_por_topico_nivel(pool, r.topico_id, "R2").await? {
                if r2.status == "pendente" {
                    repo::atualizar_data_prevista(pool, r2.id, data_feita + Duration::days(6)).await?;
                }
            }
        }
        "R2" => {
            if let Some(r3) = repo::obter_por_topico_nivel(pool, r.topico_id, "R3").await? {
                if r3.status == "pendente" {
                    repo::atualizar_data_prevista(pool, r3.id, data_feita + Duration::days(23)).await?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}

pub async fn marcar_pulada(pool: &DbPool, revisao_id: i64) -> AppResult<()> {
    repo::marcar_pulada(pool, revisao_id).await
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use chrono::Duration;

    #[test]
    fn diff_r1_r2_eh_6_dias() {
        let d = NaiveDate::from_ymd_opt(2026, 5, 27).unwrap();
        let r1_prevista = d + Duration::days(1);
        let r2_prevista_provisoria = d + Duration::days(7);
        // R2 - R1 = 6 dias
        assert_eq!((r2_prevista_provisoria - r1_prevista).num_days(), 6);
    }

    #[test]
    fn diff_r2_r3_eh_23_dias() {
        let d = NaiveDate::from_ymd_opt(2026, 5, 27).unwrap();
        let r2 = d + Duration::days(7);
        let r3 = d + Duration::days(30);
        assert_eq!((r3 - r2).num_days(), 23);
    }
}
