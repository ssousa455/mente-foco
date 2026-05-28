import { useEffect, useState } from 'react';
import {
  listarConcursos, criarConcurso, ativarConcurso, atualizarConcurso, deletarConcurso,
  listarMaterias, criarMateria, atualizarMateria, desativarMateria,
  listarTopicos, criarTopico, deletarTopico, marcarTopicoConcluido,
  previewImportarMftxt, importarMftxt, exportarMftxt, templateMftxt,
} from '../hooks/useCommands';
import type { Concurso, Materia, Topico, ImportPreview } from '../lib/types';
import { formatData, dataISO } from '../lib/format';

export default function Edital() {
  const [concursos, setConcursos] = useState<Concurso[]>([]);
  const [selecionado, setSelecionado] = useState<Concurso | null>(null);
  const [materias, setMaterias] = useState<Materia[]>([]);
  const [topicosMap, setTopicosMap] = useState<Record<number, Topico[]>>({});
  const [expandida, setExpandida] = useState<number | null>(null);
  const [showNovo, setShowNovo] = useState(false);
  const [showImport, setShowImport] = useState(false);

  const reload = async () => {
    const cs = await listarConcursos();
    setConcursos(cs);
    if (selecionado) {
      const novo = cs.find((c) => c.id === selecionado.id);
      setSelecionado(novo || cs.find((c) => c.ativo) || null);
    } else {
      setSelecionado(cs.find((c) => c.ativo) || cs[0] || null);
    }
  };
  useEffect(() => { reload(); }, []);

  useEffect(() => {
    if (!selecionado) { setMaterias([]); return; }
    listarMaterias(selecionado.id).then(setMaterias);
  }, [selecionado]);

  const loadTopicos = async (mid: number) => {
    if (topicosMap[mid]) return;
    const ts = await listarTopicos(mid);
    setTopicosMap({ ...topicosMap, [mid]: ts });
  };

  const addMateria = async () => {
    if (!selecionado) return;
    const nome = prompt('Nome da matéria:');
    if (!nome) return;
    const peso = parseFloat(prompt('Peso (ex: 2.0):') || '1');
    const qtd = parseInt(prompt('Quantas questões aparecem no edital?') || '0', 10);
    await criarMateria({ concurso_id: selecionado.id, nome, peso, qtd_questoes_edital: qtd });
    const mats = await listarMaterias(selecionado.id);
    setMaterias(mats);
  };

  const editMateria = async (m: Materia) => {
    const nome = prompt('Nome:', m.nome);
    if (!nome) return;
    const peso = parseFloat(prompt('Peso:', String(m.peso)) || String(m.peso));
    const qtd = parseInt(prompt('Questões:', String(m.qtd_questoes_edital)) || String(m.qtd_questoes_edital), 10);
    await atualizarMateria(m.id, nome, peso, qtd);
    if (selecionado) setMaterias(await listarMaterias(selecionado.id));
  };

  const removeMateria = async (m: Materia) => {
    if (!confirm(`Desativar "${m.nome}"? (dados antigos preservados)`)) return;
    await desativarMateria(m.id);
    if (selecionado) setMaterias(await listarMaterias(selecionado.id));
  };

  const addTopico = async (mid: number) => {
    const nome = prompt('Nome do tópico:');
    if (!nome) return;
    await criarTopico({ materia_id: mid, nome, formato: null, total_paginas: null });
    setTopicosMap({ ...topicosMap, [mid]: await listarTopicos(mid) });
  };

  const removeTopico = async (tid: number, mid: number) => {
    if (!confirm('Deletar tópico?')) return;
    await deletarTopico(tid);
    setTopicosMap({ ...topicosMap, [mid]: await listarTopicos(mid) });
  };

  const toggleTopico = async (t: Topico) => {
    await marcarTopicoConcluido(t.id, !t.concluido);
    setTopicosMap({ ...topicosMap, [t.materia_id]: await listarTopicos(t.materia_id) });
  };

  return (
    <div className="max-w-6xl mx-auto">
      <div className="flex justify-between items-center mb-4">
        <h1 className="text-2xl font-bold">Edital / Concursos</h1>
        <div className="flex gap-2">
          <button onClick={() => setShowImport(true)} className="btn btn-secondary">📥 Importar TXT (IA)</button>
          <button onClick={() => setShowNovo(true)} className="btn btn-primary">+ Novo concurso</button>
        </div>
      </div>

      {concursos.length === 0 && (
        <div className="card text-center py-12">
          <p className="text-slate-600 mb-3">Nenhum concurso cadastrado ainda.</p>
          <button onClick={() => setShowNovo(true)} className="btn btn-primary">+ Cadastrar primeiro</button>
        </div>
      )}

      {concursos.length > 0 && (
        <div className="grid grid-cols-12 gap-4">
          <div className="col-span-12 md:col-span-4">
            <div className="card">
              <h3 className="font-bold mb-2">Seus concursos</h3>
              <div className="space-y-1">
                {concursos.map((c) => (
                  <button
                    key={c.id}
                    onClick={() => setSelecionado(c)}
                    className={`w-full text-left px-3 py-2 rounded text-sm ${selecionado?.id === c.id ? 'bg-brand-100 font-semibold' : 'hover:bg-slate-100'}`}
                  >
                    <div className="flex justify-between items-center">
                      <span>{c.nome}</span>
                      {c.ativo && <span className="text-xs bg-green-100 text-green-800 px-1.5 py-0.5 rounded">ATIVO</span>}
                    </div>
                    <div className="text-xs text-slate-500">Prova: {formatData(c.data_prova)}</div>
                  </button>
                ))}
              </div>
            </div>
          </div>

          <div className="col-span-12 md:col-span-8">
            {selecionado && (
              <div className="card">
                <div className="flex justify-between items-start mb-3">
                  <div>
                    <h2 className="text-lg font-bold">{selecionado.nome}</h2>
                    <p className="text-sm text-slate-500">{selecionado.cargo} • Prova: {formatData(selecionado.data_prova)}</p>
                  </div>
                  <div className="flex gap-1">
                    {!selecionado.ativo && (
                      <button onClick={async () => { await ativarConcurso(selecionado.id); reload(); }} className="btn btn-primary">
                        Ativar
                      </button>
                    )}
                    <button onClick={async () => {
                      const novo = prompt('Novo nome:', selecionado.nome);
                      if (!novo) return;
                      const data = prompt('Data prova (YYYY-MM-DD):', selecionado.data_prova) || selecionado.data_prova;
                      const cargo = prompt('Cargo:', selecionado.cargo || '') || null;
                      await atualizarConcurso(selecionado.id, novo, cargo, data);
                      reload();
                    }} className="btn btn-secondary text-xs">Editar</button>
                    <button onClick={async () => {
                      const txt = await exportarMftxt(selecionado.id);
                      const blob = new Blob([txt], { type: 'text/plain' });
                      const url = URL.createObjectURL(blob);
                      const a = document.createElement('a');
                      a.href = url;
                      a.download = `${selecionado.nome.replace(/\s+/g, '-').toLowerCase()}.mftxt.txt`;
                      a.click();
                      URL.revokeObjectURL(url);
                    }} className="btn btn-secondary text-xs">⤓ Export</button>
                    <button onClick={async () => {
                      if (!confirm(`Deletar TODO o concurso "${selecionado.nome}" e seus dados?\nIsso é irreversível.`)) return;
                      await deletarConcurso(selecionado.id);
                      setSelecionado(null);
                      reload();
                    }} className="btn btn-danger text-xs">🗑</button>
                  </div>
                </div>

                <div className="flex justify-between items-center mb-2">
                  <h3 className="font-semibold text-sm text-slate-600">MATÉRIAS ({materias.length})</h3>
                  <button onClick={addMateria} className="text-xs text-brand-600 hover:underline">+ adicionar matéria</button>
                </div>
                <div className="space-y-1">
                  {materias.map((m) => (
                    <div key={m.id} className="border rounded">
                      <div
                        className="px-3 py-2 cursor-pointer hover:bg-slate-50 flex justify-between items-center"
                        onClick={() => {
                          const next = expandida === m.id ? null : m.id;
                          setExpandida(next);
                          if (next) loadTopicos(m.id);
                        }}
                      >
                        <div>
                          <span className="font-medium">{m.nome}</span>
                          <span className="text-xs text-slate-500 ml-2">peso {m.peso} • {m.qtd_questoes_edital} questões</span>
                        </div>
                        <div className="flex gap-2">
                          <button onClick={(e) => { e.stopPropagation(); editMateria(m); }} className="text-xs text-slate-500 hover:text-brand-600">editar</button>
                          <button onClick={(e) => { e.stopPropagation(); removeMateria(m); }} className="text-xs text-slate-500 hover:text-red-600">remover</button>
                          <span className="text-slate-400">{expandida === m.id ? '▼' : '▶'}</span>
                        </div>
                      </div>
                      {expandida === m.id && (
                        <div className="px-3 py-2 bg-slate-50 border-t">
                          <div className="flex justify-between items-center mb-1">
                            <span className="text-xs font-semibold text-slate-600">TÓPICOS</span>
                            <button onClick={() => addTopico(m.id)} className="text-xs text-brand-600 hover:underline">+ tópico</button>
                          </div>
                          {(topicosMap[m.id] || []).map((t) => (
                            <div key={t.id} className="flex items-center justify-between py-1 text-sm">
                              <label className="flex items-center gap-2 flex-1 cursor-pointer">
                                <input type="checkbox" checked={t.concluido} onChange={() => toggleTopico(t)} />
                                <span className={t.concluido ? 'line-through text-slate-400' : ''}>{t.nome}</span>
                              </label>
                              <button onClick={() => removeTopico(t.id, m.id)} className="text-xs text-slate-400 hover:text-red-600">×</button>
                            </div>
                          ))}
                          {(topicosMap[m.id]?.length ?? 0) === 0 && (
                            <p className="text-xs text-slate-400 italic">Nenhum tópico — adicione um.</p>
                          )}
                        </div>
                      )}
                    </div>
                  ))}
                  {materias.length === 0 && (
                    <p className="text-sm text-slate-500 italic py-3">Nenhuma matéria. Clique em "+ adicionar matéria" ou importe um TXT.</p>
                  )}
                </div>
              </div>
            )}
          </div>
        </div>
      )}

      {showNovo && <ModalNovoConcurso onClose={() => setShowNovo(false)} onCriado={() => { setShowNovo(false); reload(); }} />}
      {showImport && <ModalImportar onClose={() => setShowImport(false)} onImportado={() => { setShowImport(false); reload(); }} />}
    </div>
  );
}

