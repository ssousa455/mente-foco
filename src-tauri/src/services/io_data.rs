// Importação / Exportação de dados
// Formato: MFTXT v1 (Mente Foco Text) — formato leve, legível, gerável por IA
// Ver docs/IMPORT_EXPORT_FORMAT.md

use crate::db::DbPool;
use crate::errors::{AppError, AppResult};
use crate::models::{NovaMateria, NovoConcurso, NovoTopico};
use crate::repository::{concursos, materias, topicos};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ImportPreview {
    pub concurso_nome: String,
    pub cargo: Option<String>,
    pub data_prova: Option<NaiveDate>,
    pub materias: Vec<MateriaPreview>,
    pub avisos: Vec<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct MateriaPreview {
    pub nome: String,
    pub peso: f64,
    pub qtd_questoes_edital: i64,
    pub topicos: Vec<String>,
}

/// Faz parse do formato MFTXT (Mente Foco Text).
///
/// Diretivas suportadas (uma por linha, qualquer ordem antes dos blocos):
///   @CONCURSO: <nome>
///   @CARGO: <cargo>
///   @DATA_PROVA: YYYY-MM-DD
///
/// Bloco de matéria:
///   ## <Nome da Matéria> | peso=<float> | questoes=<int>
///   - <Topico 1>
///   - <Topico 2>
///
/// Linhas iniciadas por "#" são tituladas, "//" e "" são ignoradas.
pub fn parse_mftxt(input: &str) -> AppResult<ImportPreview> {
    let mut p = ImportPreview::default();
    let mut current_materia: Option<MateriaPreview> = None;

    for (idx, raw_line) in input.lines().enumerate() {
        let linha_num = idx + 1;
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }

        // Diretivas globais
        if let Some(rest) = line.strip_prefix("@CONCURSO:") {
            p.concurso_nome = rest.trim().to_string();
            continue;
        }
        if let Some(rest) = line.strip_prefix("@CARGO:") {
            p.cargo = Some(rest.trim().to_string());
            continue;
        }
        if let Some(rest) = line.strip_prefix("@DATA_PROVA:") {
            match NaiveDate::parse_from_str(rest.trim(), "%Y-%m-%d") {
                Ok(d) => p.data_prova = Some(d),
                Err(_) => p.avisos.push(format!("Linha {}: data inválida '{}'", linha_num, rest.trim())),
            }
            continue;
        }

        // Cabeçalho de matéria: ## Nome | peso=2.0 | questoes=10
        if line.starts_with("## ") {
            // fecha matéria anterior
            if let Some(m) = current_materia.take() {
                p.materias.push(m);
            }
            let conteudo = &line[3..];
            let partes: Vec<&str> = conteudo.split('|').map(|s| s.trim()).collect();
            let nome = partes.first().map(|s| s.to_string()).unwrap_or_default();
            let mut peso = 1.0;
            let mut qtd = 0i64;
            for part in partes.iter().skip(1) {
                if let Some(v) = part.strip_prefix("peso=") {
                    peso = v.parse().unwrap_or(1.0);
                } else if let Some(v) = part.strip_prefix("questoes=") {
                    qtd = v.parse().unwrap_or(0);
                } else if let Some(v) = part.strip_prefix("questões=") {
                    qtd = v.parse().unwrap_or(0);
                }
            }
            current_materia = Some(MateriaPreview {
                nome,
                peso,
                qtd_questoes_edital: qtd,
                topicos: Vec::new(),
            });
            continue;
        }

        // Tópico: começa com "- " ou "* "
        if let Some(t) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            if let Some(m) = current_materia.as_mut() {
                m.topicos.push(t.trim().to_string());
            } else {
                p.avisos.push(format!("Linha {}: tópico fora de matéria '{}'", linha_num, t));
            }
            continue;
        }

        // Linhas de título estilo "# Algo" (descartáveis, são contexto)
        if line.starts_with("#") {
            continue;
        }

        p.avisos.push(format!("Linha {}: ignorada '{}'", linha_num, line));
    }

    if let Some(m) = current_materia.take() {
        p.materias.push(m);
    }

    if p.concurso_nome.trim().is_empty() {
        return Err(AppError::Validation(
            "Arquivo MFTXT sem @CONCURSO definido".into(),
        ));
    }
    if p.data_prova.is_none() {
        return Err(AppError::Validation(
            "Arquivo MFTXT sem @DATA_PROVA definida".into(),
        ));
    }

    Ok(p)
}

