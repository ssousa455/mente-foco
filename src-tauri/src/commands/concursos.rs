use tauri::State;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::{Concurso, NovoConcurso};
use crate::repository::concursos as repo;
use chrono::NaiveDate;

#[tauri::command]
pub async fn listar_concursos(state: State<'_, DbPool>) -> AppResult<Vec<Concurso>> {
    repo::listar(state.inner()).await
}

#[tauri::command]
pub async fn obter_concurso_ativo(state: State<'_, DbPool>) -> AppResult<Option<Concurso>> {
    repo::obter_ativo(state.inner()).await
}

#[tauri::command]
pub async fn criar_concurso(state: State<'_, DbPool>, dados: NovoConcurso) -> AppResult<i64> {
    if dados.nome.trim().is_empty() {
        return Err(crate::errors::AppError::Validation("Nome obrigatório".into()));
    }
    repo::criar(state.inner(), &dados).await
}

#[tauri::command]
pub async fn ativar_concurso(state: State<'_, DbPool>, id: i64) -> AppResult<()> {
    repo::ativar(state.inner(), id).await
}

#[tauri::command]
pub async fn atualizar_concurso(
    state: State<'_, DbPool>,
    id: i64,
    nome: String,
    cargo: Option<String>,
    data_prova: NaiveDate,
) -> AppResult<()> {
    repo::atualizar(state.inner(), id, &nome, cargo.as_deref(), data_prova).await
}

#[tauri::command]
pub async fn deletar_concurso(state: State<'_, DbPool>, id: i64) -> AppResult<()> {
    repo::deletar(state.inner(), id).await
}
