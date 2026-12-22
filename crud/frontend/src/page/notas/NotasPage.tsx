import { useState } from "react";
import {
  Archive,
  ArchiveRestore,
  Pencil,
  Plus,
  StickyNote,
  Trash2,
} from "lucide-react";
import { toast } from "sonner";
import { NotaFormModal } from "@/components/notas/NotaFormModal";
import { EstadoError } from "@/components/errores/EstadoError";
import { PaginaError } from "@/components/errores/PaginaError";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { EmptyState } from "@/components/ui/EmptyState";
import { PageHeader } from "@/components/ui/PageHeader";
import { Pagination } from "@/components/ui/Pagination";
import { Skeleton } from "@/components/ui/Skeleton";
import { usePaginacionUrl } from "@/hooks/usePaginacionUrl";
import {
  useActualizarNota,
  useEliminarNota,
  useNotas,
} from "@/hooks/useNotas";
import type { Nota } from "@/types/nota";
import { ApiError, esApiError, mensajeError } from "@/utils/errores";
import { formatearFecha } from "@/utils/format";

export default function NotasPage() {
  const paginacion = usePaginacionUrl();
  const [modalAbierto, setModalAbierto] = useState(false);
  const [notaEnEdicion, setNotaEnEdicion] = useState<Nota | null>(null);
  const [notaAEliminar, setNotaAEliminar] = useState<Nota | null>(null);

  const { data, isPending, isError, error, refetch, isFetching } = useNotas(
    { limite: paginacion.limite, offset: paginacion.offset },
    paginacion.valido,
  );
  const actualizar = useActualizarNota();
  const eliminar = useEliminarNota();

  if (!paginacion.valido) {
    throw new ApiError({
      status: 400,
      codigo: "PARAMETROS_INVALIDOS",
      mensaje: "El parámetro offset de la URL no es válido.",
    });
  }

  const abrirCrear = () => {
    setNotaEnEdicion(null);
    setModalAbierto(true);
  };

  const abrirEditar = (nota: Nota) => {
    setNotaEnEdicion(nota);
    setModalAbierto(true);
  };

  const cerrarModal = () => {
    setModalAbierto(false);
    setNotaEnEdicion(null);
  };

  const alternarArchivada = (nota: Nota) => {
    actualizar.mutate(
      { id: nota.id, datos: { archivada: !nota.archivada } },
      {
        onSuccess: () => {
          toast.success(
            nota.archivada ? "Nota desarchivada" : "Nota archivada",
          );
        },
        onError: (errorActualizar) => {
          toast.error(mensajeError(errorActualizar));
        },
      },
    );
  };

  const confirmarEliminar = () => {
    if (!notaAEliminar) return;
    eliminar.mutate(notaAEliminar.id, {
      onSuccess: () => {
        toast.success("Nota eliminada");
        setNotaAEliminar(null);
        if (data && data.length === 1 && paginacion.offset > 0) {
          paginacion.irAnterior();
        }
      },
      onError: (errorEliminar) => {
        toast.error(mensajeError(errorEliminar));
      },
    });
  };

  const errorEsProhibido = isError && esApiError(error) && error.status === 403;
  const hayMas = Boolean(data && data.length === paginacion.limite);

  let contenido = null;

  if (isPending) {
    contenido = (
      <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3" aria-busy="true">
        {Array.from({ length: 6 }, (_, indice) => (
          <Skeleton key={indice} className="h-48" />
        ))}
      </div>
    );
  } else if (errorEsProhibido) {
    contenido = <PaginaError error={error} />;
  } else if (isError) {
    contenido = (
      <EstadoError error={error} onReintentar={() => void refetch()} />
    );
  } else if (data.length === 0) {
    contenido =
      paginacion.offset > 0 ? (
        <EmptyState
          icono={StickyNote}
          titulo="No hay más notas"
          descripcion="Has llegado al final del listado."
          accion={
            <Button variante="secundario" onClick={paginacion.irAlInicio}>
              Volver al inicio
            </Button>
          }
        />
      ) : (
        <EmptyState
          icono={StickyNote}
          titulo="Todavía no hay notas"
          descripcion="Crea tu primera nota para empezar a organizar tus ideas."
          accion={
            <Button onClick={abrirCrear}>
              <Plus className="size-4" aria-hidden="true" />
              Crear primera nota
            </Button>
          }
        />
      );
  } else {
    contenido = (
      <div
        className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3"
        aria-busy={isFetching}
      >
        {data.map((nota) => {
          const actualizandoEsta =
            actualizar.isPending && actualizar.variables?.id === nota.id;
          return (
            <article
              key={nota.id}
              className="flex flex-col rounded-xl border border-slate-200 bg-white p-5 shadow-xs transition-shadow hover:shadow-sm"
            >
              <div className="flex items-start justify-between gap-3">
                <h2 className="line-clamp-2 text-base font-semibold text-slate-900">
                  {nota.titulo}
                </h2>
                {nota.archivada && <Badge variante="aviso">Archivada</Badge>}
              </div>

              <p className="mt-2 line-clamp-4 flex-1 whitespace-pre-line text-sm leading-relaxed text-slate-500">
                {nota.contenido || "Sin contenido"}
              </p>

              <p className="mt-4 text-xs text-slate-400">
                Actualizada {formatearFecha(nota.actualizado_en)}
              </p>

              <div className="mt-4 flex items-center gap-1 border-t border-slate-100 pt-3">
                <Button
                  variante="fantasma"
                  tamano="sm"
                  onClick={() => abrirEditar(nota)}
                >
                  <Pencil className="size-4" aria-hidden="true" />
                  Editar
                </Button>
                <Button
                  variante="fantasma"
                  tamano="sm"
                  onClick={() => alternarArchivada(nota)}
                  cargando={actualizandoEsta}
                >
                  {nota.archivada ? (
                    <ArchiveRestore className="size-4" aria-hidden="true" />
                  ) : (
                    <Archive className="size-4" aria-hidden="true" />
                  )}
                  {nota.archivada ? "Desarchivar" : "Archivar"}
                </Button>
                <Button
                  variante="fantasma"
                  tamano="iconoSm"
                  className="ml-auto text-red-600 hover:bg-red-50 hover:text-red-700"
                  onClick={() => setNotaAEliminar(nota)}
                  aria-label={`Eliminar nota ${nota.titulo}`}
                  title="Eliminar nota"
                >
                  <Trash2 className="size-4" aria-hidden="true" />
                </Button>
              </div>
            </article>
          );
        })}
      </div>
    );
  }

  return (
    <div>
      <PageHeader
        titulo="Notas"
        descripcion="Tus ideas y recordatorios, ordenados del más reciente al más antiguo."
        acciones={
          <Button onClick={abrirCrear}>
            <Plus className="size-4" aria-hidden="true" />
            Nueva nota
          </Button>
        }
      />

      {contenido}

      {data && data.length > 0 && !isError && (
        <Pagination
          pagina={paginacion.pagina}
          hayAnterior={paginacion.offset > 0}
          haySiguiente={hayMas}
          onAnterior={paginacion.irAnterior}
          onSiguiente={paginacion.irSiguiente}
        />
      )}

      <NotaFormModal
        abierto={modalAbierto}
        nota={notaEnEdicion}
        onCerrar={cerrarModal}
      />

      <ConfirmDialog
        abierto={Boolean(notaAEliminar)}
        titulo="Eliminar nota"
        mensaje={`¿Seguro que quieres eliminar «${notaAEliminar?.titulo ?? ""}»? Esta acción no se puede deshacer.`}
        onConfirmar={confirmarEliminar}
        onCerrar={() => setNotaAEliminar(null)}
        cargando={eliminar.isPending}
      />
    </div>
  );
}
