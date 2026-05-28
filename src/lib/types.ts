// DTOs compartilhados com o backend Rust (espelham models/mod.rs)

export interface Concurso {
  id: number;
  nome: string;
  cargo?: string | null;
  data_prova: string; // YYYY-MM-DD
  ativo: boolean;
  criado_em: string;
}

export interface NovoConcurso {
  nome: string;
  cargo?: string | null;
  data_prova: string;
}

export interface Materia {
  id: number;
  concurso_id: number;
  nome: string;
  peso: number;
  qtd_questoes_edital: number;
  ativa: boolean;
}

export interface NovaMateria {
  concurso_id: number;
  nome: string;
  peso: number;
  qtd_questoes_edital: number;
}

export interface Topico {
  id: number;
  materia_id: number;
  nome: string;
  formato?: string | null;
  total_paginas?: number | null;
  paginas_estudadas: number;
  concluido: boolean;
  ordem: number;
}

export interface NovoTopico {
  materia_id: number;
  nome: string;
  formato?: string | null;
  total_paginas?: number | null;
}

export interface Sessao {
  id: number;
  topico_id: number;
  inicio: string;
  fim?: string | null;
  duracao_segundos: number;
  concluida: boolean;
  observacoes?: string | null;
}

export interface Revisao {
  id: number;
  topico_id: number;
  nivel: 'R1' | 'R2' | 'R3';
  data_prevista: string;
  data_feita?: string | null;
  status: 'pendente' | 'feita' | 'pulada';
}

export interface Simulado {
  id: number;
  data: string;
  banca: string;
  materia_id?: number | null;
  assunto?: string | null;
  acertos: number;
  erros: number;
  branco: number;
  total: number;
  percentual: number;
  nota_liquida?: number | null;
}

export interface NovoSimulado {
  data: string;
  banca: string;
  materia_id?: number | null;
  assunto?: string | null;
  acertos: number;
  erros: number;
  branco: number;
}

export interface CicloDia {
  id: number;
  data: string;
  topico_id: number;
  ordem: number;
  duracao_planejada: number;
  status: 'pendente' | 'em_andamento' | 'concluido' | 'pulado';
  sessao_id?: number | null;
  origem: 'revisao' | 'novo_estudo';
}

export interface BlocoCicloDetalhado {
  ciclo: CicloDia;
  topico_nome: string;
  materia_nome: string;
  revisao_id?: number | null;
  revisao_nivel?: 'R1' | 'R2' | 'R3' | null;
  atraso_dias?: number | null;
}

export interface ScoreResult {
  total: number;
  percentual: number;
  nota_liquida?: number | null;
}

export interface DashboardKpis {
  concurso_ativo?: Concurso | null;
  dias_restantes?: number | null;
  percentual_edital: number;
  percentual_acerto_30d: number;
  revisoes_pendentes: number;
  horas_estudadas_total: number;
}

export interface MateriaStat {
  materia: Materia;
  horas_estudadas: number;
  participacao_pct: number;
  pontos: number;
  acerto_30d?: number | null;
}

export interface MateriaPreview {
  nome: string;
  peso: number;
  qtd_questoes_edital: number;
  topicos: string[];
}

export interface ImportPreview {
  concurso_nome: string;
  cargo?: string | null;
  data_prova?: string | null;
  materias: MateriaPreview[];
  avisos: string[];
}
