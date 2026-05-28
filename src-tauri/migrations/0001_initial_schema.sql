-- Mente Foco - Schema inicial v1.0
-- Princípio: Backend é única fonte de verdade. Frontend nunca calcula.

CREATE TABLE IF NOT EXISTS concursos (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  nome        TEXT NOT NULL,
  cargo       TEXT,
  data_prova  DATE NOT NULL,
  ativo       INTEGER NOT NULL DEFAULT 0,
  criado_em   DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS materias (
  id                   INTEGER PRIMARY KEY AUTOINCREMENT,
  concurso_id          INTEGER NOT NULL REFERENCES concursos(id) ON DELETE CASCADE,
  nome                 TEXT NOT NULL,
  peso                 REAL NOT NULL DEFAULT 1.0 CHECK(peso > 0),
  qtd_questoes_edital  INTEGER NOT NULL DEFAULT 0 CHECK(qtd_questoes_edital >= 0),
  ativa                INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS topicos (
  id                  INTEGER PRIMARY KEY AUTOINCREMENT,
  materia_id          INTEGER NOT NULL REFERENCES materias(id) ON DELETE CASCADE,
  nome                TEXT NOT NULL,
  formato             TEXT CHECK(formato IN ('PDF','Vídeo','Lei Seca','Livro','Áudio','Outro')),
  total_paginas       INTEGER,
  paginas_estudadas   INTEGER NOT NULL DEFAULT 0,
  concluido           INTEGER NOT NULL DEFAULT 0,
  ordem               INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS sessoes (
  id                INTEGER PRIMARY KEY AUTOINCREMENT,
  topico_id         INTEGER NOT NULL REFERENCES topicos(id),
  inicio            DATETIME NOT NULL,
  fim               DATETIME,
  duracao_segundos  INTEGER NOT NULL DEFAULT 0,
  concluida         INTEGER NOT NULL DEFAULT 0,
  observacoes       TEXT
);

CREATE TABLE IF NOT EXISTS revisoes (
  id              INTEGER PRIMARY KEY AUTOINCREMENT,
  topico_id       INTEGER NOT NULL REFERENCES topicos(id) ON DELETE CASCADE,
  nivel           TEXT NOT NULL CHECK(nivel IN ('R1','R2','R3')),
  data_prevista   DATE NOT NULL,
  data_feita      DATE,
  status          TEXT NOT NULL DEFAULT 'pendente' CHECK(status IN ('pendente','feita','pulada'))
);

CREATE TABLE IF NOT EXISTS simulados (
  id              INTEGER PRIMARY KEY AUTOINCREMENT,
  data            DATE NOT NULL,
  banca           TEXT NOT NULL,
  materia_id      INTEGER REFERENCES materias(id),
  assunto         TEXT,
  acertos         INTEGER NOT NULL CHECK(acertos >= 0),
  erros           INTEGER NOT NULL CHECK(erros >= 0),
  branco          INTEGER NOT NULL DEFAULT 0 CHECK(branco >= 0),
  total           INTEGER NOT NULL,
  percentual      REAL NOT NULL,
  nota_liquida    REAL
);

CREATE TABLE IF NOT EXISTS ciclo_dia (
  id                  INTEGER PRIMARY KEY AUTOINCREMENT,
  data                DATE NOT NULL,
  topico_id           INTEGER NOT NULL REFERENCES topicos(id),
  ordem               INTEGER NOT NULL,
  duracao_planejada   INTEGER NOT NULL,
  status              TEXT NOT NULL DEFAULT 'pendente' CHECK(status IN ('pendente','em_andamento','concluido','pulado')),
  sessao_id           INTEGER REFERENCES sessoes(id),
  origem              TEXT NOT NULL CHECK(origem IN ('revisao','novo_estudo'))
);

CREATE TABLE IF NOT EXISTS config (
  chave   TEXT PRIMARY KEY,
  valor   TEXT NOT NULL
);

-- Índices
CREATE INDEX IF NOT EXISTS idx_revisoes_pendentes ON revisoes(status, data_prevista);
CREATE INDEX IF NOT EXISTS idx_sessoes_data ON sessoes(inicio);
CREATE INDEX IF NOT EXISTS idx_simulados_data ON simulados(data);
CREATE INDEX IF NOT EXISTS idx_ciclo_data ON ciclo_dia(data, status);
CREATE INDEX IF NOT EXISTS idx_materias_concurso ON materias(concurso_id);
CREATE INDEX IF NOT EXISTS idx_topicos_materia ON topicos(materia_id);

-- Configurações padrão
INSERT OR IGNORE INTO config (chave, valor) VALUES
  ('meta_diaria_minutos', '240'),
  ('duracao_bloco_padrao_min', '50'),
  ('som_fim_bloco', 'true'),
  ('tema', 'claro'),
  ('schema_version', '1');
