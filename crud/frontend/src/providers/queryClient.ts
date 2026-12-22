import { QueryClient } from "@tanstack/react-query";
import { ApiError } from "@/utils/errores";

/**
 * Configuración global de caché.
 * - No reintenta 4xx (401, 409, 422, 429...): son errores deterministas y el
 *   rate limit del backend es estricto.
 * - Reintenta como máximo una vez en errores de red o 5xx.
 * - Sin refetch agresivo al enfocar la ventana.
 */
export const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 30_000,
      gcTime: 5 * 60_000,
      refetchOnWindowFocus: false,
      retry: (intentosFallidos, error) => {
        if (error instanceof ApiError) {
          if (error.status === null) return intentosFallidos < 1;
          if (error.status >= 500) return intentosFallidos < 1;
          return false;
        }
        return false;
      },
    },
    mutations: {
      retry: false,
    },
  },
});
