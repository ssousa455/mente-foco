use tauri::State;
use chrono::Utc;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::Revisao;
use crate::repository::revisoes as repo;
use crate::services::review_scheduler;

#[tauri::command]
pub async fn revisoes_pendentes(state: State<'_, DbPool>, concurso_id: i64) -> AppResult<Vec<Revisao>> {
    repo::pendentes_concurso(state.inner(), concurso_id).await
}

#[tauri::command]
pub async fn revisoes_proximas(state: State<'_, DbPool>, concurso_id: i64, dias: i64) -> AppResult<Vec<Revisao>> {
    repo::proximas_concurso(state.inner(), concurso_id, dias).await
}

#[tauri::command]
pub async fn marcar_revisao_feita(state: State<'_, DbPool>, revisao_id: i64) -> AppResult<()> {
    let hoje = Utc::now().date_naive();
    review_scheduler::marcar_feita(state.inner(), revisao_id, hoje).await
}

#[tauri::command]
pub async fn marcar_revisao_pulada(state: State<'_, DbPool>, revisao_id: i64) -> AppResult<()> {
    review_scheduler::marcar_pulada(state.inner(), revisao_id).await
}
