use crate::models::ScoreResult;

/// Calcula score de um simulado. Banca CESPE/CEBRASPE: erro anula acerto.
/// Em branco NÃO conta como erro nem acerto na nota líquida.
pub fn calcular_score(acertos: i64, erros: i64, branco: i64, banca: &str) -> ScoreResult {
    let total = acertos + erros + branco;
    let percentual = if total > 0 {
        acertos as f64 / total as f64
    } else {
        0.0
    };

    let banca_upper = banca.to_uppercase();
    let nota_liquida = if banca_upper == "CESPE" || banca_upper == "CEBRASPE" {
        Some((acertos - erros) as f64)
    } else {
        None
    };

    ScoreResult { total, percentual, nota_liquida }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cespe_basico() {
        let r = calcular_score(20, 5, 5, "CESPE");
        assert_eq!(r.total, 30);
        assert!((r.percentual - 20.0 / 30.0).abs() < 1e-9);
        assert_eq!(r.nota_liquida, Some(15.0));
    }

    #[test]
    fn cebraspe_alias() {
        let r = calcular_score(10, 3, 0, "cebraspe");
        assert_eq!(r.nota_liquida, Some(7.0));
    }

    #[test]
    fn outras_bancas_sem_nota_liquida() {
        let r = calcular_score(15, 5, 0, "FGV");
        assert_eq!(r.nota_liquida, None);
        assert!((r.percentual - 0.75).abs() < 1e-9);
    }

    #[test]
    fn branco_nao_anula_em_cespe() {
        // 10 acertos, 0 erros, 20 brancos -> nota líquida 10
        let r = calcular_score(10, 0, 20, "CESPE");
        assert_eq!(r.nota_liquida, Some(10.0));
        assert_eq!(r.total, 30);
    }

    #[test]
    fn zero_total() {
        let r = calcular_score(0, 0, 0, "CESPE");
        assert_eq!(r.total, 0);
        assert_eq!(r.percentual, 0.0);
        assert_eq!(r.nota_liquida, Some(0.0));
    }
}
