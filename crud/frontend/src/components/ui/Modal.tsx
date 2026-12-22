import { useEffect, useId, useRef, type ReactNode } from "react";
import { X } from "lucide-react";
import { Button } from "@/components/ui/Button";
import { cn } from "@/utils/cn";

interface ModalProps {
  abierto: boolean;
  onCerrar: () => void;
  titulo: string;
  descripcion?: string;
  children: ReactNode;
  tamano?: "sm" | "md" | "lg";
}

const TAMANOS = {
  sm: "max-w-sm",
  md: "max-w-lg",
  lg: "max-w-2xl",
} as const;

/**
 * Modal accesible basado en <dialog> nativo: focus trap, Escape y fondo
 * inerte gestionados por el navegador.
 */
export function Modal({
  abierto,
  onCerrar,
  titulo,
  descripcion,
  children,
  tamano = "md",
}: ModalProps) {
  const dialogoRef = useRef<HTMLDialogElement>(null);
  const tituloId = useId();
  const descripcionId = useId();

  useEffect(() => {
    const dialogo = dialogoRef.current;
    if (!dialogo) return;

    if (abierto) {
      if (!dialogo.open) dialogo.showModal();
    } else if (dialogo.open) {
      dialogo.close();
    }
  }, [abierto]);

  return (
    <dialog
      ref={dialogoRef}
      aria-labelledby={tituloId}
      aria-describedby={descripcion ? descripcionId : undefined}
      onCancel={(evento) => {
        evento.preventDefault();
        onCerrar();
      }}
      onClick={(evento) => {
        if (evento.target === dialogoRef.current) onCerrar();
      }}
      className={cn(
        "m-auto w-[calc(100%-2rem)] rounded-2xl border border-slate-200 bg-white p-0 text-slate-900 shadow-xl",
        TAMANOS[tamano],
      )}
    >
      {abierto && (
        <div className="flex max-h-[85vh] flex-col">
          <div className="flex items-start justify-between gap-4 border-b border-slate-100 px-5 py-4">
            <div>
              <h2 id={tituloId} className="text-base font-semibold text-slate-900">
                {titulo}
              </h2>
              {descripcion && (
                <p id={descripcionId} className="mt-1 text-sm text-slate-500">
                  {descripcion}
                </p>
              )}
            </div>
            <Button
              variante="fantasma"
              tamano="iconoSm"
              onClick={onCerrar}
              aria-label="Cerrar"
            >
              <X className="size-4" />
            </Button>
          </div>
          <div className="overflow-y-auto px-5 py-5">{children}</div>
        </div>
      )}
    </dialog>
  );
}
