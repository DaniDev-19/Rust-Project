import type { ReactNode } from "react";

interface FieldProps {
  id: string;
  etiqueta: string;
  error?: string;
  ayuda?: string;
  contador?: string;
  children: ReactNode;
}

/** Etiqueta + control + mensaje de error/ayuda con ids accesibles. */
export function Field({
  id,
  etiqueta,
  error,
  ayuda,
  contador,
  children,
}: FieldProps) {
  return (
    <div className="space-y-1.5">
      <div className="flex items-baseline justify-between gap-2">
        <label
          htmlFor={id}
          className="text-sm font-medium text-slate-700"
        >
          {etiqueta}
        </label>
        {contador && (
          <span className="text-xs tabular-nums text-slate-400">{contador}</span>
        )}
      </div>
      {children}
      {error ? (
        <p
          id={`${id}-error`}
          role="alert"
          className="text-xs font-medium text-red-600"
        >
          {error}
        </p>
      ) : ayuda ? (
        <p id={`${id}-ayuda`} className="text-xs text-slate-500">
          {ayuda}
        </p>
      ) : null}
    </div>
  );
}
