# Formato MFTXT (Mente Foco Text) v1

Formato leve, legível por humanos, gerável por IAs, robusto a pequenas variações.

## Por quê esse formato?

Concurseiros gastam horas digitando o edital no sistema. O MFTXT inverte isso:
1. Você cola um template numa IA de pesquisa.
2. Pede pra ela preencher com o concurso desejado.
3. Importa o resultado no app em 2 cliques.

Resultado: **5 minutos** para adicionar um concurso completo — em vez de 1 hora digitando.

---

## Estrutura

```
// linhas começando com // são comentários (ignoradas)

@CONCURSO: Nome do concurso          // OBRIGATÓRIO
@CARGO: Cargo específico             // opcional
@DATA_PROVA: 2026-12-15              // OBRIGATÓRIO (YYYY-MM-DD)

## Nome da Matéria | peso=2.0 | questoes=20
- Tópico 1 dessa matéria
- Tópico 2 dessa matéria
* Tópico 3 (asterisco também aceito)

## Outra Matéria | peso=3.0 | questoes=25
- Tópico A
- Tópico B
```

## Regras de parsing (em ordem)

1. Linha vazia ou começando com `//` → ignorada.
2. `@CONCURSO:` / `@CARGO:` / `@DATA_PROVA:` → diretivas globais (qualquer ordem).
3. `## ` → começa nova matéria. Formato: `## Nome | peso=NUM | questoes=INT` ou `## Nome | peso=NUM | questões=INT`.
4. `- ` ou `* ` → tópico da matéria atual.
5. Outras linhas com `#` → ignoradas (são títulos de contexto).
6. Linhas desconhecidas → vão para `avisos[]` mas não bloqueiam o parse.

## Erros que bloqueiam importação

- Sem `@CONCURSO`
- Sem `@DATA_PROVA` ou data fora do formato `YYYY-MM-DD`

## Exemplo prático (Polícia Federal — Agente)

```
// Mente Foco — PF Agente 2026
@CONCURSO: Polícia Federal 2026
@CARGO: Agente de Polícia Federal
@DATA_PROVA: 2026-12-15

## Língua Portuguesa | peso=2.0 | questoes=20
- Compreensão e interpretação de textos
- Concordância verbal e nominal
- Crase
- Pontuação

## Direito Constitucional | peso=3.0 | questoes=25
- Princípios fundamentais (Art. 1º a 4º)
- Direitos e garantias fundamentais (Art. 5º)
- Organização do Estado
- Organização dos Poderes

## Direito Administrativo | peso=3.0 | questoes=20
- Princípios da administração pública
- Atos administrativos
- Licitações (Lei 14.133/2021)

## Raciocínio Lógico | peso=2.0 | questoes=15
- Proposições lógicas
- Tabelas-verdade
- Equivalências
```

## Prompt pronto para IA de pesquisa

> Use este template e preencha com **dados reais e atualizados** do edital mais recente do concurso `<NOME>`. Mantenha **exatamente** este formato (não invente sintaxe nova). Não escreva nada antes ou depois do bloco. Use no mínimo 4 tópicos por matéria.
>
> [Cole o template aqui]

## Como importar

1. App → **Edital** → **📥 Importar TXT (IA)**.
2. Cole o conteúdo OU clique em **📁 Carregar arquivo .txt**.
3. **🔍 Preview** para conferir.
4. **✓ Confirmar importação** — cria o concurso e o ativa.

## Como exportar

1. App → **Edital** → selecione o concurso.
2. Botão **⤓ Export** → baixa `<nome>.mftxt.txt`.

Usável para backup, migração entre máquinas, ou compartilhar configuração com outra pessoa.
