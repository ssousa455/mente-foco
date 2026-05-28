# AI_AGENT_GUIDE.md — Como evoluir este projeto sem quebrá-lo

> Você é uma IA (ou desenvolvedor humano) recebendo este projeto para continuar/corrigir. Este guia te poupa horas.

## TL;DR — 5 regras de ouro

1. **Leia `ARCHITECTURE.md` antes de qualquer alteração.** As 4 camadas (UI / Commands / Services / Repository) são invioláveis.
2. **Backend é fonte de verdade.** Qualquer cálculo (nota, déficit, datas) **vai no Rust**, nunca no frontend.
3. **NUNCA edite uma migration já aplicada.** Crie `0002_*.sql`, `0003_*.sql`, etc.
4. **NUNCA quebre o formato MFTXT.** É contrato com o usuário e com IAs externas.
5. **Adicionou regra de negócio? Escreva o teste antes.** `cargo test` em `src-tauri/`.

---

## Mapa de arquivos por intenção

| Quero... | Vá para |
|---|---|
| Adicionar um campo no banco | Nova migration `src-tauri/migrations/`, atualize model em `src-tauri/src/models/mod.rs`, atualize repository e DTO em `src/lib/types.ts` |
| Adicionar uma tela nova | `src/pages/<Nome>.tsx`, registre em `src/App.tsx`, adicione link em `src/components/Sidebar.tsx` |
| Mudar cálculo da nota CESPE | `src-tauri/src/services/score_calculator.rs` (tem testes — atualize-os) |
| Mudar lógica do ciclo do dia | `src-tauri/src/services/cycle_engine.rs` |
| Mudar lógica de revisões | `src-tauri/src/services/review_scheduler.rs` |
| Mudar formato de importação | `src-tauri/src/services/io_data.rs` + `docs/IMPORT_EXPORT_FORMAT.md` + `src-tauri/src/templates.rs` |
| Adicionar comando IPC | (1) função em `src-tauri/src/commands/*.rs` com `#[tauri::command]`, (2) registre em `main.rs`, (3) wrapper em `src/hooks/useCommands.ts` |
| Adicionar configuração nova | Tabela `config` (key/value) → use `repository::config::definir`. UI em `src/pages/Configuracoes.tsx`. |

---

## Anti-padrões a evitar

❌ Calcular nota líquida CESPE no frontend
❌ Fazer SQL direto no service ou no command
❌ Adicionar regra de negócio no repository
❌ Deletar matérias/concursos sem confirmação dupla
❌ Adicionar dependências pesadas sem necessidade (mantenha enxuto)
❌ Quebrar a deserialização SQLite trocando tipo de coluna sem migration
❌ Misturar lógica de duas telas em um único componente

---

## Como rodar os testes

```powershell
cd src-tauri
cargo test               # roda tudo
cargo test score         # só score_calculator
cargo test review        # só review_scheduler
```

Frontend (opcional, não há testes obrigatórios v1):
```powershell
pnpm test
```

---

## Build & distribuição

```powershell
.\scripts\activate-env.ps1
.\scripts\build.ps1
# → src-tauri\target\release\bundle\msi\MenteFoco_1.0.0_x64_en-US.msi
```

Testar em Windows Sandbox antes de distribuir.

---

## Versionamento

- `Cargo.toml` (versão do app)
- `package.json` (versão do projeto)
- `src-tauri/tauri.conf.json` (versão visível ao usuário)
- `src/components/Sidebar.tsx` (rodapé)

Mantenha as 4 sincronizadas.

---

## Roadmap (do design original)

- **v1.0 (atual):** MVP completo — Hoje, Edital, Revisões, Questões, Dashboard, Histórico, Config, Import/Export TXT, Backup .db.
- **v1.1:** Atalhos de teclado, tema escuro real, polimento da UX, "Marcar todas revisões atrasadas como feitas".
- **v1.2:** Backup automático rotacionado (7 dias).
- **v1.3:** Importar edital colando texto livre (heurística além do MFTXT).
- **v2.0:** Sincronização opcional via arquivo único em pasta de nuvem (Dropbox/Drive).

---

## Quando pedir ajuda

Se uma mudança proposta exige quebrar **uma das 4 camadas** ou **o formato MFTXT**, pare. Pergunte ao usuário antes.

Se um teste já existente falha, **não o desabilite**. Entenda por que falhou e ajuste o código (não o teste) — testes refletem regras de negócio acordadas.
