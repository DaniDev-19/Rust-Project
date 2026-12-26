import { useState } from "react";
import { snippetsApi } from "../api/snippets";
import type { Snippet } from "../types/snippet";

type Props = {
  snippet: Snippet;
  onEdit: (snippet: Snippet) => void;
  onDuplicate: (id: string) => Promise<void>;
  onTogglePinned: (id: string) => Promise<void>;
  onDelete: (id: string) => Promise<void>;
};

export function SnippetCard({
  snippet,
  onEdit,
  onDuplicate,
  onTogglePinned,
  onDelete,
}: Props) {
  const [copyState, setCopyState] = useState<"idle" | "copying" | "copied" | "error">("idle");
  const [copyError, setCopyError] = useState("");

  async function copy() {
    setCopyState("copying");
    setCopyError("");
    try {
      await snippetsApi.copy(snippet.id);
      setCopyState("copied");
      window.setTimeout(() => setCopyState("idle"), 2200);
    } catch (reason) {
      setCopyState("error");
      setCopyError(String(reason));
    }
  }

  return (
    <article className="group rounded-2xl border border-slate-800 bg-slate-900/70 p-4 shadow-lg shadow-black/10 transition hover:border-slate-700">
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            {snippet.pinned && <span title="Fijado" className="text-cyan-400">●</span>}
            <h3 className="truncate font-semibold text-slate-100">{snippet.title}</h3>
          </div>
          {snippet.tag && (
            <span className="mt-2 inline-block rounded-full bg-slate-800 px-2 py-1 text-xs text-slate-300">
              {snippet.tag}
            </span>
          )}
        </div>
        <button
          onClick={() => void copy()}
          disabled={copyState === "copying"}
          aria-label={`Copiar ${snippet.title}`}
          className={`shrink-0 rounded-lg border px-3 py-1.5 text-sm font-medium transition disabled:cursor-wait disabled:opacity-60 ${
            copyState === "copied"
              ? "border-emerald-500/40 bg-emerald-500/10 text-emerald-300"
              : copyState === "error"
                ? "border-red-500/40 bg-red-500/10 text-red-300"
                : "border-cyan-500/30 bg-cyan-500/10 text-cyan-300 hover:bg-cyan-500/20"
          }`}
        >
          {copyState === "copying" ? "Copiando..." : copyState === "copied" ? "Copiado" : "Copiar"}
        </button>
      </div>

      {copyState === "copied" && (
        <p role="status" aria-live="polite" className="mt-2 text-sm text-emerald-300">
          Contenido copiado al portapapeles.
        </p>
      )}
      {copyState === "error" && (
        <p role="alert" className="mt-2 break-words text-sm text-red-300">
          No se pudo copiar. {copyError}
        </p>
      )}

      <pre className="mt-4 max-h-36 overflow-auto whitespace-pre-wrap break-words rounded-xl bg-slate-950 p-3 font-mono text-sm leading-6 text-slate-300">
        {snippet.content}
      </pre>

      <div className="mt-4 flex flex-wrap gap-2 text-xs">
        <button onClick={() => onEdit(snippet)} className="rounded-md px-2 py-1.5 text-slate-400 hover:bg-slate-800 hover:text-slate-200">Editar</button>
        <button onClick={() => void onDuplicate(snippet.id)} className="rounded-md px-2 py-1.5 text-slate-400 hover:bg-slate-800 hover:text-slate-200">Duplicar</button>
        <button onClick={() => void onTogglePinned(snippet.id)} className="rounded-md px-2 py-1.5 text-slate-400 hover:bg-slate-800 hover:text-slate-200">
          {snippet.pinned ? "Desfijar" : "Fijar"}
        </button>
        <button onClick={() => void onDelete(snippet.id)} className="rounded-md px-2 py-1.5 text-slate-400 hover:bg-red-500/10 hover:text-red-300">Eliminar</button>
      </div>
    </article>
  );
}
