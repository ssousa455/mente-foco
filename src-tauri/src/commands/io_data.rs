use tauri::State;
use std::path::PathBuf;
use crate::db::DbPool;
use crate::errors::{AppError, AppResult};
use crate::services::io_data;

#[tauri::command]
pub async fn preview_importar_mftxt(_state: State<'_, DbPool>, conteudo: String) -> AppResult<io_data::ImportPreview> {
    io_data::parse_mftxt(&conteudo)
}

#[tauri::command]
pub async fn importar_mftxt(state: State<'_, DbPool>, conteudo: String) -> AppResult<i64> {
    let p = io_data::parse_mftxt(&conteudo)?;
    io_data::importar_mftxt(state.inner(), &p).await
}

#[tauri::command]
pub async fn ler_arquivo_texto(path: String) -> AppResult<String> {
    let conteudo = std::fs::read_to_string(&path)?;
    Ok(conteudo)
}

#[tauri::command]
pub async fn escrever_arquivo_texto(path: String, conteudo: String) -> AppResult<()> {
    std::fs::write(&path, conteudo)?;
    Ok(())
}

#[tauri::command]
pub async fn exportar_mftxt(state: State<'_, DbPool>, concurso_id: i64) -> AppResult<String> {
    io_data::exportar_mftxt(state.inner(), concurso_id).await
}

#[tauri::command]
pub async fn exportar_banco(destino: String) -> AppResult<()> {
    let p = PathBuf::from(destino);
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    io_data::backup_db(&p)
}

#[tauri::command]
pub async fn importar_banco(origem: String) -> AppResult<()> {
    let p = PathBuf::from(origem);
    if !p.exists() {
        return Err(AppError::Validation("Arquivo de origem não existe".into()));
    }
    io_data::restore_db(&p)
}

/// Retorna o template MFTXT para o usuário copiar e dar para uma IA.
#[tauri::command]
pub fn template_mftxt() -> String {
    crate::templates::MFTXT_TEMPLATE.to_string()
}
