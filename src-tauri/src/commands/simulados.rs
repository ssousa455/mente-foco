use tauri::State;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::{NovoSimulado, ScoreResult, Simulado};
use crate::repository::simulados as repo;
use crate::services::score_calculator;

#[tauri::command]
pub async fn calcular_score(acertos: i64, erros: i64, branco: i64, banca: String) -> AppResult<ScoreResult> {
    if acertos < 0 || erros < 0 || branco < 0 {
        return Err(crate::errors::AppError::Validation("Valores não podem ser negativos".into()));
    }
    Ok(score_calculator::calcular_score(acertos, erros, branco, &banca))
}

#[tauri::command]
pub async fn criar_simulado(state: State<'_, DbPool>, dados: NovoSimulado) -> AppResult<i64> {
    if dados.acertos < 0 || dados.erros < 0 || dados.branco < 0 {
        return Err(crate::errors::AppError::Validation("Valores não podem ser negativos".into()));
    }
    let score = score_calculator::calcular_score(dados.acertos, dados.erros, dados.branco, &dados.banca);
    repo::criar(
        state.inner(),
        dados.data,
        &dados.banca,
        dados.materia_id,
        dados.assunto.as_deref(),
        dados.acertos,
        dados.erros,
        dados.branco,
        score.total,
        score.percentual,
        score.nota_liquida,
    ).await
}

#[tauri::command]
pub async fn listar_simulados(state: State<'_, DbPool>, concurso_id: i64, limit: i64) -> AppResult<Vec<Simulado>> {
    repo::listar_concurso(state.inner(), concurso_id, limit).await
}

#[tauri::command]
pub async fn deletar_simulado(state: State<'_, DbPool>, id: i64) -> AppResult<()> {
    repo::deletar(state.inner(), id).await
}
