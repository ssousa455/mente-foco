use tauri::State;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::{Materia, NovaMateria};
use crate::repository::materias as repo;

#[tauri::command]
pub async fn listar_materias(state: State<'_, DbPool>, concurso_id: i64) -> AppResult<Vec<Materia>> {
    repo::listar_por_concurso(state.inner(), concurso_id).await
}

#[tauri::command]
pub async fn criar_materia(state: State<'_, DbPool>, dados: NovaMateria) -> AppResult<i64> {
    if dados.peso <= 0.0 {
        return Err(crate::errors::AppError::Validation("Peso deve ser > 0".into()));
    }
    if dados.nome.trim().is_empty() {
        return Err(crate::errors::AppError::Validation("Nome obrigatório".into()));
    }
    repo::criar(state.inner(), &dados).await
}

#[tauri::command]
pub async fn atualizar_materia(
    state: State<'_, DbPool>,
    id: i64,
    nome: String,
    peso: f64,
    qtd_questoes_edital: i64,
) -> AppResult<()> {
    if peso <= 0.0 {
        return Err(crate::errors::AppError::Validation("Peso deve ser > 0".into()));
    }
    repo::atualizar(state.inner(), id, &nome, peso, qtd_questoes_edital).await
}

#[tauri::command]
pub async fn desativar_materia(state: State<'_, DbPool>, id: i64) -> AppResult<()> {
    repo::desativar(state.inner(), id).await
}
