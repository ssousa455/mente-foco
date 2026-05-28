import { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import ModalQuestoes from '../components/ModalQuestoes';
import { obterConcursoAtivo, listarSimulados, listarMaterias, deletarSimulado } from '../hooks/useCommands';
import type { Concurso, Simulado, Materia } from '../lib/types';
import { formatData, formatPercent } from '../lib/format';

export default function Questoes() {
  const [concurso, setConcurso] = useState<Concurso | null>(null);
  const [sims, setSims] = useState<Simulado[]>([]);
  const [materias, setMaterias] = useState<Materia[]>([]);
  const [show, setShow] = useState(false);

  const reload = async () => {
    const c = await obterConcursoAtivo();
    setConcurso(c);
    if (!c) return;
    setSims(await listarSimulados(c.id, 200));
    setMaterias(await listarMaterias(c.id));
  };
  useEffect(() => { reload(); }, []);

  if (!concurso) {
    return <p className="text-slate-600">Ative um concurso em <Link to="/edital" className="text-brand-600 underline">Edital</Link>.</p>;
  }

  const matNome = (id: number | null | undefined) => materias.find((m) => m.id === id)?.nome || '—';

  return (
    <div className="max-w-5xl mx-auto">
      <div className="flex justify-between items-center mb-4">
        <h1 className="text-2xl font-bold">Questões / Simulados</h1>
        <button onClick={() => setShow(true)} className="btn btn-primary">+ Registrar</button>
      </div>

      {sims.length === 0 ? (
        <div className="card text-center py-10 text-slate-500">
          Nenhum simulado registrado ainda. Clique em "Registrar" para adicionar o primeiro.
        </div>
      ) : (
        <div className="card overflow-x-auto">
          <table className="w-full text-sm">
            <thead className="text-left text-slate-500 border-b">
              <tr>
                <th className="py-2">Data</th>
                <th className="py-2">Banca</th>
                <th className="py-2">Matéria</th>
                <th className="py-2">Assunto</th>
                <th className="py-2 text-right">Acertos</th>
                <th className="py-2 text-right">Erros</th>
                <th className="py-2 text-right">Branco</th>
                <th className="py-2 text-right">% Acerto</th>
                <th className="py-2 text-right">Nota líq.</th>
                <th className="py-2"></th>
              </tr>
            </thead>
            <tbody>
              {sims.map((s) => (
                <tr key={s.id} className="border-b last:border-0 hover:bg-slate-50">
                  <td className="py-2">{formatData(s.data)}</td>
                  <td className="py-2">{s.banca}</td>
                  <td className="py-2">{matNome(s.materia_id)}</td>
                  <td className="py-2">{s.assunto || '—'}</td>
                  <td className="py-2 text-right text-green-700">{s.acertos}</td>
                  <td className="py-2 text-right text-red-700">{s.erros}</td>
                  <td className="py-2 text-right text-slate-500">{s.branco}</td>
                  <td className="py-2 text-right font-semibold">{formatPercent(s.percentual)}</td>
                  <td className="py-2 text-right">{s.nota_liquida !== null && s.nota_liquida !== undefined ? s.nota_liquida : '—'}</td>
                  <td className="py-2 text-right">
                    <button onClick={async () => { if (confirm('Deletar?')) { await deletarSimulado(s.id); reload(); } }} className="text-slate-400 hover:text-red-600 text-xs">×</button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {show && (
        <ModalQuestoes
          concursoId={concurso.id}
          onClose={() => setShow(false)}
          onSalvo={() => { setShow(false); reload(); }}
        />
      )}
    </div>
  );
}
