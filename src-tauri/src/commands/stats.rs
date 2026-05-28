use tauri::State;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::{DashboardKpis, MateriaStat};
use crate::services::stats;

#[tauri::command]
pub async fn dashboard_kpis(state: State<'_, DbPool>) -> AppResult<DashboardKpis> {
    stats::dashboard_kpis(state.inner()).await
}

#[tauri::command]
pub async fn materias_stats(state: State<'_, DbPool>, concurso_id: i64) -> AppResult<Vec<MateriaStat>> {
    stats::materias_stats(state.inner(), concurso_id).await
}

#[tauri::command]
pub async fn horas_por_dia(state: State<'_, DbPool>, dias: i64) -> AppResult<Vec<(String, f64)>> {
    stats::horas_por_dia(state.inner(), dias).await
}

#[tauri::command]
pub async fn heatmap_ano(state: State<'_, DbPool>) -> AppResult<Vec<(String, f64)>> {
    stats::heatmap_ano(state.inner()).await
}
