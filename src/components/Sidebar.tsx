import { NavLink } from 'react-router-dom';

const links = [
  { to: '/hoje', label: 'Hoje', icon: '▶' },
  { to: '/dashboard', label: 'Dashboard', icon: '📊' },
  { to: '/edital', label: 'Edital', icon: '📋' },
  { to: '/revisoes', label: 'Revisões', icon: '🔁' },
  { to: '/questoes', label: 'Questões', icon: '✏️' },
  { to: '/historico', label: 'Histórico', icon: '📈' },
  { to: '/config', label: 'Configurações', icon: '⚙️' },
];

export default function Sidebar() {
  return (
    <aside className="w-56 bg-slate-900 text-white flex flex-col">
      <div className="p-4 border-b border-slate-700">
        <h1 className="text-lg font-bold">Mente Foco</h1>
        <p className="text-xs text-slate-400">Controle de Estudos</p>
      </div>
      <nav className="flex-1 py-2">
        {links.map((l) => (
          <NavLink
            key={l.to}
            to={l.to}
            className={({ isActive }) =>
              `flex items-center gap-3 px-4 py-2.5 hover:bg-slate-800 transition-colors text-sm ${
                isActive ? 'bg-slate-800 border-l-4 border-brand-500 text-white' : 'text-slate-300'
              }`
            }
          >
            <span className="text-base">{l.icon}</span>
            <span>{l.label}</span>
          </NavLink>
        ))}
      </nav>
      <div className="p-3 text-xs text-slate-500 border-t border-slate-700">
        v1.0.0
      </div>
    </aside>
  );
}