function ModalNovoConcurso({ onClose, onCriado }: { onClose: () => void; onCriado: () => void }) {
  const [nome, setNome] = useState('');
  const [cargo, setCargo] = useState('');
  const [data, setData] = useState('');

  const salvar = async () => {
    if (!nome.trim() || !data) { alert('Preencha nome e data da prova'); return; }
    const id = await criarConcurso({ nome, cargo: cargo || null, data_prova: data });
    await ativarConcurso(id);
    onCriado();
  };

  return (
    <div className="fixed inset-0 bg-black/40 z-50 flex items-center justify-center p-4">
      <div className="bg-white rounded-lg shadow-xl w-full max-w-md p-6">
        <h2 className="text-xl font-bold mb-4">Novo concurso</h2>
        <div className="space-y-3">
          <div>
            <label className="text-sm text-slate-600">Nome *</label>
            <input className="input w-full" value={nome} onChange={(e) => setNome(e.target.value)} placeholder="Ex: Polícia Federal 2026" />
          </div>
          <div>
            <label className="text-sm text-slate-600">Cargo</label>
            <input className="input w-full" value={cargo} onChange={(e) => setCargo(e.target.value)} placeholder="Ex: Agente" />
          </div>
          <div>
            <label className="text-sm text-slate-600">Data da prova *</label>
            <input type="date" className="input w-full" value={data} onChange={(e) => setData(e.target.value)} min={dataISO()} />
          </div>
        </div>
        <div className="flex justify-end gap-2 mt-5">
          <button onClick={onClose} className="btn btn-secondary">Cancelar</button>
          <button onClick={salvar} className="btn btn-primary">Salvar e ativar</button>
        </div>
      </div>
    </div>
  );
}

