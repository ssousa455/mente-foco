import { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import { obterConcursoAtivo, revisoesPendentes, revisoesProximas, marcarRevisaoFeita, marcarRevisaoPulada, obterTopico } from '../hooks/useCommands';
import type { Concurso, Revisao } from '../lib/types';
import { formatData, diffDias } from '../lib/format';

type RevisaoEnriched = Revisao & { topico_nome?: string };

export default function Revisoes() {
  const [tab, setTab] = useState<'pendentes' | 'proximas'>('pendentes');
  const [concurso, setConcurso] = useState<Concurso | null>(null);
  const [revs, setRevs] = useState<RevisaoEnriched[]>([]);

  const enriquecer = async (lista: Revisao[]): Promise<RevisaoEnriched[]> => {
    return Promise.all(lista.map(async (r) => {
      const t = await obterTopico(r.topico_id);
      return { ...r, topico_nome: t?.nome };
    }));
  };

  const reload = async () => {
    const c = await obterConcursoAtivo();
    setConcurso(c);
    if (!c) return;
    const lista = tab === 'pendentes' ? await revisoesPendentes(c.id) : await revisoesProximas(c.id, 30);
    setRevs(await enriquecer(lista));
  };
  useEffect(() => { reload(); }, [tab]);

  if (!concurso) {
    return <p className="text-slate-600">Ative um concurso em <Link to="/edital" className="text-brand-600 underline">Edital</Link>.</p>;
  }

  return (
    <div className="max-w-4xl mx-auto">
      <h1 className="text-2xl font-bold mb-1">Revisões espaçadas</h1>
      <p className="text-sm text-slate-500 mb-4">R1 = 1d • R2 = 7d • R3 = 30d. Marcar feita recalcula próximos níveis.</p>

      <div className="flex border-b mb-4">
        <button onClick={() => setTab('pendentes')} className={`px-4 py-2 ${tab === 'pendentes' ? 'border-b-2 border-brand-600 font-semibold' : 'text-slate-500'}`}>
          Pendentes ({tab === 'pendentes' ? revs.length : '...'})
        </button>
        <button onClick={() => setTab('proximas')} className={`px-4 py-2 ${tab === 'proximas' ? 'border-b-2 border-brand-600 font-semibold' : 'text-slate-500'}`}>
          Próximas 30 dias
        </button>
      </div>

      {revs.length === 0 ? (
        <p className="text-slate-500 italic py-6 text-center">Nenhuma revisão {tab === 'pendentes' ? 'pendente. Em dia! 🎉' : 'agendada.'}</p>
      ) : (
        <div className="space-y-2">
          {revs.map((r) => {
            const dias = diffDias(r.data_prevista);
            const atrasada = dias < 0;
            return (
              <div key={r.id} className={`card flex justify-between items-center ${atrasada ? 'border-red-300 bg-red-50' : ''}`}>
                <div>
                  <div className="flex items-center gap-2">
                    <span className="px-2 py-0.5 bg-brand-100 text-brand-800 rounded text-xs font-bold">{r.nivel}</span>
                    <span className="font-medium">{r.topico_nome || `Tópico #${r.topico_id}`}</span>
                  </div>
                  <div className="text-xs text-slate-500 mt-1">
                    Prevista: {formatData(r.data_prevista)}{' '}
                    {atrasada ? <span className="text-red-600 font-semibold">(atrasada {-dias}d)</span> :
                     dias === 0 ? <span className="text-amber-700 font-semibold">(HOJE)</span> :
                     <span>(em {dias}d)</span>}
                  </div>
                </div>
                <div className="flex gap-2">
                  <button onClick={async () => { await marcarRevisaoFeita(r.id); reload(); }} className="btn btn-primary text-xs">✓ Feita</button>
                  <button onClick={async () => { if (confirm('Pular?')) { await marcarRevisaoPulada(r.id); reload(); } }} className="btn btn-secondary text-xs">⊘ Pular</button>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
