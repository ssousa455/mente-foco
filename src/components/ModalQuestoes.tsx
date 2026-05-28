import { useState, useEffect } from 'react';
import { calcularScore, criarSimulado, listarMaterias } from '../hooks/useCommands';
import type { Materia, ScoreResult } from '../lib/types';
import { dataISO, formatPercent } from '../lib/format';

interface Props {
  concursoId: number;
  materiaIdSugestao?: number | null;
  onClose: () => void;
  onSalvo: () => void;
}

const BANCAS = ['CESPE', 'CEBRASPE', 'FGV', 'FCC', 'VUNESP', 'IADES', 'Outras'];

export default function ModalQuestoes({ concursoId, materiaIdSugestao, onClose, onSalvo }: Props) {
  const [materias, setMaterias] = useState<Materia[]>([]);
  const [banca, setBanca] = useState('CESPE');
  const [materiaId, setMateriaId] = useState<number | null>(materiaIdSugestao ?? null);
  const [assunto, setAssunto] = useState('');
  const [acertos, setAcertos] = useState(0);
  const [erros, setErros] = useState(0);
  const [branco, setBranco] = useState(0);
  const [data, setData] = useState(dataISO());
  const [preview, setPreview] = useState<ScoreResult | null>(null);

  useEffect(() => {
    listarMaterias(concursoId).then(setMaterias).catch(() => setMaterias([]));
  }, [concursoId]);

  useEffect(() => {
    if (acertos + erros + branco === 0) {
      setPreview(null);
      return;
    }
    calcularScore(acertos, erros, branco, banca).then(setPreview).catch(() => setPreview(null));
  }, [acertos, erros, branco, banca]);

  const cespeMode = banca.toUpperCase() === 'CESPE' || banca.toUpperCase() === 'CEBRASPE';

  const salvar = async () => {
    if (acertos + erros + branco === 0) {
      alert('Informe ao menos um valor');
      return;
    }
    await criarSimulado({
      data,
      banca,
      materia_id: materiaId,
      assunto: assunto || null,
      acertos,
      erros,
      branco,
    });
    onSalvo();
  };

  return (
    <div className="fixed inset-0 bg-black/40 z-50 flex items-center justify-center p-4">
      <div className="bg-white rounded-lg shadow-xl w-full max-w-2xl p-6">
        <div className="flex justify-between items-center mb-4">
          <h2 className="text-xl font-bold">Registrar questões / simulado</h2>
          <button onClick={onClose} className="text-slate-400 hover:text-slate-700 text-2xl">×</button>
        </div>

        <div className="grid grid-cols-2 gap-3 mb-3">
          <div>
            <label className="text-sm text-slate-600">Data</label>
            <input type="date" value={data} onChange={(e) => setData(e.target.value)} className="input w-full" />
          </div>
          <div>
            <label className="text-sm text-slate-600">Banca</label>
            <select value={banca} onChange={(e) => setBanca(e.target.value)} className="input w-full">
              {BANCAS.map((b) => <option key={b}>{b}</option>)}
            </select>
          </div>
          <div>
            <label className="text-sm text-slate-600">Matéria</label>
            <select
              value={materiaId ?? ''}
              onChange={(e) => setMateriaId(e.target.value ? +e.target.value : null)}
              className="input w-full"
            >
              <option value="">— (sem matéria) —</option>
              {materias.map((m) => <option key={m.id} value={m.id}>{m.nome}</option>)}
            </select>
          </div>
          <div>
            <label className="text-sm text-slate-600">Assunto (opcional)</label>
            <input value={assunto} onChange={(e) => setAssunto(e.target.value)} className="input w-full" placeholder="Ex: Crase" />
          </div>
        </div>

        <div className="grid grid-cols-3 gap-3 mb-3">
          <div>
            <label className="text-sm text-slate-600">✓ Acertos</label>
            <input type="number" min={0} value={acertos} onChange={(e) => setAcertos(+e.target.value || 0)} className="input w-full" />
          </div>
          <div>
            <label className="text-sm text-slate-600">✗ Erros</label>
            <input type="number" min={0} value={erros} onChange={(e) => setErros(+e.target.value || 0)} className="input w-full" />
          </div>
          <div>
            <label className="text-sm text-slate-600">○ Branco</label>
            <input type="number" min={0} value={branco} onChange={(e) => setBranco(+e.target.value || 0)} className="input w-full" />
          </div>
        </div>

        {cespeMode && (
          <p className="text-xs text-amber-700 bg-amber-50 border border-amber-200 rounded p-2 mb-3">
            ℹ️ Em CESPE/CEBRASPE, <strong>cada erro anula um acerto</strong> na nota líquida. Em branco não conta nem como erro nem como acerto.
          </p>
        )}

        {preview && (
          <div className="bg-slate-100 rounded p-3 mb-3 text-sm">
            <strong>Total:</strong> {preview.total} &nbsp;|&nbsp;
            <strong>% Acerto:</strong> {formatPercent(preview.percentual)}
            {preview.nota_liquida !== null && preview.nota_liquida !== undefined && (
              <> &nbsp;|&nbsp; <strong>Nota líq. (CESPE):</strong> {preview.nota_liquida}</>
            )}
          </div>
        )}

        <div className="flex justify-end gap-2 mt-4">
          <button onClick={onClose} className="btn btn-secondary">Cancelar</button>
          <button onClick={salvar} className="btn btn-primary">Salvar</button>
        </div>
      </div>
    </div>
  );
}