function ModalImportar({ onClose, onImportado }: { onClose: () => void; onImportado: () => void }) {
  const [conteudo, setConteudo] = useState('');
  const [preview, setPreview] = useState<ImportPreview | null>(null);
  const [erro, setErro] = useState<string | null>(null);

  const carregarTemplate = async () => {
    setConteudo(await templateMftxt());
  };

  const fazerPreview = async () => {
    setErro(null);
    try {
      setPreview(await previewImportarMftxt(conteudo));
    } catch (e: any) {
      setErro(String(e));
      setPreview(null);
    }
  };

  const confirmar = async () => {
    try {
      const id = await importarMftxt(conteudo);
      await ativarConcurso(id);
      onImportado();
    } catch (e: any) {
      setErro(String(e));
    }
  };

  return (
    <div className="fixed inset-0 bg-black/40 z-50 flex items-center justify-center p-4">
      <div className="bg-white rounded-lg shadow-xl w-full max-w-3xl p-6 max-h-[90vh] overflow-y-auto">
        <div className="flex justify-between items-start mb-3">
          <div>
            <h2 className="text-xl font-bold">📥 Importar TXT (alimentado por IA)</h2>
            <p className="text-sm text-slate-500">Cole o texto no formato MFTXT abaixo, faça o preview e confirme.</p>
          </div>
          <button onClick={onClose} className="text-2xl text-slate-400">×</button>
        </div>

        <div className="mb-3 text-xs text-slate-600 bg-blue-50 border border-blue-200 rounded p-3">
          <strong>💡 Dica de produtividade:</strong> Clique em <em>"Ver template"</em>, copie e cole numa IA de pesquisa (ChatGPT/Claude/Genspark/Perplexity) pedindo para preencher com dados reais do concurso desejado. Cole o resultado aqui.
        </div>

        <div className="flex gap-2 mb-2">
          <button onClick={carregarTemplate} className="btn btn-secondary text-xs">📋 Ver template</button>
          <label className="btn btn-secondary text-xs cursor-pointer">
            📁 Carregar arquivo .txt
            <input type="file" accept=".txt,.mftxt" className="hidden" onChange={async (e) => {
              const f = e.target.files?.[0];
              if (!f) return;
              setConteudo(await f.text());
            }} />
          </label>
          <button onClick={fazerPreview} className="btn btn-primary text-xs ml-auto">🔍 Preview</button>
        </div>

        <textarea
          value={conteudo}
          onChange={(e) => setConteudo(e.target.value)}
          className="input w-full h-64 font-mono text-xs"
          placeholder="@CONCURSO: ...&#10;@DATA_PROVA: 2026-XX-XX&#10;&#10;## Matéria | peso=2 | questoes=10&#10;- Tópico 1"
        />

        {erro && <div className="mt-3 bg-red-50 border border-red-200 text-red-700 rounded p-3 text-sm">{erro}</div>}

        {preview && (
          <div className="mt-3 bg-slate-50 rounded p-3 text-sm">
            <h3 className="font-bold mb-2">Preview</h3>
            <p><strong>Concurso:</strong> {preview.concurso_nome}</p>
            {preview.cargo && <p><strong>Cargo:</strong> {preview.cargo}</p>}
            <p><strong>Data prova:</strong> {preview.data_prova || '—'}</p>
            <p><strong>Matérias:</strong> {preview.materias.length}</p>
            <ul className="ml-4 mt-1 list-disc">
              {preview.materias.map((m, i) => (
                <li key={i}>{m.nome} (peso {m.peso}, {m.qtd_questoes_edital} questões, {m.topicos.length} tópicos)</li>
              ))}
            </ul>
            {preview.avisos.length > 0 && (
              <details className="mt-2">
                <summary className="text-amber-700 cursor-pointer">⚠️ {preview.avisos.length} aviso(s)</summary>
                <ul className="ml-4 mt-1 text-xs text-amber-700">
                  {preview.avisos.map((a, i) => <li key={i}>{a}</li>)}
                </ul>
              </details>
            )}
            <button onClick={confirmar} className="btn btn-primary mt-3">✓ Confirmar importação</button>
          </div>
        )}
      </div>
    </div>
  );
}
