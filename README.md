# Mente Foco

> Sistema de controle de estudos para concursos públicos.
> **Princípio:** *Zero decisões antes de estudar.* Abra → veja o que estudar → estude → feche.

---

## ⚡ Quick start (Windows 11)

```powershell
# 1. Pré-requisito ÚNICO que você precisa instalar manualmente:
#    Visual Studio Build Tools 2022 (Desktop development with C++).
#    Link: https://visualstudio.microsoft.com/visual-cpp-build-tools/
#    Marque "Desktop development with C++".

# 2. Abra PowerShell na pasta do projeto e rode:
.\scripts\setup.ps1

# 3. Modo dev (hot reload, ótimo para o primeiro teste):
.\scripts\dev.ps1

# 4. Quando quiser gerar o instalador .msi para uso diário:
.\scripts\build.ps1
# → Instalador em: .\src-tauri\target\release\bundle\msi\
```

Depois de instalar o `.msi`, basta dar duplo clique no atalho criado.
**Seus dados ficam em** `%APPDATA%\MenteFoco\mente-foco.db`.

---

## 🎯 O que o sistema faz

- **Tela Hoje (3 cliques para estudar):** ao abrir, mostra o próximo bloco. Iniciar → estudar → concluir.
- **Motor de ciclo inteligente:** prioriza revisões atrasadas, depois ataca matérias com déficit (peso × histórico).
- **Revisões espaçadas R1/R2/R3** com recálculo automático (R2 e R3 movem se você atrasar R1).
- **Simulados com cálculo CESPE/CEBRASPE:** nota líquida (errada anula certa) e % geral.
- **Dashboard:** dias restantes, % do edital, % de acerto 30d, gráficos de importância e horas.
- **Import/Export TXT alimentado por IA** (diferencial sobre planilhas — veja [docs/IMPORT_EXPORT_FORMAT.md](docs/IMPORT_EXPORT_FORMAT.md)).
- **Backup do banco** (arquivo `.db` único, copia/cola entre máquinas).

---

## 🚀 Diferencial: alimentação por IA

Em vez de digitar matéria por matéria, faça assim:

1. **Edital → Importar TXT (IA) → Ver template** — copia o template MFTXT.
2. Cole em **qualquer IA de pesquisa** (ChatGPT, Claude, Genspark, Perplexity):
   > *"Preencha este template com o edital mais recente do concurso XYZ. Mantenha o formato EXATO."*
3. Cole o resultado de volta no app, clique **Preview** e **Confirmar**.
4. Em ~2 minutos você tem um concurso novo com matérias, pesos e tópicos prontos.

Use a IA também para **bancos de questões**: peça para ela gerar acertos/erros simulados por matéria e registre no app.

---

## 📁 Estrutura

```
mente-foco/
├── src/                # Frontend React + TypeScript + Tailwind
├── src-tauri/          # Backend Rust (commands, services, repository, sqlx)
│   ├── migrations/     # SQL versionado
│   └── icons/          # Ícones do app
├── scripts/            # PowerShell para Windows
└── docs/               # ARCHITECTURE.md, AI_AGENT_GUIDE.md, etc.
```

Documentos importantes:
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — visão completa para humanos e IAs
- [`docs/AI_AGENT_GUIDE.md`](docs/AI_AGENT_GUIDE.md) — guia específico para outra IA continuar o projeto sem quebrá-lo
- [`docs/IMPORT_EXPORT_FORMAT.md`](docs/IMPORT_EXPORT_FORMAT.md) — formato MFTXT
- [`docs/ROADMAP.md`](docs/ROADMAP.md) — próximas evoluções

---

## 🧪 Testes

```powershell
# Testes Rust (regras de negócio críticas — score CESPE, scheduler de revisões)
cd src-tauri
cargo test
```

Cobertura focada em `services/` (score_calculator, review_scheduler, cycle_engine, io_data).

---

## ❓ Troubleshooting

| Problema | Solução |
|---|---|
| `setup.ps1` reclama de execution policy | Rode no PowerShell: `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned` |
| Build falha com erro de `link.exe` | Visual Studio Build Tools não foi instalado com o componente C++ |
| `pnpm` não é reconhecido | Rode `.\scripts\activate-env.ps1` antes |
| App abre em branco | Veja DevTools com `Ctrl+Shift+I` (em modo dev) |
| Quer voltar a um backup | `Configurações → Importar banco` |

---

## 📜 Licença

Uso pessoal. Código-fonte aberto para você e qualquer IA que quiser evoluí-lo.
