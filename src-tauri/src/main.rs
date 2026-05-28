// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod db;
mod errors;
mod models;
mod repository;
mod services;
mod commands;
mod templates;

use tauri::Manager;

#[tokio::main]
async fn main() {
    env_logger::init();

    let pool = match db::init_pool().await {
        Ok(p) => p,
        Err(e) => {
            eprintln!("ERRO FATAL ao inicializar banco: {}", e);
            std::process::exit(1);
        }
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(pool)
        .setup(|app| {
            // Carrega janela principal
            #[cfg(debug_assertions)]
            {
                let window = app.get_webview_window("main").unwrap();
                window.open_devtools();
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // concursos
            commands::concursos::listar_concursos,
            commands::concursos::obter_concurso_ativo,
            commands::concursos::criar_concurso,
            commands::concursos::ativar_concurso,
            commands::concursos::atualizar_concurso,
            commands::concursos::deletar_concurso,
            // materias
            commands::materias::listar_materias,
            commands::materias::criar_materia,
            commands::materias::atualizar_materia,
            commands::materias::desativar_materia,
            // topicos
            commands::topicos::listar_topicos,
            commands::topicos::criar_topico,
            commands::topicos::atualizar_topico,
            commands::topicos::marcar_topico_concluido,
            commands::topicos::deletar_topico,
            // ciclo
            commands::ciclo::ciclo_hoje,
            commands::ciclo::regenerar_ciclo_hoje,
            commands::ciclo::marcar_bloco_concluido,
            commands::ciclo::marcar_bloco_pulado,
            // sessoes
            commands::sessoes::iniciar_sessao,
            commands::sessoes::finalizar_sessao,
            commands::sessoes::sessao_aberta,
            commands::sessoes::descartar_sessoes_abertas,
            commands::sessoes::segundos_estudados_hoje,
            commands::sessoes::registrar_estudo_inicial,
            commands::sessoes::sessoes_recentes,
            commands::sessoes::obter_topico,
            // revisoes
            commands::revisoes::revisoes_pendentes,
            commands::revisoes::revisoes_proximas,
            commands::revisoes::marcar_revisao_feita,
            commands::revisoes::marcar_revisao_pulada,
            // simulados
            commands::simulados::calcular_score,
            commands::simulados::criar_simulado,
            commands::simulados::listar_simulados,
            commands::simulados::deletar_simulado,
            // stats
            commands::stats::dashboard_kpis,
            commands::stats::materias_stats,
            commands::stats::horas_por_dia,
            commands::stats::heatmap_ano,
            // config
            commands::config::config_obter_todas,
            commands::config::config_definir,
            commands::config::config_obter,
            commands::config::app_data_dir_path,
            commands::config::db_path_str,
            // io_data
            commands::io_data::preview_importar_mftxt,
            commands::io_data::importar_mftxt,
            commands::io_data::exportar_mftxt,
            commands::io_data::exportar_banco,
            commands::io_data::importar_banco,
            commands::io_data::ler_arquivo_texto,
            commands::io_data::escrever_arquivo_texto,
            commands::io_data::template_mftxt,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao executar tauri");
}
