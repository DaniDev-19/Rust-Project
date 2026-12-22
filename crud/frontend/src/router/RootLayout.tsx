import { useEffect } from "react";
import { Outlet, useLocation, useNavigate } from "react-router";
import { useQueryClient } from "@tanstack/react-query";
import { ErrorBoundary } from "@/components/errores/ErrorBoundary";
import { sesionKeys } from "@/hooks/useAuth";
import { registrarManejadorNoAutorizado } from "@/services/http";

/**
 * Layout raíz dentro del router: registra el manejador global de 401 para
 * limpiar la caché, marcar la sesión como anónima y redirigir al login
 * recordando la ruta desde la que se intentaba navegar.
 */
export function RootLayout() {
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  const location = useLocation();

  useEffect(() => {
    return registrarManejadorNoAutorizado(() => {
      queryClient.setQueryData(sesionKeys.perfil, null);
      queryClient.removeQueries({
        predicate: (query) => query.queryKey[0] !== "auth",
      });

      const enAuth =
        location.pathname === "/login" || location.pathname === "/registro";

      if (enAuth) {
        navigate("/login", { replace: true });
        return;
      }

      navigate("/login?motivo=sesion-expirada", {
        replace: true,
        state: { from: `${location.pathname}${location.search}` },
      });
    });
  }, [queryClient, navigate, location.pathname, location.search]);

  return (
    <ErrorBoundary>
      <Outlet />
    </ErrorBoundary>
  );
}
