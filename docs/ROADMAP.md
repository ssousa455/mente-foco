# Roadmap

## v1.0 — MVP ✅ (entregue)
- Cadastro multi-concurso com matérias, tópicos, pesos
- Tela Hoje com motor de ciclo (revisões + déficit + acerto)
- Cronômetro robusto (resiste a sleep/hibernate)
- Revisões espaçadas R1/R2/R3 com recálculo
- Simulados com cálculo CESPE
- Dashboard com KPIs e gráficos
- Histórico (barras + lista de sessões)
- Import/Export TXT formato MFTXT (alimentação por IA)
- Backup manual do banco SQLite
- Schema versionado via sqlx::migrate

## v1.1 — Polimento
- [ ] Tema escuro real (já tem config, falta CSS)
- [ ] Atalhos de teclado (Espaço = iniciar/pausar, Enter = concluir bloco)
- [ ] "Marcar todas revisões atrasadas como feitas hoje"
- [ ] Heatmap calendário do ano (Histórico)
- [ ] Notificação no fim do bloco (som + toast)

## v1.2 — Automação
- [ ] Backup automático rotacionado (7 dias, %APPDATA%/MenteFoco/backups/)
- [ ] Detecção de sessão aberta no boot ("Continuar de onde parou?")
- [ ] Modo "concentração" (esconde sidebar, só mostra cronômetro)

## v1.3 — Edital flexível
- [ ] Importar edital colando texto livre (heurística além do MFTXT)
- [ ] Templates de concursos populares (PF, PRF, INSS, ICMS, TJ...)

## v2.0 — Cloud opt-in
- [ ] Banco no Dropbox/Drive/iCloud (apenas reaponta o `db_path`)
- [ ] Sync em multi-device sem servidor
