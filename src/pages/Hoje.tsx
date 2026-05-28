import { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import Cronometro from '../components/Cronometro';
import ModalQuestoes from '../components/ModalQuestoes';
import {
  cicloHoje, regenerarCicloHoje, obterConcursoAtivo, listarMaterias,
  iniciarSessao, finalizarSessao, registrarEstudoInicial, segundosEstudadosHoje,
  marcarBlocoPulado, marcarRevisaoFeita, configObter,
} from '../hooks/useCommands';
import type { BlocoCicloDetalhado, Concurso } from '../lib/types';
import { formatDuracao, formatHoras } from '../lib/format';

export default function Hoje() {
  const [blocos, setBlocos] = useState<BlocoCicloDetalhado[]>([]);
  const [concurso, setConcurso] = useState<Concurso | null>(null);
  const [temMaterias, setTemMaterias] = useState(true);
  const [sessaoAtual, setSessaoAtual] = useState<{ id: number; bloco: BlocoCicloDetalhado } | null>(null);
  const [showQuestoes, setShowQuestoes] = useState(false);
  const [segHoje, setSegHoje] = useState(0);
  const [metaSeg, setMetaSeg] = useState(240 * 60);

  const reload = async () => {
    const c = await obterConcursoAtivo();
    setConcurso(c);
    if (c) {
      const mats = await listarMaterias(c.id);
      setTemMaterias(mats.length > 0);
    }
    const b = await cicloHoje();
    setBlocos(b);
    setSegHoje(await segundosEstudadosHoje());
    const m = await configObter('meta_diaria_minutos');
    setMetaSeg((parseInt(m || '240', 10)) * 60);
  };

  useEffect(() => { reload(); }, []);

  const iniciar = async (bloco: BlocoCicloDetalhado) => {
    const id = await iniciarSessao(bloco.ciclo.topico_id, bloco.ciclo.id);
    setSessaoAtual({ id, bloco });
  };

  const concluirSessao = async (segundosReais: number) => {
    if (!sessaoAtual) return;
    const { id, bloco } = sessaoAtual;
    await finalizarSessao(id, segundosReais, null, bloco.ciclo.id);

    // Se é novo estudo, cria revisões R1/R2/R3
    if (bloco.ciclo.origem === 'novo_estudo') {
      await registrarEstudoInicial(bloco.ciclo.topico_id);
    }
    // Se é revisão, marca a revisão como feita
    if (bloco.ciclo.origem === 'revisao' && bloco.revisao_id) {
      await marcarRevisaoFeita(bloco.revisao_id);
    }

    setSessaoAtual(null);
    if (confirm('Bloco concluído!\n\nResolveu questões agora? Clique OK para registrar.')) {
      setShowQuestoes(true);
    } else {
      reload();
    }
  };

  const pular = async (bloco: BlocoCicloDetalhado) => {
    await marcarBlocoPulado(bloco.ciclo.id);
    reload();
  };

  const regerar = async () => {
    const novo = await regenerarCicloHoje();
    setBlocos(novo);
  };

  if (!concurso) {
    return (
      <div className="max-w-2xl mx-auto mt-20 text-center">
        <h1 className="text-2xl font-bold mb-2">Bem-vindo ao Mente Foco</h1>
        <p className="text-slate-600 mb-6">Você ainda não tem nenhum concurso cadastrado.</p>
        <Link to="/edital" className="btn btn-primary text-base px-6 py-3">
          + Cadastrar primeiro concurso
        </Link>
      </div>
    );
  }

  if (!temMaterias) {
    return (
      <div className="max-w-2xl mx-auto mt-20 text-center">
        <h1 className="text-2xl font-bold mb-2">{concurso.nome}</h1>
        <p className="text-slate-600 mb-6">Adicione matérias ao edital antes de começar.</p>
        <Link to="/edital" className="btn btn-primary text-base px-6 py-3">
          → Ir para Edital
        </Link>
      </div>
    );
  }

  const pendentes = blocos.filter((b) => b.ciclo.status === 'pendente');
  const concluidosHoje = blocos.filter((b) => b.ciclo.status === 'concluido').length;

  return (
    <div className="max-w-4xl mx-auto">
      <div className="flex justify-between items-start mb-6">
        <div>
          <h1 className="text-2xl font-bold">Hoje</h1>
          <p className="text-slate-500 text-sm">
            {concurso.nome}{concurso.cargo ? ` — ${concurso.cargo}` : ''}
          </p>
        </div>
        <button onClick={regerar} className="btn btn-secondary">↻ Regerar ciclo</button>
      </div>

      {sessaoAtual ? (
        <div className="mb-6">
          <div className="mb-2">
            <span className="text-xs uppercase tracking-wider text-brand-700 font-semibold">▶ AGORA</span>
            <h2 className="text-lg font-bold">{sessaoAtual.bloco.materia_nome} — {sessaoAtual.bloco.topico_nome}</h2>
          </div>
          <Cronometro
            duracaoPlanejadaSeg={sessaoAtual.bloco.ciclo.duracao_planejada}
            onConcluir={concluirSessao}
          />
        </div>
      ) : pendentes.length > 0 ? (
        <div className="card mb-6 bg-brand-50 border-brand-200">
          <div className="flex justify-between items-center">
            <div>
              <span className="text-xs uppercase tracking-wider text-brand-700 font-semibold">▶ PRÓXIMO BLOCO</span>
              <h2 className="text-xl font-bold mt-1">
                {pendentes[0].materia_nome} — {pendentes[0].topico_nome}
              </h2>
              <p className="text-sm text-slate-600">
                {formatDuracao(pendentes[0].ciclo.duracao_planejada)}
                {pendentes[0].ciclo.origem === 'revisao' && pendentes[0].revisao_nivel && (
                  <span className="ml-2 px-2 py-0.5 bg-amber-200 text-amber-900 rounded text-xs font-semibold">
                    {pendentes[0].revisao_nivel}
                    {pendentes[0].atraso_dias && pendentes[0].atraso_dias > 0
                      ? ` (atrasada ${pendentes[0].atraso_dias}d)`
                      : ''}
                  </span>
                )}
              </p>
            </div>
            <button onClick={() => iniciar(pendentes[0])} className="btn btn-primary px-6 py-3 text-base">
              ▶ Iniciar
            </button>
          </div>
        </div>
      ) : (
        <div className="card mb-6 bg-green-50 border-green-200 text-center py-8">
          <div className="text-3xl mb-2">🎉</div>
          <h2 className="font-bold text-green-800">Ciclo do dia concluído!</h2>
          <p className="text-sm text-slate-600 mt-1">Você completou {concluidosHoje} blocos hoje.</p>
        </div>
      )}

      <div className="card">
        <h3 className="font-bold mb-3">📋 Próximos do dia</h3>
        {blocos.length === 0 ? (
          <p className="text-sm text-slate-500">Nenhum bloco gerado. Clique em "Regerar ciclo".</p>
        ) : (
          <div className="space-y-1.5">
            {blocos.map((b, idx) => (
              <div
                key={b.ciclo.id}
                className={`flex items-center justify-between px-3 py-2 rounded text-sm ${
                  b.ciclo.status === 'concluido' ? 'bg-green-50 text-slate-500 line-through' :
                  b.ciclo.status === 'pulado' ? 'bg-slate-100 text-slate-400 line-through' :
                  idx === 0 && !sessaoAtual ? 'bg-brand-50 font-semibold' :
                  'hover:bg-slate-50'
                }`}
              >
                <div className="flex items-center gap-2 flex-1">
                  <span className="text-xs">
                    {b.ciclo.status === 'concluido' ? '✓' :
                     b.ciclo.status === 'pulado' ? '⊘' :
                     b.ciclo.origem === 'revisao' ? '🔁' : '▢'}
                  </span>
                  <span>{b.materia_nome} — {b.topico_nome}</span>
                  {b.revisao_nivel && (
                    <span className="text-xs px-1.5 py-0.5 bg-amber-100 text-amber-800 rounded">
                      {b.revisao_nivel}
                      {b.atraso_dias && b.atraso_dias > 0 ? ` (${b.atraso_dias}d)` : ''}
                    </span>
                  )}
                </div>
                <div className="flex items-center gap-3">
                  <span className="text-slate-500">{formatDuracao(b.ciclo.duracao_planejada)}</span>
                  {b.ciclo.status === 'pendente' && idx !== 0 && (
                    <button onClick={() => pular(b)} className="text-xs text-slate-400 hover:text-red-600">
                      pular
                    </button>
                  )}
                </div>
              </div>
            ))}
          </div>
        )}
        <div className="mt-3 pt-3 border-t text-sm text-slate-600 flex justify-between">
          <span>✓ Estudado hoje: <strong>{formatHoras(segHoje / 3600)}</strong></span>
          <span>Meta diária: {formatHoras(metaSeg / 3600)}</span>
        </div>
      </div>

      {showQuestoes && (
        <ModalQuestoes
          concursoId={concurso.id}
          onClose={() => { setShowQuestoes(false); reload(); }}
          onSalvo={() => { setShowQuestoes(false); reload(); }}
        />
      )}
    </div>
  );
}
