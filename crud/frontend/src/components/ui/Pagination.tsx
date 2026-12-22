import { ChevronLeft, ChevronRight } from "lucide-react";
import { Button } from "@/components/ui/Button";

interface PaginationProps {
  pagina: number;
  hayAnterior: boolean;
  haySiguiente: boolean;
  onAnterior: () => void;
  onSiguiente: () => void;
}

export function Pagination({
  pagina,
  hayAnterior,
  haySiguiente,
  onAnterior,
  onSiguiente,
}: PaginationProps) {
  return (
    <nav
      aria-label="Paginación"
      className="flex items-center justify-between gap-4 pt-4"
    >
      <p className="text-sm text-slate-500">
        Página <span className="font-medium text-slate-700">{pagina}</span>
      </p>
      <div className="flex items-center gap-2">
        <Button
          variante="secundario"
          tamano="sm"
          onClick={onAnterior}
          disabled={!hayAnterior}
        >
          <ChevronLeft className="size-4" aria-hidden="true" />
          Anterior
        </Button>
        <Button
          variante="secundario"
          tamano="sm"
          onClick={onSiguiente}
          disabled={!haySiguiente}
        >
          Siguiente
          <ChevronRight className="size-4" aria-hidden="true" />
        </Button>
      </div>
    </nav>
  );
}
