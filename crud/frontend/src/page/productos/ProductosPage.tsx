import { useState } from "react";
import { Package, Pencil, Plus, Power, PowerOff, Trash2 } from "lucide-react";
import { toast } from "sonner";
import { ProductoFormModal } from "@/components/productos/ProductoFormModal";
import { EstadoError } from "@/components/errores/EstadoError";
import { PaginaError } from "@/components/errores/PaginaError";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Card } from "@/components/ui/Card";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { EmptyState } from "@/components/ui/EmptyState";
import { PageHeader } from "@/components/ui/PageHeader";
import { Pagination } from "@/components/ui/Pagination";
import { Skeleton } from "@/components/ui/Skeleton";
import { usePaginacionUrl } from "@/hooks/usePaginacionUrl";
import {
  useActualizarProducto,
  useEliminarProducto,
  useProductos,
} from "@/hooks/useProductos";
import type { Producto } from "@/types/producto";
import { ApiError, esApiError, mensajeError } from "@/utils/errores";
import { formatearFecha, formatearMoneda } from "@/utils/format";

export default function ProductosPage() {
  const paginacion = usePaginacionUrl();
  const [modalAbierto, setModalAbierto] = useState(false);
  const [productoEnEdicion, setProductoEnEdicion] = useState<Producto | null>(
    null,
  );
  const [productoAEliminar, setProductoAEliminar] =
    useState<Producto | null>(null);

  const { data, isPending, isError, error, refetch, isFetching } = useProductos(
    { limite: paginacion.limite, offset: paginacion.offset },
    paginacion.valido,
  );
  const actualizar = useActualizarProducto();
  const eliminar = useEliminarProducto();

  if (!paginacion.valido) {
    throw new ApiError({
      status: 400,
      codigo: "PARAMETROS_INVALIDOS",
      mensaje: "El parámetro offset de la URL no es válido.",
    });
  }

  const abrirCrear = () => {
    setProductoEnEdicion(null);
    setModalAbierto(true);
  };

  const abrirEditar = (producto: Producto) => {
    setProductoEnEdicion(producto);
    setModalAbierto(true);
  };

  const cerrarModal = () => {
    setModalAbierto(false);
    setProductoEnEdicion(null);
  };

  const alternarActivo = (producto: Producto) => {
    actualizar.mutate(
      { id: producto.id, datos: { activo: !producto.activo } },
      {
        onSuccess: () => {
          toast.success(
            producto.activo ? "Producto desactivado" : "Producto activado",
          );
        },
        onError: (errorActualizar) => {
          toast.error(mensajeError(errorActualizar));
        },
      },
    );
  };

  const confirmarEliminar = () => {
    if (!productoAEliminar) return;
    eliminar.mutate(productoAEliminar.id, {
      onSuccess: () => {
        toast.success("Producto eliminado");
        setProductoAEliminar(null);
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
      <Card className="divide-y divide-slate-100 p-4" aria-busy="true">
        <div className="space-y-4 py-2">
          {Array.from({ length: 6 }, (_, indice) => (
            <Skeleton key={indice} className="h-10" />
          ))}
        </div>
      </Card>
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
          icono={Package}
          titulo="No hay más productos"
          descripcion="Has llegado al final del listado."
          accion={
            <Button variante="secundario" onClick={paginacion.irAlInicio}>
              Volver al inicio
            </Button>
          }
        />
      ) : (
        <EmptyState
          icono={Package}
          titulo="Todavía no hay productos"
          descripcion="Añade tu primer producto con su SKU, precio y stock."
          accion={
            <Button onClick={abrirCrear}>
              <Plus className="size-4" aria-hidden="true" />
              Crear primer producto
            </Button>
          }
        />
      );
  } else {
    contenido = (
      <Card className="overflow-hidden">
        <div className="overflow-x-auto" aria-busy={isFetching}>
          <table className="w-full min-w-[640px] text-left text-sm">
            <thead className="bg-slate-50 text-xs uppercase tracking-wide text-slate-500">
              <tr>
                <th scope="col" className="px-4 py-3 font-medium">
                  Producto
                </th>
                <th scope="col" className="px-4 py-3 font-medium">
                  Precio
                </th>
                <th scope="col" className="px-4 py-3 font-medium">
                  Stock
                </th>
                <th scope="col" className="px-4 py-3 font-medium">
                  Estado
                </th>
                <th
                  scope="col"
                  className="hidden px-4 py-3 font-medium lg:table-cell"
                >
                  Actualizado
                </th>
                <th scope="col" className="px-4 py-3 text-right font-medium">
                  Acciones
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {data.map((producto) => {
                const actualizandoEste =
                  actualizar.isPending &&
                  actualizar.variables?.id === producto.id;
                return (
                  <tr
                    key={producto.id}
                    className="transition-colors hover:bg-slate-50/70"
                  >
                    <td className="px-4 py-3">
                      <p className="font-medium text-slate-900">
                        {producto.nombre}
                      </p>
                      <p className="mt-0.5 font-mono text-xs text-slate-500">
                        {producto.sku}
                      </p>
                    </td>
                    <td className="whitespace-nowrap px-4 py-3 tabular-nums text-slate-700">
                      {formatearMoneda(producto.precio_centavos)}
                    </td>
                    <td className="px-4 py-3 tabular-nums">
                      <span
                        className={
                          producto.stock === 0
                            ? "font-medium text-red-600"
                            : "text-slate-700"
                        }
                      >
                        {producto.stock}
                      </span>
                    </td>
                    <td className="px-4 py-3">
                      <Badge variante={producto.activo ? "exito" : "neutro"}>
                        {producto.activo ? "Activo" : "Inactivo"}
                      </Badge>
                    </td>
                    <td className="hidden whitespace-nowrap px-4 py-3 text-xs text-slate-500 lg:table-cell">
                      {formatearFecha(producto.actualizado_en)}
                    </td>
                    <td className="px-4 py-3">
                      <div className="flex items-center justify-end gap-1">
                        <Button
                          variante="fantasma"
                          tamano="iconoSm"
                          onClick={() => abrirEditar(producto)}
                          aria-label={`Editar ${producto.nombre}`}
                          title="Editar"
                        >
                          <Pencil className="size-4" aria-hidden="true" />
                        </Button>
                        <Button
                          variante="fantasma"
                          tamano="iconoSm"
                          onClick={() => alternarActivo(producto)}
                          cargando={actualizandoEste}
                          aria-label={
                            producto.activo
                              ? `Desactivar ${producto.nombre}`
                              : `Activar ${producto.nombre}`
                          }
                          title={
                            producto.activo ? "Desactivar" : "Activar"
                          }
                        >
                          {producto.activo ? (
                            <PowerOff className="size-4" aria-hidden="true" />
                          ) : (
                            <Power className="size-4" aria-hidden="true" />
                          )}
                        </Button>
                        <Button
                          variante="fantasma"
                          tamano="iconoSm"
                          className="text-red-600 hover:bg-red-50 hover:text-red-700"
                          onClick={() => setProductoAEliminar(producto)}
                          aria-label={`Eliminar ${producto.nombre}`}
                          title="Eliminar"
                        >
                          <Trash2 className="size-4" aria-hidden="true" />
                        </Button>
                      </div>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      </Card>
    );
  }

  return (
    <div>
      <PageHeader
        titulo="Productos"
        descripcion="Gestiona tu catálogo, precios y existencias."
        acciones={
          <Button onClick={abrirCrear}>
            <Plus className="size-4" aria-hidden="true" />
            Nuevo producto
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

      <ProductoFormModal
        abierto={modalAbierto}
        producto={productoEnEdicion}
        onCerrar={cerrarModal}
      />

      <ConfirmDialog
        abierto={Boolean(productoAEliminar)}
        titulo="Eliminar producto"
        mensaje={`¿Seguro que quieres eliminar «${productoAEliminar?.nombre ?? ""}»? Esta acción no se puede deshacer.`}
        onConfirmar={confirmarEliminar}
        onCerrar={() => setProductoAEliminar(null)}
        cargando={eliminar.isPending}
      />
    </div>
  );
}
