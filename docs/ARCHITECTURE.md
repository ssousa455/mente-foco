# ARCHITECTURE.md — Mente Foco

> Documento canônico de arquitetura. **Qualquer IA ou desenvolvedor que vá tocar no código DEVE ler isto primeiro.**

---

## 1. Princípio diretor

> **Zero decisões antes de estudar.**

Toda decisão de UI, dado e regra de negócio deve servir esse princípio. Se uma feature pede ao usuário que decida o que fazer antes de estudar, ela está errada.

---

## 2. Stack

| Camada | Tecnologia | Versão alvo |
|---|---|---|
| Shell desktop | Tauri | 2.x |
| UI | React + TypeScript | 18.x / 5.x |
| Estilo | Tailwind CSS | 3.x |
| Roteamento | React Router | 6.x |
| Gráficos | Recharts | 2.x |
| Backend | Rust | stable (MSVC no Windows) |
| ORM/Query | sqlx | 0.7 (queries dinâmicas) |
| Banco | SQLite (arquivo local) | embarcado |
| Plugins Tauri | dialog, fs | 2.x |

---

## 3. Arquitetura em camadas (REGRAS INVIOLÁVEIS)

```
┌────────────────────────────────────────────────────┐
│  Frontend (Webview Tauri)                          │
│  React + TS + Tailwind                             │
│  src/pages/*, src/components/*                     │
│  → SÓ renderiza e chama invoke() via useCommands   │
└──────────────────┬─────────────────────────────────┘
                   │ invoke() tipado (src/hooks/useCommands.ts)
┌──────────────────▼─────────────────────────────────┐
│  Commands (Rust) — porta de entrada IPC            │
│  src-tauri/src/commands/*                          │
│  → Validam entrada, chamam services, retornam DTO  │
│  → NÃO fazem SQL, NÃO contêm regras de negócio     │
└──────────────────┬─────────────────────────────────┘
┌──────────────────▼─────────────────────────────────┐
│  Services (Rust) — REGRAS DE NEGÓCIO PURAS         │
│  src-tauri/src/services/*                          │
│  → score_calculator, review_scheduler,             │
│    cycle_engine, stats, io_data                    │
│  → Recebem dados, retornam dados (testáveis)       │
└──────────────────┬─────────────────────────────────┘
┌──────────────────▼─────────────────────────────────┐
│  Repository (Rust) — acesso ao banco               │
│  src-tauri/src/repository/*                        │
│  → SOMENTE CRUD e queries. SEM regras.             │
└──────────────────┬─────────────────────────────────┘
┌──────────────────▼─────────────────────────────────┐
│  SQLite — %APPDATA%/MenteFoco/mente-foco.db        │
└────────────────────────────────────────────────────┘
```

### Regras invioláveis

1. **UI nunca calcula nada importante.** Nota CESPE, déficit, ordem do ciclo, datas de revisão: **sempre** o backend calcula.
2. **Services não tocam SQL.** Sempre via Repository.
3. **Repository não contém regras.** Só CRUD e queries.
4. **Commands não contêm regras.** Validam entrada e delegam.
5. **Backend é a única fonte de verdade** para tudo que é calculado.

Se você for adicionar uma feature nova, identifique em qual camada cada parte vai. Se está confuso, é porque alguma regra acima está sendo quebrada.

---

## 4. Modelo de dados (resumo)

Veja [`src-tauri/migrations/0001_initial_schema.sql`](../src-tauri/migrations/0001_initial_schema.sql) para o schema completo.

```
concursos (1) ──┬─ (N) materias ──┬─ (N) topicos ──┬─ (N) sessoes
                │                  │                ├─ (N) revisoes (R1/R2/R3)
                │                  │                └─ (N) ciclo_dia (referência)
                │                  └─ (N) simulados (opcional materia_id)
                └─ config (key/value)
```

**Decisões críticas:**
- `materias.ativa = 0` em vez de DELETE (preserva integridade histórica).
- `simulados` armazena `total`/`percentual`/`nota_liquida` **calculados pelo backend** na inserção (nunca aceita do frontend).
- `ciclo_dia` é **idempotente por data**: ao regenerar, apaga primeiro o ciclo do mesmo dia.

