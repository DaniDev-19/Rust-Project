import { useMemo, useState } from "react";
import { Modal } from "./components/Modal";
import { SnippetCard } from "./components/SnippetCard";
import { SnippetEditor } from "./components/SnippetEditor";
import { UpdateControl } from "./components/UpdateControl";
import { useSnippets } from "./hooks/useSnippets";
import type { Snippet, SnippetInput } from "./types/snippet";
import "./App.css";

function App() {
  const { snippets, loading, error, refresh, create, update, duplicate, togglePinned, remove } =
    useSnippets();
  const [query, setQuery] = useState("");
  const [editorOpen, setEditorOpen] = useState(false);
  const [selected, setSelected] = useState<Snippet | null>(null);

  const filtered = useMemo(() => {
    const needle = query.trim().toLowerCase();
    if (!needle) return snippets;
    return snippets.filter((snippet) =>
      [snippet.title, snippet.content, snippet.tag ?? ""]
        .join("\n")
        .toLowerCase()
        .includes(needle),
    );
  }, [query, snippets]);

  function openCreate() {
    setSelected(null);
    setEditorOpen(true);
  }

  function openEdit(snippet: Snippet) {
    setSelected(snippet);
    setEditorOpen(true);
  }

  async function save(input: SnippetInput) {
    if (selected) await update(selected.id, input);
    else await create(input);
    setEditorOpen(false);
  }

  async function deleteSnippet(id: string) {
    if (!window.confirm("Eliminar este snippet? Esta accion no se puede deshacer.")) return;
    await remove(id);
  }

  return (
    <main className="min-h-screen bg-slate-950 text-slate-100">
      <div className="mx-auto max-w-6xl px-4 py-6 sm:px-6">
        <header className="flex flex-col gap-4 border-b border-slate-800 pb-5 sm:flex-row sm:items-center sm:justify-between">
          <div>
            <div className="flex items-center gap-3">
              <img src="/clipvault.svg" alt="" aria-hidden="true" className="size-12 rounded-xl shadow-lg shadow-cyan-950/40" />
              <div>
                <p className="text-xs font-bold uppercase tracking-[0.24em] text-cyan-400">ClipVault</p>
                <h1 className="mt-1 text-2xl font-bold">Snippets locales</h1>
              </div>
            </div>
          </div>
          <div className="flex flex-col gap-3 sm:flex-row sm:items-start">
            <UpdateControl />
            <button onClick={openCreate} className="rounded-xl bg-cyan-500 px-4 py-2.5 text-sm font-bold text-slate-950 hover:bg-cyan-400">
              + Nuevo snippet
            </button>
          </div>
        </header>

        <input
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder="Buscar por titulo, contenido o etiqueta..."
          aria-label="Buscar snippets"
          className="mt-5 w-full rounded-xl border border-slate-800 bg-slate-900 px-4 py-3 text-slate-100 outline-none transition placeholder:text-slate-500 focus:border-cyan-500 focus:ring-2 focus:ring-cyan-500/20"
        />

        {loading ? (
          <p className="py-16 text-center text-slate-400">Cargando snippets...</p>
        ) : error ? (
          <div className="mt-6 rounded-xl border border-red-500/30 bg-red-500/10 p-4 text-red-300">
            {error}
            <button onClick={() => void refresh()} className="ml-3 underline">Reintentar</button>
          </div>
        ) : filtered.length === 0 ? (
          <div className="py-20 text-center">
            <p className="text-slate-400">{snippets.length ? "No hay coincidencias." : "Aun no tienes snippets."}</p>
            {!snippets.length && (
              <button onClick={openCreate} className="mt-4 rounded-lg border border-slate-700 px-4 py-2 text-sm hover:border-cyan-500">
                Crear el primero
              </button>
            )}
          </div>
        ) : (
          <section className="mt-5 grid gap-4 md:grid-cols-2">
            {filtered.map((snippet) => (
              <SnippetCard
                key={snippet.id}
                snippet={snippet}
                onEdit={openEdit}
                onDuplicate={duplicate}
                onTogglePinned={togglePinned}
                onDelete={deleteSnippet}
              />
            ))}
          </section>
        )}
      </div>

      <Modal open={editorOpen} onClose={() => setEditorOpen(false)}>
        <SnippetEditor snippet={selected} onSave={save} onCancel={() => setEditorOpen(false)} />
      </Modal>
    </main>
  );
}

export default App;
