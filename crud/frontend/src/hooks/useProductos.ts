import {
  keepPreviousData,
  useMutation,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";
import { productosService } from "@/services/productos.service";
import type { PaginacionParams } from "@/types/api";
import type {
  ActualizarProductoInput,
  CrearProductoInput,
} from "@/types/producto";

export const productosKeys = {
  all: ["productos"] as const,
  listas: () => [...productosKeys.all, "lista"] as const,
  lista: (params: PaginacionParams) =>
    [...productosKeys.listas(), params] as const,
  detalle: (id: number) => [...productosKeys.all, "detalle", id] as const,
};

export function useProductos(params: PaginacionParams, habilitado = true) {
  return useQuery({
    queryKey: productosKeys.lista(params),
    queryFn: () => productosService.listar(params),
    placeholderData: keepPreviousData,
    enabled: habilitado,
  });
}

export function useCrearProducto() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (datos: CrearProductoInput) => productosService.crear(datos),
    onSuccess: (producto) => {
      queryClient.setQueryData(productosKeys.detalle(producto.id), producto);
      void queryClient.invalidateQueries({ queryKey: productosKeys.listas() });
    },
  });
}

interface ActualizarProductoVariables {
  id: number;
  datos: ActualizarProductoInput;
}

export function useActualizarProducto() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ id, datos }: ActualizarProductoVariables) =>
      productosService.actualizar(id, datos),
    onSuccess: (producto) => {
      queryClient.setQueryData(productosKeys.detalle(producto.id), producto);
      void queryClient.invalidateQueries({ queryKey: productosKeys.listas() });
    },
  });
}

export function useEliminarProducto() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: number) => productosService.eliminar(id),
    onSuccess: (_datos, id) => {
      queryClient.removeQueries({ queryKey: productosKeys.detalle(id) });
      void queryClient.invalidateQueries({ queryKey: productosKeys.listas() });
    },
  });
}
