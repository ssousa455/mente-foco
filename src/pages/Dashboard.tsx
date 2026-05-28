import { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import { dashboardKpis, materiasStats } from '../hooks/useCommands';
import type { DashboardKpis, MateriaStat } from '../lib/types';
import { formatPercent, formatHoras, formatData } from '../lib/format';
import {
  PieChart, Pie, Cell, BarChart, Bar, XAxis, YAxis, Tooltip, ResponsiveContainer, Legend,
} from 'recharts';

const COLORS = ['#3b82f6', '#22c55e', '#f59e0b', '#a855f7', '#ec4899', '#06b6d4', '#84cc16', '#f97316', '#ef4444', '#8b5cf6'];

export default function Dashboard() {
  const [kpis, setKpis] = useState<DashboardKpis | null>(null);
  const [stats, setStats] = useState<MateriaStat[]>([]);

  useEffect(() => {
    (async () => {
      const k = await dashboardKpis();
      setKpis(k);
      if (k.concurso_ativo) {
        const s = await materiasStats(k.concurso_ativo.id);
        setStats(s);
      }
    })();
  }, []);

  if (!kpis) return <p>Carregando...</p>;
  if (!kpis.concurso_ativo) {
    return (
      <div className="text-center mt-20">
        <p className="text-slate-600 mb-4">Nenhum concurso ativo.</p>
        <Link to="/edital" className="btn btn-primary">+ Cadastrar concurso</Link>
      </div>
    );
  }

  const c = kpis.concurso_ativo;

  const dataPizza = stats.map((s) => ({ name: s.materia.nome, value: s.pontos }));
  const dataBarras = stats.map((s) => ({ name: s.materia.nome, horas: parseFloat(s.horas_estudadas.toFixed(2)) }));

  return (
    <div className="max-w-6xl mx-auto">
      <h1 className="text-2xl font-bold mb-1">{c.nome}</h1>
      <p className="text-slate-500 text-sm mb-6">
        {c.cargo} &nbsp;|&nbsp; Prova: <strong>{formatData(c.data_prova)}</strong>
      </p>

      <div className="grid grid-cols-2 md:grid-cols-4 gap-3 mb-6">
        <KpiCard label="Dias restantes" value={kpis.dias_restantes ?? '-'} accent={kpis.dias_restantes !== null && kpis.dias_restantes < 30 ? 'red' : 'blue'} />
        <KpiCard label="Edital concluído" value={formatPercent(kpis.percentual_edital)} accent="green" />
        <KpiCard label="% Acerto 30d" value={formatPercent(kpis.percentual_acerto_30d)} accent="purple" />
        <KpiCard label="Revisões pendentes" value={kpis.revisoes_pendentes} accent={kpis.revisoes_pendentes > 0 ? 'amber' : 'green'} />
      </div>

      <div className="card mb-6">
        <h2 className="font-bold mb-3">Matérias</h2>
        <div className="overflow-x-auto">
          <table className="w-full text-sm">
            <thead className="text-left text-slate-500 border-b">
              <tr>
                <th className="py-2">Matéria</th>
                <th className="py-2">Peso</th>
                <th className="py-2">Questões</th>
                <th className="py-2">Pontos</th>
                <th className="py-2">Horas</th>
                <th className="py-2">Participação</th>
                <th className="py-2">% Acerto 30d</th>
              </tr>
            </thead>
            <tbody>
              {stats.map((s) => (
                <tr key={s.materia.id} className="border-b last:border-0">
                  <td className="py-2 font-medium">{s.materia.nome}</td>
                  <td className="py-2">{s.materia.peso}</td>
                  <td className="py-2">{s.materia.qtd_questoes_edital}</td>
                  <td className="py-2">{s.pontos.toFixed(1)}</td>
                  <td className="py-2">{formatHoras(s.horas_estudadas)}</td>
                  <td className="py-2">{formatPercent(s.participacao_pct)}</td>
                  <td className="py-2">{s.acerto_30d !== null && s.acerto_30d !== undefined ? formatPercent(s.acerto_30d) : '—'}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <div className="card">
          <h3 className="font-bold mb-2">Importância (peso × questões)</h3>
          <ResponsiveContainer width="100%" height={280}>
            <PieChart>
              <Pie data={dataPizza} dataKey="value" nameKey="name" outerRadius={90} label={false}>
                {dataPizza.map((_, i) => <Cell key={i} fill={COLORS[i % COLORS.length]} />)}
              </Pie>
              <Tooltip />
              <Legend wrapperStyle={{ fontSize: 12 }} />
            </PieChart>
          </ResponsiveContainer>
        </div>

        <div className="card">
          <h3 className="font-bold mb-2">Horas estudadas por matéria</h3>
          <ResponsiveContainer width="100%" height={280}>
            <BarChart data={dataBarras} layout="vertical" margin={{ left: 80 }}>
              <XAxis type="number" />
              <YAxis type="category" dataKey="name" width={120} fontSize={11} />
              <Tooltip />
              <Bar dataKey="horas" fill="#3b82f6" />
            </BarChart>
          </ResponsiveContainer>
        </div>
      </div>
    </div>
  );
}

function KpiCard({ label, value, accent }: { label: string; value: any; accent: string }) {
  const map: Record<string, string> = {
    blue: 'bg-blue-50 border-blue-200 text-blue-800',
    green: 'bg-green-50 border-green-200 text-green-800',
    red: 'bg-red-50 border-red-200 text-red-800',
    amber: 'bg-amber-50 border-amber-200 text-amber-800',
    purple: 'bg-purple-50 border-purple-200 text-purple-800',
  };
  return (
    <div className={`rounded-lg border p-3 ${map[accent] || ''}`}>
      <div className="text-xs uppercase tracking-wider font-semibold opacity-80">{label}</div>
      <div className="text-2xl font-bold mt-1">{value}</div>
    </div>
  );
}
