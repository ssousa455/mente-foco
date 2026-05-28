use tauri::State;
use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::{Topico, NovoTopico};
use crate::repository::topicos as repo;

#[tauri::command]
pub async fn listar_topicos(state: State<'_, DbPool>, materia_id: i64) -> AppResult<Vec<Topico>> {
    repo::listar_por_materia(state.inner(), materia_id).await
}

#[tauri::command]
pub async fn criar_topico(state: State<'_, DbPool>, dados: NovoTopico) -> AppResult<i64> {
    if dados.nome.trim().is_empty() {
        return Err(crate::errors::AppError::Validation("Nome obrigatório".into()));
    }
    repo::criar(state.inner(), &dados).await
}

#[tauri::command]
pub async fn atualizar_topico(
    state: State<'_, DbPool>,
    id: i64,
    nome: String,
    formato: Option<String>,
    total_paginas: Option<i64>,
    paginas_estudadas: i64,
) -> AppResult<()> {
    repo::atualizar(state.inner(), id, &nome, formato.as_deref(), total_paginas, paginas_estudadas).await
}

#[tauri::command]
pub async fn marcar_topico_concluido(state: State<'_, DbPool>, id: i64, concluido: bool) -> AppResult<()> {
    repo::marcar_concluido(state.inner(), id, concluido).await
}

#[tauri::command]
pub async fn deletar_topico(state: State<'_, DbPool>, id: i64) -> AppResult<()> {
    repo::deletar(state.inner(), id).await
}
