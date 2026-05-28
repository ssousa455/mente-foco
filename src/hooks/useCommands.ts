// Wrappers tipados de invoke() — ÚNICO ponto onde o frontend toca no backend.
// Mantém o resto da app desacoplado da API Tauri.

import { invoke } from '@tauri-apps/api/core';
import type {
  Concurso, NovoConcurso, Materia, NovaMateria, Topico, NovoTopico,
  Sessao, Revisao, Simulado, NovoSimulado, BlocoCicloDetalhado,
  ScoreResult, DashboardKpis, MateriaStat, ImportPreview,
} from '../lib/types';

// === Concursos ===
export const listarConcursos = () => invoke<Concurso[]>('listar_concursos');
export const obterConcursoAtivo = () => invoke<Concurso | null>('obter_concurso_ativo');
export const criarConcurso = (dados: NovoConcurso) => invoke<number>('criar_concurso', { dados });
export const ativarConcurso = (id: number) => invoke<void>('ativar_concurso', { id });
export const atualizarConcurso = (id: number, nome: string, cargo: string | null, dataProva: string) =>
  invoke<void>('atualizar_concurso', { id, nome, cargo, dataProva });
export const deletarConcurso = (id: number) => invoke<void>('deletar_concurso', { id });

// === Matérias ===
export const listarMaterias = (concursoId: number) =>
  invoke<Materia[]>('listar_materias', { concursoId });
export const criarMateria = (dados: NovaMateria) => invoke<number>('criar_materia', { dados });
export const atualizarMateria = (id: number, nome: string, peso: number, qtdQuestoesEdital: number) =>
  invoke<void>('atualizar_materia', { id, nome, peso, qtdQuestoesEdital });
export const desativarMateria = (id: number) => invoke<void>('desativar_materia', { id });

// === Tópicos ===
export const listarTopicos = (materiaId: number) =>
  invoke<Topico[]>('listar_topicos', { materiaId });
export const criarTopico = (dados: NovoTopico) => invoke<number>('criar_topico', { dados });
export const atualizarTopico = (id: number, nome: string, formato: string | null, totalPaginas: number | null, paginasEstudadas: number) =>
  invoke<void>('atualizar_topico', { id, nome, formato, totalPaginas, paginasEstudadas });
export const marcarTopicoConcluido = (id: number, concluido: boolean) =>
  invoke<void>('marcar_topico_concluido', { id, concluido });
export const deletarTopico = (id: number) => invoke<void>('deletar_topico', { id });

// === Ciclo do dia ===
export const cicloHoje = () => invoke<BlocoCicloDetalhado[]>('ciclo_hoje');
export const regenerarCicloHoje = () => invoke<BlocoCicloDetalhado[]>('regenerar_ciclo_hoje');
export const marcarBlocoConcluido = (id: number) => invoke<void>('marcar_bloco_concluido', { id });
export const marcarBlocoPulado = (id: number) => invoke<void>('marcar_bloco_pulado', { id });

// === Sessões ===
export const iniciarSessao = (topicoId: number, cicloBlocoId: number | null) =>
  invoke<number>('iniciar_sessao', { topicoId, cicloBlocoId });
export const finalizarSessao = (id: number, duracaoSegundos: number, observacoes: string | null, cicloBlocoId: number | null) =>
  invoke<void>('finalizar_sessao', { id, duracaoSegundos, observacoes, cicloBlocoId });
export const sessaoAberta = () => invoke<Sessao | null>('sessao_aberta');
export const descartarSessoesAbertas = () => invoke<void>('descartar_sessoes_abertas');
export const segundosEstudadosHoje = () => invoke<number>('segundos_estudados_hoje');
export const registrarEstudoInicial = (topicoId: number) =>
  invoke<void>('registrar_estudo_inicial', { topicoId });
export const sessoesRecentes = (limit: number) => invoke<Sessao[]>('sessoes_recentes', { limit });
export const obterTopico = (id: number) => invoke<Topico | null>('obter_topico', { id });

// === Revisões ===
export const revisoesPendentes = (concursoId: number) =>
  invoke<Revisao[]>('revisoes_pendentes', { concursoId });
export const revisoesProximas = (concursoId: number, dias: number) =>
  invoke<Revisao[]>('revisoes_proximas', { concursoId, dias });
export const marcarRevisaoFeita = (revisaoId: number) =>
  invoke<void>('marcar_revisao_feita', { revisaoId });
export const marcarRevisaoPulada = (revisaoId: number) =>
  invoke<void>('marcar_revisao_pulada', { revisaoId });

// === Simulados ===
export const calcularScore = (acertos: number, erros: number, branco: number, banca: string) =>
  invoke<ScoreResult>('calcular_score', { acertos, erros, branco, banca });
export const criarSimulado = (dados: NovoSimulado) => invoke<number>('criar_simulado', { dados });
export const listarSimulados = (concursoId: number, limit: number) =>
  invoke<Simulado[]>('listar_simulados', { concursoId, limit });
export const deletarSimulado = (id: number) => invoke<void>('deletar_simulado', { id });

// === Stats ===
export const dashboardKpis = () => invoke<DashboardKpis>('dashboard_kpis');
export const materiasStats = (concursoId: number) =>
  invoke<MateriaStat[]>('materias_stats', { concursoId });
export const horasPorDia = (dias: number) => invoke<[string, number][]>('horas_por_dia', { dias });
export const heatmapAno = () => invoke<[string, number][]>('heatmap_ano');

// === Config ===
export const configObterTodas = () => invoke<Record<string, string>>('config_obter_todas');
export const configDefinir = (chave: string, valor: string) =>
  invoke<void>('config_definir', { chave, valor });
export const configObter = (chave: string) => invoke<string | null>('config_obter', { chave });
export const appDataDirPath = () => invoke<string>('app_data_dir_path');
export const dbPathStr = () => invoke<string>('db_path_str');

// === Import/Export ===
export const previewImportarMftxt = (conteudo: string) =>
  invoke<ImportPreview>('preview_importar_mftxt', { conteudo });
export const importarMftxt = (conteudo: string) =>
  invoke<number>('importar_mftxt', { conteudo });
export const exportarMftxt = (concursoId: number) =>
  invoke<string>('exportar_mftxt', { concursoId });
export const exportarBanco = (destino: string) =>
  invoke<void>('exportar_banco', { destino });
export const importarBanco = (origem: string) =>
  invoke<void>('importar_banco', { origem });
export const lerArquivoTexto = (path: string) => invoke<string>('ler_arquivo_texto', { path });
export const escreverArquivoTexto = (path: string, conteudo: string) =>
  invoke<void>('escrever_arquivo_texto', { path, conteudo });
export const templateMftxt = () => invoke<string>('template_mftxt');
