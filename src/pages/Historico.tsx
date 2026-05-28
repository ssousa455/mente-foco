import { useEffect, useState } from 'react';
import { horasPorDia, sessoesRecentes, obterTopico } from '../hooks/useCommands';
import { BarChart, Bar, XAxis, YAxis, Tooltip, ResponsiveContainer, CartesianGrid } from 'recharts';
import { formatData, formatHoras } from '../lib/format';
import type { Sessao } from '../lib/types';

export default function Historico() {
  const [periodo, setPeriodo] = useState(30);
  const [dados, setDados] = useState<{ dia: string; horas: number }[]>([]);
  const [sessoes, setSessoes] = useState<(Sessao & { topico_nome?: string })[]>([]);

  useEffect(() => {
    horasPorDia(periodo).then((arr) => setDados(arr.map(([d, h]) => ({ dia: d, horas: parseFloat(h.toFixed(2)) }))));
  }, [periodo]);

  useEffect(() => {
    (async () => {
      const ss = await sessoesRecentes(50);
      const enr = await Promise.all(ss.map(async (s) => {
        const t = await obterTopico(s.topico_id);
        return { ...s, topico_nome: t?.nome };
      }));
      setSessoes(enr);
    })();
  }, []);

  return (
    <div className="max-w-5xl mx-auto">
      <h1 className="text-2xl font-bold mb-4">Histórico</h1>

      <div className="card mb-4">
        <div className="flex justify-between items-center mb-3">
          <h3 className="font-bold">Horas estudadas por dia</h3>
          <div className="flex gap-1">
            {[7, 30, 90].map((d) => (
              <button key={d} onClick={() => setPeriodo(d)} className={`btn text-xs ${periodo === d ? 'btn-primary' : 'btn-secondary'}`}>
                {d}d
              </button>
            ))}
          </div>
        </div>
        <ResponsiveContainer width="100%" height={260}>
          <BarChart data={dados}>
            <CartesianGrid strokeDasharray="3 3" />
            <XAxis dataKey="dia" fontSize={10} />
            <YAxis fontSize={11} />
            <Tooltip />
            <Bar dataKey="horas" fill="#3b82f6" />
          </BarChart>
        </ResponsiveContainer>
      </div>

      <div className="card">
        <h3 className="font-bold mb-2">Últimas sessões</h3>
        <table className="w-full text-sm">
          <thead className="text-left text-slate-500 border-b">
            <tr>
              <th className="py-2">Início</th>
              <th className="py-2">Tópico</th>
              <th className="py-2 text-right">Duração</th>
            </tr>
          </thead>
          <tbody>
            {sessoes.map((s) => (
              <tr key={s.id} className="border-b last:border-0">
                <td className="py-1.5">{formatData(s.inicio.substring(0, 10))} {s.inicio.substring(11, 16)}</td>
                <td className="py-1.5">{s.topico_nome || `#${s.topico_id}`}</td>
                <td className="py-1.5 text-right">{formatHoras(s.duracao_segundos / 3600)}</td>
              </tr>
            ))}
            {sessoes.length === 0 && <tr><td colSpan={3} className="py-4 text-center text-slate-500 italic">Sem sessões ainda</td></tr>}
          </tbody>
        </table>
      </div>
    </div>
  );
}