---

## 5. Regras de negócio críticas (têm testes!)

### 5.1 `score_calculator` — Nota CESPE/CEBRASPE
- `acertos + erros + branco = total`
- `percentual = acertos / total`
- Banca CESPE/CEBRASPE → `nota_liquida = acertos - erros`
- Outras bancas → `nota_liquida = None`
- **Em branco NÃO conta** como erro nem acerto na nota líquida.

### 5.2 `review_scheduler` — Revisões espaçadas
- Após estudo inicial em data D: cria R1 = D+1, R2 = D+7, R3 = D+30.
- R1 feita em data F → R2 recalcula para F + 6 dias (diff R2-R1).
- R2 feita em data F → R3 recalcula para F + 23 dias.
- **Pular** não recalcula subsequentes (mantém data prevista).

### 5.3 `cycle_engine` — Motor do ciclo do dia
1. Revisões pendentes (data_prevista ≤ hoje), ordenadas por data asc.
2. Tempo restante = meta_diaria − soma(revisões).
3. Para cada matéria: `deficit = participacao_esperada(peso) − participacao_real(horas)`.
4. Ordena por `(deficit desc, acerto_30d asc)`.
5. Round-robin pegando próximo tópico não-concluído de cada matéria até preencher tempo.

**Determinístico** — mesmo input ⇒ mesmo output. Testável.

---

## 6. Importação / Exportação (formato MFTXT)

Veja [`IMPORT_EXPORT_FORMAT.md`](IMPORT_EXPORT_FORMAT.md).

**Por que importa muito:** é o diferencial sobre planilhas. O usuário usa IA de pesquisa para gerar conteúdo (concursos novos, edital atualizado) e o sistema absorve. Manter esse formato simples e estável é prioridade.

---

## 7. Tratamento de erros

- `AppError` em `src-tauri/src/errors.rs` cobre todos os casos.
- Serializa para string ao retornar via Tauri (frontend recebe `string`).
- Convenções:
  - `Validation` — usuário fez algo inválido (mostre no UI).
  - `NotFound` — recurso não existe.
  - `Database` / `Migrate` / `Io` — infra (logar e mostrar erro genérico).

No frontend, sempre envelope as chamadas com try/catch e mostre `alert(String(e))` no mínimo.

---

## 8. Caminhos e arquivos

- **Banco:** `%APPDATA%\MenteFoco\mente-foco.db` (Windows) ou `~/.local/share/MenteFoco/mente-foco.db` (dev Linux).
- **Backups:** `%APPDATA%\MenteFoco\backups\`.
- **Não escreva** no diretório do app — pode ser sobrescrito em updates.

---

## 9. Testes

- **Foco:** `services/*` (regras críticas). Ver `score_calculator.rs` e `review_scheduler.rs` com `#[cfg(test)]`.
- **Como rodar:**
  ```powershell
  cd src-tauri
  cargo test
  ```
- Se for adicionar uma regra nova: **escreva o teste antes** ou o PR é recusado mentalmente.

---

## 10. Versionamento e migrations

- Migrations em `src-tauri/migrations/NNNN_descricao.sql`.
- **NUNCA edite uma migration já aplicada.** Crie uma nova.
- O `db.rs` roda `sqlx::migrate!` automaticamente na inicialização.
- Tabela `config` tem `schema_version` — atualize a cada migration que faça sentido.

---

## 11. UX: padrões obrigatórios

- Linguagem em **português brasileiro** sempre.
- Cores: branca (claro), `brand-600` (#2563eb) para ações primárias, `slate-*` para texto.
- Botões: classes `.btn`, `.btn-primary`, `.btn-secondary`, `.btn-danger` em `src/index.css`.
- Modais: overlay `bg-black/40 z-50`, conteúdo centralizado, botão de fechar `×` no topo.
- **Nunca exigir mais de 3 cliques** para iniciar um estudo.

---

## 12. Não-objetivos (v1)

- Sincronização em nuvem
- App mobile
- Multiusuário
- Login/autenticação
- Internacionalização (PT-BR fixo)

Se alguém pedir uma dessas, é roadmap futuro — **não** misture na v1.
