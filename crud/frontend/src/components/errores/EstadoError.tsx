import { RefreshCw } from "lucide-react";
import { Button } from "@/components/ui/Button";
import { ICONOS_ERROR } from "@/components/errores/iconos";
import { describirError } from "@/utils/errores";

interface EstadoErrorProps {
  error: unknown;
  onReintentar?: () => void;
}

/** Versión compacta del error para mostrarla dentro de una página o listado. */
export function EstadoError({ error, onReintentar }: EstadoErrorProps) {
  const descripcion = describirError(error);
  const Icono = ICONOS_ERROR[descripcion.tipo];

  const texto =
    descripcion.status === 429 && descripcion.retryAfter !== undefined
      ? `${descripcion.descripcion} Reintenta en ${descripcion.retryAfter} segundos.`
      : descripcion.descripcion;

  return (
    <div
      role="alert"
      className="flex flex-col items-center gap-3 rounded-xl border border-slate-200 bg-white px-6 py-10 text-center"
    >
      <div className="flex size-11 items-center justify-center rounded-xl bg-slate-100 text-slate-500">
        <Icono className="size-5" aria-hidden="true" />
      </div>
      <p className="text-xs font-semibold uppercase tracking-wider text-slate-400">
        Error {descripcion.status}
      </p>
      <h2 className="text-base font-semibold text-slate-900">
        {descripcion.titulo}
      </h2>
      <p className="max-w-sm text-sm text-slate-500">{texto}</p>
      {onReintentar && (
        <Button variante="secundario" tamano="sm" onClick={onReintentar}>
          <RefreshCw className="size-4" aria-hidden="true" />
          Reintentar
        </Button>
      )}
    </div>
  );
}
