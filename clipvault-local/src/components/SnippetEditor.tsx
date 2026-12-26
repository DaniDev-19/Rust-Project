import { useEffect, useState, type FormEvent } from "react";
import type { Snippet, SnippetInput } from "../types/snippet";

type Props = {
  snippet?: Snippet | null;
  onSave: (input: SnippetInput) => Promise<void>;
  onCancel: () => void;
};

export function SnippetEditor({ snippet, onSave, onCancel }: Props) {
  const [title, setTitle] = useState("");
  const [content, setContent] = useState("");
  const [tag, setTag] = useState("");
  const [pinned, setPinned] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState("");

  useEffect(() => {
    setTitle(snippet?.title ?? "");
    setContent(snippet?.content ?? "");
    setTag(snippet?.tag ?? "");
    setPinned(snippet?.pinned ?? false);
  }, [snippet]);

  async function submit(event: FormEvent) {
    event.preventDefault();
    setSaving(true);
    setError("");
    try {
      await onSave({
        title,
        content,
        tag: tag.trim() || null,
        pinned,
      });
    } catch (reason) {
      setError(String(reason));
    } finally {
      setSaving(false);
    }
  }

  return (
    <form onSubmit={submit} className="space-y-5">
      <div>
        <h2 className="text-lg font-semibold text-slate-100">
          {snippet ? "Editar snippet" : "Nuevo snippet"}
        </h2>
        <p className="mt-1 text-sm text-slate-400">
          {snippet ? "Modifica la informacion guardada." : "Guarda texto para usarlo rapidamente."}
        </p>
      </div>

      <label className="block">
        <span className="mb-2 block text-sm font-medium text-slate-300">Titulo</span>
        <input
          value={title}
          onChange={(event) => setTitle(event.target.value)}
          maxLength={100}
          required
          className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2.5 text-slate-100 outline-none transition focus:border-cyan-500 focus:ring-2 focus:ring-cyan-500/20"
        />
      </label>

      <label className="block">
        <span className="mb-2 block text-sm font-medium text-slate-300">Contenido</span>
        <textarea
          value={content}
          onChange={(event) => setContent(event.target.value)}
          maxLength={50000}
          required
          rows={8}
          className="w-full resize-y rounded-xl border border-slate-700 bg-slate-950 px-3 py-2.5 font-mono text-sm text-slate-100 outline-none transition focus:border-cyan-500 focus:ring-2 focus:ring-cyan-500/20"
        />
      </label>

      <div className="grid gap-4 sm:grid-cols-2">
        <label className="block">
          <span className="mb-2 block text-sm font-medium text-slate-300">Etiqueta</span>
          <input
            value={tag}
            onChange={(event) => setTag(event.target.value)}
            maxLength={30}
            placeholder="rust, comandos..."
            className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2.5 text-slate-100 outline-none transition focus:border-cyan-500"
          />
        </label>

        <label className="flex items-end pb-2">
          <input
            type="checkbox"
            checked={pinned}
            onChange={(event) => setPinned(event.target.checked)}
            className="mr-3 size-4 accent-cyan-500"
          />
          <span className="text-sm font-medium text-slate-300">Mantener fijado</span>
        </label>
      </div>

      {error && (
        <p role="alert" className="rounded-lg border border-red-500/30 bg-red-500/10 px-3 py-2 text-sm text-red-300">
          {error}
        </p>
      )}

      <div className="flex justify-end gap-3 border-t border-slate-800 pt-5">
        <button type="button" onClick={onCancel} className="rounded-lg px-4 py-2 text-sm text-slate-300 hover:bg-slate-800">
          Cancelar
        </button>
        <button disabled={saving} type="submit" className="rounded-lg bg-cyan-500 px-4 py-2 text-sm font-semibold text-slate-950 hover:bg-cyan-400 disabled:opacity-50">
          {saving ? "Guardando..." : "Guardar"}
        </button>
      </div>
    </form>
  );
}
