import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { authService } from "@/services/auth.service";
import type {
  CredencialesLogin,
  DatosRegistro,
  RespuestaSesion,
  Usuario,
} from "@/types/auth";
import { esApiError } from "@/utils/errores";

export const sesionKeys = {
  perfil: ["auth", "perfil"] as const,
};

/** Elimina los datos de recursos de la sesión anterior sin tocar `auth`. */
function limpiarDatosDeSesion(
  queryClient: ReturnType<typeof useQueryClient>,
): void {
  queryClient.removeQueries({
    predicate: (query) => query.queryKey[0] !== "auth",
  });
}

/**
 * Sesión actual como estado del servidor: `GET /auth/perfil` usa la cookie
 * HttpOnly. Un 401 significa "anónimo" (devuelve null), no un error de UI.
 */
export function useSesion() {
  return useQuery({
    queryKey: sesionKeys.perfil,
    queryFn: async (): Promise<Usuario | null> => {
      try {
        return await authService.perfil();
      } catch (error) {
        if (esApiError(error) && error.status === 401) {
          return null;
        }
        throw error;
      }
    },
    staleTime: 5 * 60_000,
    retry: false,
  });
}

// Evita repetir la misma lógica de caché en login y registro.
function useMutacionDeSesion<TDatos>(
  mutationFn: (datos: TDatos) => Promise<RespuestaSesion>,
) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn,
    onSuccess: (respuesta) => {
      limpiarDatosDeSesion(queryClient);
      queryClient.setQueryData(sesionKeys.perfil, respuesta.usuario);
    },
  });
}

export function useLogin() {
  return useMutacionDeSesion((datos: CredencialesLogin) =>
    authService.login(datos),
  );
}

export function useRegistro() {
  return useMutacionDeSesion((datos: DatosRegistro) =>
    authService.registro(datos),
  );
}

export function useCerrarSesion() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: () => authService.logout(),
    onSuccess: () => {
      limpiarDatosDeSesion(queryClient);
      queryClient.setQueryData(sesionKeys.perfil, null);
    },
  });
}
