import { useEffect, useState, useRef } from 'react';
import { formatDuracao } from '../lib/format';

interface Props {
  duracaoPlanejadaSeg: number;
  onConcluir: (segundosReais: number) => void;
  onPausar?: () => void;
}

/**
 * Cronômetro robusto: usa timestamps (Date.now), não contadores.
 * Sobrevive a sleep/hibernate porque mede pelo relógio real.
 */
export default function Cronometro({ duracaoPlanejadaSeg, onConcluir, onPausar }: Props) {
  const [decorrido, setDecorrido] = useState(0);
  const [pausado, setPausado] = useState(false);
  const inicioRef = useRef<number>(Date.now());
  const acumuladoRef = useRef<number>(0);
  const tickRef = useRef<number | undefined>(undefined);

  useEffect(() => {
    if (pausado) return;
    tickRef.current = window.setInterval(() => {
      const seg = Math.floor((Date.now() - inicioRef.current) / 1000) + acumuladoRef.current;
      setDecorrido(seg);
    }, 500);
    return () => {
      if (tickRef.current) window.clearInterval(tickRef.current);
    };
  }, [pausado]);

  const togglePausa = () => {
    if (!pausado) {
      acumuladoRef.current += Math.floor((Date.now() - inicioRef.current) / 1000);
      setPausado(true);
      onPausar?.();
    } else {
      inicioRef.current = Date.now();
      setPausado(false);
    }
  };

  const concluir = () => {
    const total = pausado
      ? acumuladoRef.current
      : acumuladoRef.current + Math.floor((Date.now() - inicioRef.current) / 1000);
    onConcluir(total);
  };

  const pct = Math.min(100, (decorrido / duracaoPlanejadaSeg) * 100);
  const passou = decorrido >= duracaoPlanejadaSeg;

  return (
    <div className="bg-white rounded-lg border-2 border-brand-600 p-5 shadow">
      <div className="flex items-center justify-between mb-3">
        <div>
          <div className="text-2xl font-bold text-slate-800">
            {formatDuracao(decorrido)}
            <span className="text-base font-normal text-slate-500">
              {' '}/ {formatDuracao(duracaoPlanejadaSeg)}
            </span>
          </div>
          {passou && <span className="text-xs text-green-600 font-semibold">✓ tempo planejado atingido</span>}
          {pausado && <span className="text-xs text-amber-600 font-semibold">⏸ PAUSADO</span>}
        </div>
        <div className="flex gap-2">
          <button className="btn btn-secondary" onClick={togglePausa}>
            {pausado ? '▶ Retomar' : '⏸ Pausar'}
          </button>
          <button className="btn btn-primary" onClick={concluir}>
            ✓ Concluir bloco
          </button>
        </div>
      </div>
      <div className="h-3 bg-slate-200 rounded overflow-hidden">
        <div
          className={`h-full transition-all ${passou ? 'bg-green-500' : 'bg-brand-500'}`}
          style={{ width: `${pct}%` }}
        />
      </div>
    </div>
  );
}
