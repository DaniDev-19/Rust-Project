import {
  keepPreviousData,
  useMutation,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";
import { notasService } from "@/services/notas.service";
import type { PaginacionParams } from "@/types/api";
import type { ActualizarNotaInput, CrearNotaInput } from "@/types/nota";

export const notasKeys = {
  all: ["notas"] as const,
  listas: () => [...notasKeys.all, "lista"] as const,
  lista: (params: PaginacionParams) =>
    [...notasKeys.listas(), params] as const,
  detalle: (id: number) => [...notasKeys.all, "detalle", id] as const,
};

export function useNotas(params: PaginacionParams, habilitado = true) {
  return useQuery({
    queryKey: notasKeys.lista(params),
    queryFn: () => notasService.listar(params),
    placeholderData: keepPreviousData,
    enabled: habilitado,
  });
}

export function useCrearNota() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (datos: CrearNotaInput) => notasService.crear(datos),
    onSuccess: (nota) => {
      queryClient.setQueryData(notasKeys.detalle(nota.id), nota);
      void queryClient.invalidateQueries({ queryKey: notasKeys.listas() });
    },
  });
}

interface ActualizarNotaVariables {
  id: number;
  datos: ActualizarNotaInput;
}

export function useActualizarNota() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ id, datos }: ActualizarNotaVariables) =>
      notasService.actualizar(id, datos),
    onSuccess: (nota) => {
      queryClient.setQueryData(notasKeys.detalle(nota.id), nota);
      void queryClient.invalidateQueries({ queryKey: notasKeys.listas() });
    },
  });
}

export function useEliminarNota() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: number) => notasService.eliminar(id),
    onSuccess: (_datos, id) => {
      queryClient.removeQueries({ queryKey: notasKeys.detalle(id) });
      void queryClient.invalidateQueries({ queryKey: notasKeys.listas() });
    },
  });
}
