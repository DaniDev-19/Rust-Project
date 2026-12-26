import { useUpdater } from "../hooks/useUpdater";

export function UpdateControl() {
  const {
    phase,
    version,
    notes,
    progress,
    error,
    checkForUpdates,
    installUpdate,
  } = useUpdater();

  const busy = phase === "checking" || phase === "installing";

  return (
    <section className="flex flex-col items-start gap-2 sm:items-end" aria-label="Actualizaciones">
      <button
        type="button"
        onClick={() => void checkForUpdates()}
        disabled={busy}
        className="rounded-xl border border-slate-700 px-4 py-2.5 text-sm font-semibold text-slate-200 transition hover:border-cyan-500 hover:text-cyan-300 disabled:cursor-wait disabled:opacity-60"
      >
        {phase === "checking" ? "Buscando..." : "Buscar actualizaciones"}
      </button>

      {phase === "checking" && (
        <p role="status" className="text-xs text-slate-400">
          Comprobando si hay una nueva versión...
        </p>
      )}
      {phase === "up-to-date" && (
        <p role="status" className="text-xs text-emerald-300">
          Ya tienes la versión más reciente.
        </p>
      )}
      {phase === "unsupported" && (
        <p role="status" className="max-w-sm text-right text-xs text-amber-300">
          La actualización automática requiere ejecutar la versión AppImage de Linux. Los paquetes .deb se actualizan manualmente.
        </p>
      )}
      {phase === "available" && version && (
        <div className="max-w-sm rounded-xl border border-cyan-500/30 bg-cyan-500/10 p-3 text-left">
          <p className="text-sm font-semibold text-cyan-200">
            Nueva versión disponible: {version}
          </p>
          {notes && <p className="mt-1 text-xs text-slate-300">{notes}</p>}
          <button
            type="button"
            onClick={() => void installUpdate()}
            className="mt-3 rounded-lg bg-cyan-500 px-3 py-2 text-sm font-bold text-slate-950 hover:bg-cyan-400"
          >
            Descargar, instalar y reiniciar
          </button>
        </div>
      )}
      {phase === "installing" && (
        <div role="status" aria-live="polite" className="w-full max-w-sm text-xs text-cyan-200">
          <p>{progress === null ? "Descargando actualización..." : `Descargando: ${progress}%`}</p>
          <progress
            value={progress ?? undefined}
            max={100}
            className="mt-2 h-2 w-full accent-cyan-400"
          />
          <p className="mt-1 text-slate-400">No cierres ClipVault durante la instalación.</p>
        </div>
      )}
      {phase === "error" && (
        <p role="alert" className="max-w-sm text-right text-xs text-red-300">
          No se pudo actualizar: {error}
        </p>
      )}
    </section>
  );
}
