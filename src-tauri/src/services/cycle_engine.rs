use chrono::NaiveDate;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::repository::{ciclo, concursos, materias, revisoes, sessoes, simulados, topicos, config};

/// Gera o ciclo do dia para o concurso ativo.
/// Algoritmo (v1.2 completo):
/// 1. Pega concurso ativo
/// 2. Bloco revisões: lista revisões pendentes <= hoje (ordem: data_prevista asc, mais atrasadas primeiro)
/// 3. Tempo restante = meta_diaria - sum(duracao revisoes)
/// 4. Bloco novos estudos: para cada matéria calcular déficit_relativo
///    - participacao_esperada = peso_normalizado_da_materia
///    - participacao_real = horas_materia / horas_totais_concurso
///    - deficit = participacao_esperada - participacao_real
/// 5. Ordena por (deficit desc, acerto_30d asc) — atacar pontos fracos
/// 6. Pega próximo tópico não-concluído de cada matéria; cria blocos até preencher
/// 7. Salva tudo em ciclo_dia
pub async fn regenerar_dia(pool: &DbPool, data: NaiveDate) -> AppResult<()> {
    let concurso = match concursos::obter_ativo(pool).await? {
        Some(c) => c,
        None => return Ok(()), // sem concurso ativo, nada a fazer
    };

    let meta_min = config::obter_i64(pool, "meta_diaria_minutos", 240).await?;
    let bloco_min = config::obter_i64(pool, "duracao_bloco_padrao_min", 50).await?;
    let meta_seg = meta_min * 60;
    let bloco_seg = bloco_min * 60;

    // Apaga ciclo anterior do mesmo dia (idempotente)
    ciclo::limpar_data(pool, data).await?;

    let mut ordem = 1i64;
    let mut tempo_usado: i64 = 0;

    // === Bloco 1: Revisões pendentes ===
    let revs = revisoes::pendentes_ate(pool, data).await?;
    for r in revs.iter() {
        // duração de revisão = bloco_padrao (ajustável no futuro)
        ciclo::criar_bloco(pool, data, r.topico_id, ordem, bloco_seg, "revisao").await?;
        ordem += 1;
        tempo_usado += bloco_seg;
        if tempo_usado >= meta_seg {
            return Ok(()); // só revisões
        }
    }

    let tempo_restante = (meta_seg - tempo_usado).max(0);
    if tempo_restante <= 0 {
        return Ok(());
    }

    // === Bloco 2: Novos estudos por déficit ===
    let mats = materias::listar_por_concurso(pool, concurso.id).await?;
    if mats.is_empty() {
        return Ok(());
    }

    let peso_total: f64 = mats.iter().map(|m| m.peso).sum();
    if peso_total <= 0.0 {
        return Ok(());
    }

    // calcula horas por matéria
    let mut horas_por_mat: Vec<(i64, f64)> = Vec::with_capacity(mats.len());
    let mut horas_total = 0.0f64;
    for m in &mats {
        let h = sessoes::horas_estudadas_materia(pool, m.id).await?;
        horas_total += h;
        horas_por_mat.push((m.id, h));
    }

    // monta (materia, deficit, acerto_30d)
    let mut ranked: Vec<(i64, f64, f64)> = Vec::with_capacity(mats.len());
    for m in &mats {
        let esperada = m.peso / peso_total;
        let h = horas_por_mat.iter().find(|(id, _)| *id == m.id).map(|(_, h)| *h).unwrap_or(0.0);
        let real = if horas_total > 0.0 { h / horas_total } else { 0.0 };
        let deficit = esperada - real;
        let acerto = simulados::acerto_30d_materia(pool, m.id).await?.unwrap_or(1.0);
        ranked.push((m.id, deficit, acerto));
    }

    // Ordena: deficit desc, acerto asc (matéria fraca primeiro)
    ranked.sort_by(|a, b| {
        b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal))
    });

    // round-robin: pega próximo tópico não-concluído de cada matéria em ordem,
    // adicionando blocos até esgotar o tempo
    let mut topicos_ja_usados: std::collections::HashSet<i64> = std::collections::HashSet::new();
    let mut loop_safety = 0;
    loop {
        loop_safety += 1;
        if loop_safety > 1000 {
            break; // proteção
        }
        let inicial_ordem = ordem;
        for (mat_id, _, _) in &ranked {
            if tempo_usado >= meta_seg {
                break;
            }
            // próximo tópico não-concluído da matéria que ainda não foi usado neste ciclo
            let tops = topicos::listar_por_materia(pool, *mat_id).await?;
            let proximo = tops.iter().find(|t| !t.concluido && !topicos_ja_usados.contains(&t.id));
            if let Some(t) = proximo {
                ciclo::criar_bloco(pool, data, t.id, ordem, bloco_seg, "novo_estudo").await?;
                topicos_ja_usados.insert(t.id);
                ordem += 1;
                tempo_usado += bloco_seg;
            }
        }
        // se nenhum bloco foi adicionado nesta passada, encerra
        if ordem == inicial_ordem {
            break;
        }
        if tempo_usado >= meta_seg {
            break;
        }
    }

    Ok(())
}
