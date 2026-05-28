import { Routes, Route, Navigate } from 'react-router-dom';
import Sidebar from './components/Sidebar';
import Hoje from './pages/Hoje';
import Dashboard from './pages/Dashboard';
import Edital from './pages/Edital';
import Revisoes from './pages/Revisoes';
import Questoes from './pages/Questoes';
import Historico from './pages/Historico';
import Configuracoes from './pages/Configuracoes';

export default function App() {
  return (
    <div className="flex h-screen w-screen overflow-hidden">
      <Sidebar />
      <main className="flex-1 overflow-y-auto p-6">
        <Routes>
          <Route path="/" element={<Navigate to="/hoje" replace />} />
          <Route path="/hoje" element={<Hoje />} />
          <Route path="/dashboard" element={<Dashboard />} />
          <Route path="/edital" element={<Edital />} />
          <Route path="/revisoes" element={<Revisoes />} />
          <Route path="/questoes" element={<Questoes />} />
          <Route path="/historico" element={<Historico />} />
          <Route path="/config" element={<Configuracoes />} />
        </Routes>
      </main>
    </div>
  );
}
