use tauri::State;
use std::collections::HashMap;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::repository::config as repo;

#[tauri::command]
pub async fn config_obter_todas(state: State<'_, DbPool>) -> AppResult<HashMap<String, String>> {
    repo::obter_todas(state.inner()).await
}

#[tauri::command]
pub async fn config_definir(state: State<'_, DbPool>, chave: String, valor: String) -> AppResult<()> {
    repo::definir(state.inner(), &chave, &valor).await
}

#[tauri::command]
pub async fn config_obter(state: State<'_, DbPool>, chave: String) -> AppResult<Option<String>> {
    repo::obter(state.inner(), &chave).await
}

#[tauri::command]
pub fn app_data_dir_path() -> String {
    crate::db::app_data_dir().to_string_lossy().to_string()
}

#[tauri::command]
pub fn db_path_str() -> String {
    crate::db::db_path().to_string_lossy().to_string()
}
