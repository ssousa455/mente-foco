import { useEffect, useState } from 'react';
import { configObterTodas, configDefinir, exportarBanco, importarBanco, appDataDirPath, dbPathStr } from '../hooks/useCommands';
import { save, open } from '@tauri-apps/plugin-dialog';

export default function Configuracoes() {
  const [conf, setConf] = useState<Record<string, string>>({});
  const [dataDir, setDataDir] = useState('');
  const [dbPath, setDbPath] = useState('');

  const reload = async () => {
    setConf(await configObterTodas());
    setDataDir(await appDataDirPath());
    setDbPath(await dbPathStr());
  };
  useEffect(() => { reload(); }, []);

  const salvar = async (chave: string, valor: string) => {
    await configDefinir(chave, valor);
    setConf({ ...conf, [chave]: valor });
  };

  const exportBanco = async () => {
    const path = await save({ defaultPath: `mente-foco-backup-${new Date().toISOString().substring(0, 10)}.db`, filters: [{ name: 'SQLite DB', extensions: ['db'] }] });
    if (!path) return;
    await exportarBanco(path as string);
    alert('Backup salvo em:\n' + path);
  };

  const importBanco = async () => {
    const path = await open({ filters: [{ name: 'SQLite DB', extensions: ['db'] }] });
    if (!path) return;
    if (!confirm('Isso vai substituir TODO o banco atual.\nUma cópia de segurança será criada antes.\nContinuar?')) return;
    await importarBanco(path as string);
    alert('Banco restaurado. Reinicie o app para aplicar.');
  };

  return (
    <div className="max-w-3xl mx-auto">
      <h1 className="text-2xl font-bold mb-4">Configurações</h1>

      <div className="card mb-4">
        <h3 className="font-bold mb-3">Estudos</h3>
        <div className="space-y-3">
          <div>
            <label className="text-sm text-slate-600">Meta diária (minutos)</label>
            <input type="number" min={30} max={720} value={conf.meta_diaria_minutos || ''}
              onChange={(e) => salvar('meta_diaria_minutos', e.target.value)} className="input w-32 ml-2" />
            <span className="text-xs text-slate-400 ml-2">= {Math.round((parseInt(conf.meta_diaria_minutos || '0', 10)) / 60 * 10) / 10}h/dia</span>
          </div>
          <div>
            <label className="text-sm text-slate-600">Duração padrão do bloco (min)</label>
            <select value={conf.duracao_bloco_padrao_min || '50'} onChange={(e) => salvar('duracao_bloco_padrao_min', e.target.value)} className="input ml-2">
              <option value="25">25 (Pomodoro curto)</option>
              <option value="50">50 (Pomodoro longo)</option>
              <option value="90">90 (Bloco profundo)</option>
            </select>
          </div>
          <div>
            <label className="text-sm text-slate-600 flex items-center gap-2">
              <input type="checkbox" checked={conf.som_fim_bloco === 'true'}
                onChange={(e) => salvar('som_fim_bloco', e.target.checked ? 'true' : 'false')} />
              Tocar som ao fim do bloco
            </label>
          </div>
        </div>
      </div>

      <div className="card mb-4">
        <h3 className="font-bold mb-3">Backup / Migração</h3>
        <p className="text-sm text-slate-600 mb-3">
          O backup é um arquivo único <code>.db</code> com TODOS os seus dados. Pode ser restaurado em outra máquina.
          Para importar concursos novos via TXT, use a tela <strong>Edital</strong>.
        </p>
        <div className="flex gap-2">
          <button onClick={exportBanco} className="btn btn-primary">⤓ Exportar banco</button>
          <button onClick={importBanco} className="btn btn-secondary">⤒ Importar banco</button>
        </div>
        <div className="mt-3 text-xs text-slate-400 font-mono break-all">
          <p>Pasta de dados: <code>{dataDir}</code></p>
          <p>Banco: <code>{dbPath}</code></p>
        </div>
      </div>

      <div className="card">
        <h3 className="font-bold mb-2">Sobre</h3>
        <p className="text-sm text-slate-600">
          Mente Foco v1.0.0 — Sistema de controle de estudos para concursos.<br />
          Princípio: <em>"Zero decisões antes de estudar"</em>.<br />
          100% local, sem nuvem, sem login.
        </p>
      </div>
    </div>
  );
}
