// Template MFTXT entregue ao usuário pela UI.
// Cole isto em qualquer IA de pesquisa (ChatGPT, Claude, Genspark, Perplexity)
// junto com o nome do concurso desejado.

pub const MFTXT_TEMPLATE: &str = r#"// ============================================================
// MENTE FOCO — Template MFTXT v1
// ============================================================
// Como usar:
// 1. Cole este texto inteiro numa IA de pesquisa.
// 2. Diga: "Preencha este template com dados reais do concurso X.
//          Use o edital mais recente. Mantenha o formato EXATO."
// 3. Cole o resultado num arquivo .txt
// 4. No Mente Foco: Edital → Importar TXT → escolha o arquivo
//
// Regras do formato:
// - Linhas começando com // são comentários (ignoradas).
// - @DIRETIVAS controlam o cabeçalho.
// - ## inicia uma matéria. Formato: ## Nome | peso=2.0 | questoes=20
// - "- " inicia um tópico dessa matéria.
// - Linhas em branco são ignoradas.
// ============================================================

@CONCURSO: NOME DO CONCURSO AQUI
@CARGO: Cargo específico (ex: Agente, Analista)
@DATA_PROVA: 2026-12-15

## Língua Portuguesa | peso=2.0 | questoes=20
- Compreensão e interpretação de textos
- Concordância verbal e nominal
- Crase
- Pontuação
- Reescrita de frases

## Direito Constitucional | peso=3.0 | questoes=25
- Princípios fundamentais (Art. 1º a 4º)
- Direitos e garantias fundamentais (Art. 5º)
- Direitos sociais
- Organização do Estado
- Organização dos Poderes

## Direito Administrativo | peso=3.0 | questoes=20
- Princípios da administração pública
- Atos administrativos
- Licitações (Lei 14.133/2021)
- Servidores públicos
- Processo administrativo

## Raciocínio Lógico | peso=2.0 | questoes=15
- Proposições lógicas
- Tabelas-verdade
- Equivalências
- Argumentação

// Adicione mais matérias seguindo o mesmo formato.
// O peso pode ser qualquer número > 0.
// questoes = quantas questões essa matéria costuma ter na prova.
"#;
