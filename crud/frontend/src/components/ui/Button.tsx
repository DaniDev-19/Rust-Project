import type { ComponentPropsWithRef } from "react";
import { Loader2 } from "lucide-react";
import { cn } from "@/utils/cn";

type Variante = "primario" | "secundario" | "fantasma" | "peligro";
type Tamano = "sm" | "md" | "icono" | "iconoSm";

interface ButtonProps extends ComponentPropsWithRef<"button"> {
  variante?: Variante;
  tamano?: Tamano;
  cargando?: boolean;
}

const BASE =
  "inline-flex shrink-0 items-center justify-center gap-2 rounded-lg font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-blue-500/40 focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-60";

const VARIANTES: Record<Variante, string> = {
  primario: "bg-blue-600 text-white shadow-xs hover:bg-blue-700",
  secundario:
    "border border-slate-300 bg-white text-slate-700 shadow-xs hover:bg-slate-50 hover:text-slate-900",
  fantasma: "text-slate-600 hover:bg-slate-100 hover:text-slate-900",
  peligro: "bg-red-600 text-white shadow-xs hover:bg-red-700",
};

const TAMANOS: Record<Tamano, string> = {
  sm: "h-8 px-3 text-sm",
  md: "h-10 px-4 text-sm",
  icono: "size-9",
  iconoSm: "size-8",
};

export function Button({
  variante = "primario",
  tamano = "md",
  cargando = false,
  className,
  children,
  disabled,
  type = "button",
  ...props
}: ButtonProps) {
  return (
    <button
      type={type}
      className={cn(BASE, VARIANTES[variante], TAMANOS[tamano], className)}
      disabled={disabled || cargando}
      {...props}
    >
      {cargando && <Loader2 className="size-4 animate-spin" aria-hidden="true" />}
      {children}
    </button>
  );
}
