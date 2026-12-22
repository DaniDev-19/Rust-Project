import { Navigate, Outlet, useLocation } from "react-router";
import { CargandoPantalla } from "@/components/ui/CargandoPantalla";
import { PaginaError } from "@/components/errores/PaginaError";
import { useSesion } from "@/hooks/useAuth";
import { rutaInternaDesdeEstado } from "@/utils/navegacion";

/**
 * Protege las rutas privadas. Mientras se comprueba la cookie de sesión se
 * muestra un estado de carga; un error de red/5xx se muestra como pantalla de
 * error (no se expulsa al login); solo un 401 (data === null) redirige.
 */
export function RequireAuth() {
  const { data, isPending, isError, error, refetch } = useSesion();
  const location = useLocation();

  if (isPending) {
    return <CargandoPantalla mensaje="Comprobando sesión…" />;
  }

  if (isError) {
    return (
      <PaginaError
        error={error}
        pantallaCompleta
        onReintentar={() => void refetch()}
      />
    );
  }

  if (!data) {
    const desde = `${location.pathname}${location.search}`;
    return <Navigate to="/login" replace state={{ from: desde }} />;
  }

  return <Outlet />;
}

/**
 * Evita que un usuario con sesión activa vea /login o /registro. Si ya está
 * autenticado lo devuelve a la ruta interna de la que venía o a /notas.
 */
export function GuestOnly() {
  const { data, isPending, isError, error, refetch } = useSesion();
  const location = useLocation();

  if (isPending) {
    return <CargandoPantalla mensaje="Comprobando sesión…" />;
  }

  if (isError) {
    return (
      <PaginaError
        error={error}
        pantallaCompleta
        onReintentar={() => void refetch()}
      />
    );
  }

  if (data) {
    return (
      <Navigate to={rutaInternaDesdeEstado(location.state)} replace />
    );
  }

  return <Outlet />;
}
