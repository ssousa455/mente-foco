use tauri::State;
use chrono::Utc;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::BlocoCicloDetalhado;
use crate::repository::ciclo as repo;
use crate::services::cycle_engine;

#[tauri::command]
pub async fn ciclo_hoje(state: State<'_, DbPool>) -> AppResult<Vec<BlocoCicloDetalhado>> {
    let hoje = Utc::now().date_naive();
    // Se ciclo vazio, regenerar
    let blocos = repo::listar_data_detalhado(state.inner(), hoje).await?;
    if blocos.is_empty() {
        cycle_engine::regenerar_dia(state.inner(), hoje).await?;
        return repo::listar_data_detalhado(state.inner(), hoje).await;
    }
    Ok(blocos)
}

#[tauri::command]
pub async fn regenerar_ciclo_hoje(state: State<'_, DbPool>) -> AppResult<Vec<BlocoCicloDetalhado>> {
    let hoje = Utc::now().date_naive();
    cycle_engine::regenerar_dia(state.inner(), hoje).await?;
    repo::listar_data_detalhado(state.inner(), hoje).await
}

#[tauri::command]
pub async fn marcar_bloco_concluido(state: State<'_, DbPool>, id: i64) -> AppResult<()> {
    repo::marcar_concluido(state.inner(), id).await
}

#[tauri::command]
pub async fn marcar_bloco_pulado(state: State<'_, DbPool>, id: i64) -> AppResult<()> {
    repo::marcar_pulado(state.inner(), id).await
}
