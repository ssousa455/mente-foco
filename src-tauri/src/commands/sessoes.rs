use tauri::State;
use chrono::Utc;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::Sessao;
use crate::repository::{sessoes as repo, ciclo as ciclo_repo, topicos};
use crate::services::review_scheduler;

#[tauri::command]
pub async fn iniciar_sessao(state: State<'_, DbPool>, topico_id: i64, ciclo_bloco_id: Option<i64>) -> AppResult<i64> {
    let id = repo::iniciar(state.inner(), topico_id).await?;
    if let Some(cb) = ciclo_bloco_id {
        ciclo_repo::marcar_em_andamento(state.inner(), cb, id).await?;
    }
    Ok(id)
}

#[tauri::command]
pub async fn finalizar_sessao(
    state: State<'_, DbPool>,
    id: i64,
    duracao_segundos: i64,
    observacoes: Option<String>,
    ciclo_bloco_id: Option<i64>,
) -> AppResult<()> {
    repo::finalizar(state.inner(), id, duracao_segundos, observacoes.as_deref()).await?;
    if let Some(cb) = ciclo_bloco_id {
        ciclo_repo::marcar_concluido(state.inner(), cb).await?;
    }
    Ok(())
}

#[tauri::command]
pub async fn sessao_aberta(state: State<'_, DbPool>) -> AppResult<Option<Sessao>> {
    repo::sessao_aberta(state.inner()).await
}

#[tauri::command]
pub async fn descartar_sessoes_abertas(state: State<'_, DbPool>) -> AppResult<()> {
    repo::descartar_abertas(state.inner()).await
}

#[tauri::command]
pub async fn segundos_estudados_hoje(state: State<'_, DbPool>) -> AppResult<i64> {
    repo::segundos_estudados_hoje(state.inner()).await
}

#[tauri::command]
pub async fn registrar_estudo_inicial(state: State<'_, DbPool>, topico_id: i64) -> AppResult<()> {
    // Cria revisões R1/R2/R3 caso ainda não existam
    let hoje = Utc::now().date_naive();
    review_scheduler::criar_iniciais(state.inner(), topico_id, hoje).await?;
    Ok(())
}

#[tauri::command]
pub async fn sessoes_recentes(state: State<'_, DbPool>, limit: i64) -> AppResult<Vec<Sessao>> {
    repo::listar_recentes(state.inner(), limit).await
}

#[tauri::command]
pub async fn obter_topico(state: State<'_, DbPool>, id: i64) -> AppResult<Option<crate::models::Topico>> {
    topicos::obter(state.inner(), id).await
}
