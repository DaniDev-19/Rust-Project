/** Cuerpo JSON común de todos los errores de la API. */
export interface ApiErrorBody {
  codigo: string;
  mensaje: string;
  campo?: string;
}

/** Parámetros de paginación que aceptan /notas y /productos. */
export interface PaginacionParams {
  limite?: number;
  offset?: number;
}
