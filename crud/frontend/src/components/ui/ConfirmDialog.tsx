import { Button } from "@/components/ui/Button";
import { Modal } from "@/components/ui/Modal";

interface ConfirmDialogProps {
  abierto: boolean;
  titulo: string;
  mensaje: string;
  textoConfirmar?: string;
  cargando?: boolean;
  onConfirmar: () => void;
  onCerrar: () => void;
}

export function ConfirmDialog({
  abierto,
  titulo,
  mensaje,
  textoConfirmar = "Eliminar",
  cargando = false,
  onConfirmar,
  onCerrar,
}: ConfirmDialogProps) {
  return (
    <Modal abierto={abierto} onCerrar={onCerrar} titulo={titulo} tamano="sm">
      <div className="space-y-5">
        <p className="text-sm leading-relaxed text-slate-600">{mensaje}</p>
        <div className="flex justify-end gap-2">
          <Button
            variante="secundario"
            onClick={onCerrar}
            disabled={cargando}
            autoFocus
          >
            Cancelar
          </Button>
          <Button variante="peligro" onClick={onConfirmar} cargando={cargando}>
            {textoConfirmar}
          </Button>
        </div>
      </div>
    </Modal>
  );
}
