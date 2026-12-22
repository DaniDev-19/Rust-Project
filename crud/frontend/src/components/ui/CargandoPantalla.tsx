import { Loader2 } from "lucide-react";
import { cn } from "@/utils/cn";

interface CargandoPantallaProps {
  mensaje?: string;
  completa?: boolean;
}

export function CargandoPantalla({
  mensaje = "Cargando…",
  completa = true,
}: CargandoPantallaProps) {
  return (
    <div
      role="status"
      className={cn(
        "flex flex-col items-center justify-center gap-3 text-slate-500",
        completa ? "min-h-screen" : "min-h-[40vh]",
      )}
    >
      <Loader2 className="size-6 animate-spin text-blue-600" aria-hidden="true" />
      <p className="text-sm">{mensaje}</p>
    </div>
  );
}
