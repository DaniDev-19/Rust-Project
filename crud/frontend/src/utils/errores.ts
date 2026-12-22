/**
 * Error normalizado de la API. Todos los fallos de red/HTTP llegan a la UI
 * con esta forma, sin importar si vienen de Axios, de un 422 del backend o de
 * una petición sin conexión.
 */
export class ApiError extends Error {
  readonly status: number | null;
  readonly codigo: string;
  readonly campo?: string;
  readonly retryAfter?: number;

  constructor(datos: {
    status: number | null;
    codigo: string;
    mensaje: string;
    campo?: string;
    retryAfter?: number;
  }) {
    super(datos.mensaje);
    this.name = "ApiError";
    this.status = datos.status;
    this.codigo = datos.codigo;
    this.campo = datos.campo;
    this.retryAfter = datos.retryAfter;
  }
}

export function esApiError(error: unknown): error is ApiError {
  return error instanceof ApiError;
}

export type TipoError =
  | "solicitud"
  | "no-autorizado"
  | "prohibido"
  | "no-encontrado"
  | "timeout"
  | "conflicto"
  | "demasiadas-solicitudes"
  | "servidor"
  | "conexion"
  | "desconocido";

export interface DescripcionError {
  status: number;
  tipo: TipoError;
  titulo: string;
  descripcion: string;
  codigo?: string;
  retryAfter?: number;
}

const DESCRIPCIONES_BASE: Record<
  number,
  Pick<DescripcionError, "tipo" | "titulo" | "descripcion">
> = {
  400: {
    tipo: "solicitud",
    titulo: "Solicitud inválida",
    descripcion:
      "Alguno de los datos enviados no tiene el formato esperado. Revisa la dirección o vuelve a intentarlo.",
  },
  401: {
    tipo: "no-autorizado",
    titulo: "Necesitas iniciar sesión",
    descripcion: "Tu sesión no es válida o ha expirado. Inicia sesión para continuar.",
  },
  403: {
    tipo: "prohibido",
    titulo: "Acceso denegado",
    descripcion:
      "No tienes permiso para realizar esta acción o no pudimos verificar la seguridad de la solicitud.",
  },
  404: {
    tipo: "no-encontrado",
    titulo: "Página no encontrada",
    descripcion:
      "La dirección que buscas no existe o el recurso ya no está disponible.",
  },
  408: {
    tipo: "timeout",
    titulo: "La solicitud tardó demasiado",
    descripcion:
      "El servidor no respondió a tiempo. Comprueba tu conexión e inténtalo de nuevo.",
  },
  409: {
    tipo: "conflicto",
    titulo: "Conflicto con datos existentes",
    descripcion: "Ya existe un registro con esos datos.",
  },
  413: {
    tipo: "solicitud",
    titulo: "Contenido demasiado grande",
    descripcion: "El tamaño de los datos enviados supera el límite permitido.",
  },
  415: {
    tipo: "solicitud",
    titulo: "Formato no soportado",
    descripcion: "La petición debe enviarse en formato JSON.",
  },
  422: {
    tipo: "solicitud",
    titulo: "Datos no válidos",
    descripcion: "Revisa los campos marcados e inténtalo de nuevo.",
  },
  429: {
    tipo: "demasiadas-solicitudes",
    titulo: "Demasiadas solicitudes",
    descripcion:
      "Has hecho demasiadas peticiones en poco tiempo. Espera un momento antes de reintentar.",
  },
  500: {
    tipo: "servidor",
    titulo: "Error del servidor",
    descripcion:
      "Algo falló en nuestro servidor. Estamos trabajando en ello; inténtalo de nuevo en unos instantes.",
  },
  503: {
    tipo: "conexion",
    titulo: "Sin conexión",
    descripcion:
      "No pudimos conectar con el servidor. Comprueba tu conexión a internet e inténtalo de nuevo.",
  },
};

function mensajeGenericoPorStatus(status: number): string {
  return DESCRIPCIONES_BASE[status]?.descripcion ?? "Ocurrió un error inesperado.";
}

/** Mensaje corto para toasts y errores de formulario. */
export function mensajeError(error: unknown): string {
  if (esApiError(error)) {
    return error.message;
  }
  if (error instanceof Error && error.message) {
    return "Ocurrió un error inesperado. Inténtalo de nuevo.";
  }
  return "Ocurrió un error inesperado. Inténtalo de nuevo.";
}

/** Descripción visual de un código HTTP concreto. */
export function descripcionDeStatus(status: number): DescripcionError {
  const base = DESCRIPCIONES_BASE[status];
  if (base) {
    return { status, ...base };
  }
  if (status >= 500) {
    return { status, ...DESCRIPCIONES_BASE[500]! };
  }
  return {
    status,
    tipo: "desconocido",
    titulo: "Algo salió mal",
    descripcion: "Ocurrió un error inesperado.",
  };
}

/** Traduce cualquier error a la configuración visual de una pantalla de error. */
export function describirError(error: unknown): DescripcionError {
  if (!esApiError(error)) {
    if (
      error instanceof Error &&
      /dynamically imported module|Importing a module script failed|error loading dynamically imported module/i.test(
        error.message,
      )
    ) {
      return {
        status: 500,
        tipo: "servidor",
        titulo: "No se pudo cargar la página",
        descripcion:
          "Comprueba tu conexión y recarga la página para continuar.",
      };
    }
    return {
      status: 500,
      ...DESCRIPCIONES_BASE[500]!,
    };
  }

  // Error de red / timeout del cliente (sin respuesta HTTP).
  if (error.status === null) {
    const esTimeout = error.codigo === "TIMEOUT";
    const status = esTimeout ? 408 : 503;
    return {
      status,
      ...DESCRIPCIONES_BASE[status]!,
      descripcion: error.message || DESCRIPCIONES_BASE[status]!.descripcion,
      codigo: error.codigo,
    };
  }

  const status = error.status;
  const base = DESCRIPCIONES_BASE[status];

  if (base) {
    const esCsrf = error.codigo === "CSRF_INVALIDO";
    return {
      status,
      ...base,
      descripcion: esCsrf
        ? "No pudimos verificar la seguridad de la solicitud. Recarga la página e inténtalo de nuevo."
        : status === 429 || status === 503
          ? base.descripcion
          : error.message || base.descripcion,
      codigo: error.codigo,
      retryAfter: error.retryAfter,
    };
  }

  if (status >= 500) {
    return {
      status,
      ...DESCRIPCIONES_BASE[500]!,
      codigo: error.codigo,
    };
  }

  return {
    status,
    tipo: "desconocido",
    titulo: "Algo salió mal",
    descripcion: error.message || mensajeGenericoPorStatus(status),
    codigo: error.codigo,
  };
}
