use chrono::{Utc, NaiveDate, Datelike};
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::{DashboardKpis, MateriaStat};
use crate::repository::{concursos, materias, revisoes, sessoes, simulados, topicos};

pub async fn dashboard_kpis(pool: &DbPool) -> AppResult<DashboardKpis> {
    let ativo = concursos::obter_ativo(pool).await?;

    let (dias_restantes, percentual_edital, acerto, pendentes, horas_total) = if let Some(c) = &ativo {
        let hoje = Utc::now().date_naive();
        let dr = (c.data_prova - hoje).num_days();
        let (concl, total) = topicos::contar_concluidos_concurso(pool, c.id).await?;
        let pe = if total > 0 { concl as f64 / total as f64 } else { 0.0 };
        let a = simulados::acerto_30d_concurso(pool, c.id).await?;
        let p = revisoes::contar_pendentes(pool, c.id).await?;
        let h = sessoes::horas_totais_concurso(pool, c.id).await?;
        (Some(dr), pe, a, p, h)
    } else {
        (None, 0.0, 0.0, 0, 0.0)
    };

    Ok(DashboardKpis {
        concurso_ativo: ativo,
        dias_restantes,
        percentual_edital,
        percentual_acerto_30d: acerto,
        revisoes_pendentes: pendentes,
        horas_estudadas_total: horas_total,
    })
}

pub async fn materias_stats(pool: &DbPool, concurso_id: i64) -> AppResult<Vec<MateriaStat>> {
    let mats = materias::listar_por_concurso(pool, concurso_id).await?;
    let peso_total: f64 = mats.iter().map(|m| m.peso).sum();

    let mut horas_total = 0.0f64;
    let mut horas_map: Vec<(i64, f64)> = Vec::with_capacity(mats.len());
    for m in &mats {
        let h = sessoes::horas_estudadas_materia(pool, m.id).await?;
        horas_total += h;
        horas_map.push((m.id, h));
    }

    let mut out = Vec::with_capacity(mats.len());
    for m in mats {
        let h = horas_map.iter().find(|(id, _)| *id == m.id).map(|(_, h)| *h).unwrap_or(0.0);
        let participacao = if horas_total > 0.0 { h / horas_total } else { 0.0 };
        let pontos = m.peso * m.qtd_questoes_edital as f64;
        let acerto = simulados::acerto_30d_materia(pool, m.id).await?;
        out.push(MateriaStat {
            materia: m,
            horas_estudadas: h,
            participacao_pct: participacao,
            pontos,
            acerto_30d: acerto,
        });
    }

    // ordena por pontos desc (importância)
    out.sort_by(|a, b| b.pontos.partial_cmp(&a.pontos).unwrap_or(std::cmp::Ordering::Equal));
    Ok(out)
}

pub async fn horas_por_dia(pool: &DbPool, dias: i64) -> AppResult<Vec<(String, f64)>> {
    sessoes::horas_por_dia(pool, dias).await
}

pub async fn heatmap_ano(pool: &DbPool) -> AppResult<Vec<(String, f64)>> {
    let hoje = Utc::now().date_naive();
    let _ = NaiveDate::from_ymd_opt(hoje.year(), 1, 1).unwrap();
    sessoes::horas_por_dia(pool, 365).await
}
