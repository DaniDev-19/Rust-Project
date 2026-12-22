import { ArrowLeft, Home, RefreshCw } from "lucide-react";
import { Button } from "@/components/ui/Button";
import { ICONOS_ERROR } from "@/components/errores/iconos";
import { cn } from "@/utils/cn";
import {
  descripcionDeStatus,
  describirError,
  type DescripcionError,
} from "@/utils/errores";

interface PaginaErrorProps {
  error?: unknown;
  status?: number;
  onReintentar?: () => void;
  pantallaCompleta?: boolean;
}

/**
 * Pantalla de error reutilizable para 400, 403, 404, 408, 429, 500, 503...
 * El aspecto y el texto salen del catálogo central de `utils/errores.ts`.
 */
export function PaginaError({
  error,
  status = 500,
  onReintentar,
  pantallaCompleta = false,
}: PaginaErrorProps) {
  const descripcion: DescripcionError =
    error !== undefined ? describirError(error) : descripcionDeStatus(status);
  const Icono = ICONOS_ERROR[descripcion.tipo];

  const texto =
    descripcion.status === 429 && descripcion.retryAfter !== undefined
      ? `${descripcion.descripcion} Puedes reintentar en ${descripcion.retryAfter} segundos.`
      : descripcion.descripcion;

  return (
    <section
      className={cn(
        "flex items-center justify-center px-4 py-12",
        pantallaCompleta ? "min-h-screen" : "min-h-[55vh]",
      )}
    >
      <div className="w-full max-w-md text-center">
        <div className="mx-auto flex size-14 items-center justify-center rounded-2xl bg-slate-100 text-slate-600 ring-1 ring-slate-200">
          <Icono className="size-7" aria-hidden="true" />
        </div>
        <p className="mt-5 text-sm font-semibold uppercase tracking-wider text-blue-600">
          Error {descripcion.status}
        </p>
        <h1 className="mt-1 text-2xl font-semibold tracking-tight text-slate-900">
          {descripcion.titulo}
        </h1>
        <p className="mt-2 text-sm leading-relaxed text-slate-500">{texto}</p>
        {descripcion.codigo && (
          <p className="mt-3 inline-block rounded-md bg-slate-100 px-2 py-1 font-mono text-xs text-slate-500">
            Código: {descripcion.codigo}
          </p>
        )}
        <div className="mt-6 flex flex-wrap items-center justify-center gap-2">
          {onReintentar && (
            <Button onClick={onReintentar}>
              <RefreshCw className="size-4" aria-hidden="true" />
              Reintentar
            </Button>
          )}
          <Button
            variante={onReintentar ? "secundario" : "primario"}
            onClick={() => window.history.back()}
          >
            <ArrowLeft className="size-4" aria-hidden="true" />
            Volver
          </Button>
          <a
            href="/"
            className="inline-flex h-10 items-center justify-center gap-2 rounded-lg px-4 text-sm font-medium text-slate-600 transition-colors hover:bg-slate-100 hover:text-slate-900 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-blue-500/40 focus-visible:ring-offset-2"
          >
            <Home className="size-4" aria-hidden="true" />
            Ir al inicio
          </a>
        </div>
      </div>
    </section>
  );
}
