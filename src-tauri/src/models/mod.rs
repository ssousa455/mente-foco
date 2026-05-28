use serde::{Deserialize, Serialize};
use chrono::{NaiveDate, NaiveDateTime};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Concurso {
    pub id: i64,
    pub nome: String,
    pub cargo: Option<String>,
    pub data_prova: NaiveDate,
    pub ativo: bool,
    pub criado_em: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NovoConcurso {
    pub nome: String,
    pub cargo: Option<String>,
    pub data_prova: NaiveDate,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Materia {
    pub id: i64,
    pub concurso_id: i64,
    pub nome: String,
    pub peso: f64,
    pub qtd_questoes_edital: i64,
    pub ativa: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NovaMateria {
    pub concurso_id: i64,
    pub nome: String,
    pub peso: f64,
    pub qtd_questoes_edital: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Topico {
    pub id: i64,
    pub materia_id: i64,
    pub nome: String,
    pub formato: Option<String>,
    pub total_paginas: Option<i64>,
    pub paginas_estudadas: i64,
    pub concluido: bool,
    pub ordem: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NovoTopico {
    pub materia_id: i64,
    pub nome: String,
    pub formato: Option<String>,
    pub total_paginas: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Sessao {
    pub id: i64,
    pub topico_id: i64,
    pub inicio: NaiveDateTime,
    pub fim: Option<NaiveDateTime>,
    pub duracao_segundos: i64,
    pub concluida: bool,
    pub observacoes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Revisao {
    pub id: i64,
    pub topico_id: i64,
    pub nivel: String,
    pub data_prevista: NaiveDate,
    pub data_feita: Option<NaiveDate>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Simulado {
    pub id: i64,
    pub data: NaiveDate,
    pub banca: String,
    pub materia_id: Option<i64>,
    pub assunto: Option<String>,
    pub acertos: i64,
    pub erros: i64,
    pub branco: i64,
    pub total: i64,
    pub percentual: f64,
    pub nota_liquida: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NovoSimulado {
    pub data: NaiveDate,
    pub banca: String,
    pub materia_id: Option<i64>,
    pub assunto: Option<String>,
    pub acertos: i64,
    pub erros: i64,
    pub branco: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct CicloDia {
    pub id: i64,
    pub data: NaiveDate,
    pub topico_id: i64,
    pub ordem: i64,
    pub duracao_planejada: i64,
    pub status: String,
    pub sessao_id: Option<i64>,
    pub origem: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlocoCicloDetalhado {
    pub ciclo: CicloDia,
    pub topico_nome: String,
    pub materia_nome: String,
    pub revisao_id: Option<i64>,
    pub revisao_nivel: Option<String>,
    pub atraso_dias: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreResult {
    pub total: i64,
    pub percentual: f64,
    pub nota_liquida: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardKpis {
    pub concurso_ativo: Option<Concurso>,
    pub dias_restantes: Option<i64>,
    pub percentual_edital: f64,
    pub percentual_acerto_30d: f64,
    pub revisoes_pendentes: i64,
    pub horas_estudadas_total: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MateriaStat {
    pub materia: Materia,
    pub horas_estudadas: f64,
    pub participacao_pct: f64,
    pub pontos: f64,
    pub acerto_30d: Option<f64>,
}