/// Aplica o preview ao banco — cria novo concurso + matérias + tópicos.
pub async fn importar_mftxt(pool: &DbPool, preview: &ImportPreview) -> AppResult<i64> {
    let data_prova = preview.data_prova.ok_or_else(|| {
        AppError::Validation("Preview sem data_prova".into())
    })?;

    let id_concurso = concursos::criar(pool, &NovoConcurso {
        nome: preview.concurso_nome.clone(),
        cargo: preview.cargo.clone(),
        data_prova,
    }).await?;

    for m in &preview.materias {
        let id_m = materias::criar(pool, &NovaMateria {
            concurso_id: id_concurso,
            nome: m.nome.clone(),
            peso: m.peso,
            qtd_questoes_edital: m.qtd_questoes_edital,
        }).await?;

        for nome_t in &m.topicos {
            topicos::criar(pool, &NovoTopico {
                materia_id: id_m,
                nome: nome_t.clone(),
                formato: None,
                total_paginas: None,
            }).await?;
        }
    }

    Ok(id_concurso)
}

/// Exporta concurso para o formato MFTXT.
pub async fn exportar_mftxt(pool: &DbPool, concurso_id: i64) -> AppResult<String> {
    let c = concursos::obter(pool, concurso_id).await?
        .ok_or_else(|| AppError::NotFound(format!("concurso {}", concurso_id)))?;

    let mut out = String::new();
    out.push_str("// Mente Foco - Export MFTXT v1\n");
    out.push_str(&format!("// Gerado em: {}\n\n", chrono::Utc::now().date_naive()));
    out.push_str(&format!("@CONCURSO: {}\n", c.nome));
    if let Some(cargo) = &c.cargo {
        out.push_str(&format!("@CARGO: {}\n", cargo));
    }
    out.push_str(&format!("@DATA_PROVA: {}\n\n", c.data_prova));

    let mats = materias::listar_por_concurso(pool, concurso_id).await?;
    for m in mats {
        out.push_str(&format!("## {} | peso={} | questoes={}\n", m.nome, m.peso, m.qtd_questoes_edital));
        let tops = topicos::listar_por_materia(pool, m.id).await?;
        for t in tops {
            out.push_str(&format!("- {}\n", t.nome));
        }
        out.push('\n');
    }

    Ok(out)
}

/// Backup completo: copia o arquivo .db para um destino.
pub fn backup_db(destino: &std::path::Path) -> AppResult<()> {
    let origem = crate::db::db_path();
    std::fs::copy(&origem, destino)?;
    Ok(())
}

/// Restaura banco: substitui o atual. Faz cópia de segurança antes.
pub fn restore_db(origem: &std::path::Path) -> AppResult<()> {
    let destino = crate::db::db_path();
    // Cópia de segurança do atual
    if destino.exists() {
        let safe = crate::db::backups_dir().join(format!(
            "antes-restore-{}.db",
            chrono::Utc::now().format("%Y%m%d-%H%M%S")
        ));
        let _ = std::fs::copy(&destino, &safe);
    }
    std::fs::copy(origem, &destino)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_basico() {
        let txt = r#"
@CONCURSO: PF Agente
@CARGO: Agente
@DATA_PROVA: 2026-12-15

## Português | peso=2.0 | questoes=20
- Crase
- Concordância

## Direito Constitucional | peso=3.0 | questoes=25
- Art. 5º
- Organização do Estado
"#;
        let p = parse_mftxt(txt).unwrap();
        assert_eq!(p.concurso_nome, "PF Agente");
        assert_eq!(p.materias.len(), 2);
        assert_eq!(p.materias[0].topicos.len(), 2);
        assert_eq!(p.materias[1].peso, 3.0);
    }

    #[test]
    fn falha_sem_concurso() {
        let r = parse_mftxt("@DATA_PROVA: 2026-12-15\n");
        assert!(r.is_err());
    }
}
