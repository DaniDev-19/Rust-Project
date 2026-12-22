import { isRouteErrorResponse, useRouteError } from "react-router";
import { PaginaError } from "@/components/errores/PaginaError";
import { ApiError } from "@/utils/errores";

interface RouteErrorPageProps {
  pantallaCompleta?: boolean;
}

/**
 * Error boundary de rutas de React Router: convierte errores HTTP, errores
 * de carga de chunks o errores de render en la pantalla correspondiente.
 */
export function RouteErrorPage({
  pantallaCompleta = false,
}: RouteErrorPageProps) {
  const error = useRouteError();

  let normalizado: unknown = error;
  if (isRouteErrorResponse(error)) {
    normalizado = new ApiError({
      status: error.status,
      codigo: `HTTP_${error.status}`,
      mensaje: error.statusText || "Error en la petición",
    });
  }

  return (
    <PaginaError
      error={normalizado}
      pantallaCompleta={pantallaCompleta}
      onReintentar={() => window.location.reload()}
    />
  );
}
