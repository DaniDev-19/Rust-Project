import axios, { AxiosError, type InternalAxiosRequestConfig } from "axios";
import type { ApiErrorBody } from "@/types/api";
import type { RespuestaCsrf } from "@/types/auth";
import { ApiError } from "@/utils/errores";

const baseURL = import.meta.env.VITE_API_URL || "/api";

/** Cliente único de la API: cookies HttpOnly incluidas y errores normalizados. */
export const http = axios.create({
  baseURL,
  withCredentials: true,
  timeout: 15_000,
  headers: {
    "Content-Type": "application/json",
  },
});

const METODOS_SEGUROS = new Set(["get", "head", "options"]);
const CABECERA_CSRF = "X-CSRF-Token";

let csrfToken: string | null = null;
let csrfEnCurso: Promise<string> | null = null;
let manejadorNoAutorizado: (() => void) | null = null;

/** Guarda el token CSRF recibido en login/registro (vive solo en memoria). */
export function actualizarCsrf(token: string): void {
  csrfToken = token;
}

/** Olvida el token CSRF (logout o error de sesión). */
export function limpiarCsrf(): void {
  csrfToken = null;
  csrfEnCurso = null;
}

/**
 * Registra qué hacer cuando una ruta protegida responde 401.
 * Devuelve una función de limpieza para retirarlo al desmontar.
 */
export function registrarManejadorNoAutorizado(
  manejador: (() => void) | null,
): () => void {
  manejadorNoAutorizado = manejador;
  return () => {
    if (manejadorNoAutorizado === manejador) {
      manejadorNoAutorizado = null;
    }
  };
}

async function obtenerCsrfToken(): Promise<string> {
  if (csrfToken) return csrfToken;

  if (!csrfEnCurso) {
    csrfEnCurso = axios
      .get<RespuestaCsrf>(`${baseURL}/auth/csrf`, { withCredentials: true })
      .then((respuesta) => {
        csrfToken = respuesta.data.csrf_token;
        return csrfToken;
      })
      .catch((error: unknown) => {
        throw normalizarError(error);
      })
      .finally(() => {
        csrfEnCurso = null;
      });
  }

  return csrfEnCurso;
}

function mensajePorStatus(status: number): string {
  switch (status) {
    case 400:
      return "La solicitud no es válida.";
    case 401:
      return "No autorizado. Inicia sesión de nuevo.";
    case 403:
      return "No tienes permiso para realizar esta acción.";
    case 404:
      return "El recurso solicitado no existe.";
    case 408:
      return "La solicitud tardó demasiado.";
    case 409:
      return "Ya existe un registro con esos datos.";
    case 413:
      return "El contenido enviado es demasiado grande.";
    case 415:
      return "Formato de contenido no soportado.";
    case 422:
      return "Los datos enviados no son válidos.";
    case 429:
      return "Demasiadas peticiones. Espera un momento.";
    default:
      return status >= 500
        ? "Error interno del servidor. Inténtalo de nuevo más tarde."
        : "Ocurrió un error inesperado.";
  }
}

function normalizarError(error: unknown): ApiError {
  if (error instanceof ApiError) return error;

  if (axios.isAxiosError(error)) {
    const axiosError = error as AxiosError<ApiErrorBody>;

    if (axios.isCancel(axiosError)) {
      return new ApiError({
        status: null,
        codigo: "CANCELADO",
        mensaje: "La solicitud fue cancelada.",
      });
    }

    const status = axiosError.response?.status ?? null;

    if (status === null) {
      const esTimeout =
        axiosError.code === "ECONNABORTED" || axiosError.code === "ETIMEDOUT";
      return new ApiError({
        status: esTimeout ? 408 : null,
        codigo: esTimeout ? "TIMEOUT" : "RED",
        mensaje: esTimeout
          ? "La solicitud tardó demasiado. Inténtalo de nuevo."
          : "No se pudo conectar con el servidor. Revisa tu conexión e inténtalo de nuevo.",
      });
    }

    const cuerpo = axiosError.response?.data;
    const esObjeto = cuerpo !== null && typeof cuerpo === "object";
    const codigo = esObjeto && cuerpo.codigo ? cuerpo.codigo : "ERROR";
    const mensaje =
      esObjeto && cuerpo.mensaje ? cuerpo.mensaje : mensajePorStatus(status);
    const campo =
      esObjeto && typeof cuerpo.campo === "string" ? cuerpo.campo : undefined;

    const cabeceraRetry = axiosError.response?.headers?.["retry-after"];
    const retryAfter =
      cabeceraRetry !== undefined
        ? Number.parseInt(String(cabeceraRetry), 10)
        : undefined;

    return new ApiError({
      status,
      codigo,
      mensaje,
      campo,
      retryAfter:
        retryAfter !== undefined && Number.isFinite(retryAfter)
          ? retryAfter
          : undefined,
    });
  }

  if (error instanceof Error) {
    return new ApiError({
      status: null,
      codigo: "DESCONOCIDO",
      mensaje: error.message || "Ocurrió un error inesperado.",
    });
  }

  return new ApiError({
    status: null,
    codigo: "DESCONOCIDO",
    mensaje: "Ocurrió un error inesperado.",
  });
}

/** Interceptor de petición: añade el token CSRF a los métodos mutantes. */
http.interceptors.request.use(async (config) => {
  const metodo = (config.method ?? "get").toLowerCase();
  if (!METODOS_SEGUROS.has(metodo)) {
    const token = await obtenerCsrfToken();
    config.headers.set(CABECERA_CSRF, token);
  }
  return config;
});

type ConfigConReintento = InternalAxiosRequestConfig & {
  _reintentoCsrf?: boolean;
};

/** Interceptor de respuesta: reintenta una vez si el CSRF caducó y normaliza errores. */
http.interceptors.response.use(
  (respuesta) => respuesta,
  async (error: unknown) => {
    const axiosError = error as AxiosError<ApiErrorBody>;
    const config = axiosError.config as ConfigConReintento | undefined;
    const status = axiosError.response?.status;
    const cuerpo = axiosError.response?.data;

    const errorCsrf =
      status === 403 &&
      cuerpo !== null &&
      typeof cuerpo === "object" &&
      cuerpo.codigo === "CSRF_INVALIDO";

    // Otra pestaña pudo rotar el token CSRF: se refresca y se reintenta una vez.
    if (errorCsrf && config && !config._reintentoCsrf) {
      config._reintentoCsrf = true;
      csrfToken = null;
      try {
        const token = await obtenerCsrfToken();
        config.headers.set(CABECERA_CSRF, token);
        return await http.request(config);
      } catch (errorReintento) {
        throw normalizarError(errorReintento);
      }
    }

    const apiError = normalizarError(error);

    const esRutaAuth = config?.url?.startsWith("/auth/") ?? false;
    if (apiError.status === 401 && !esRutaAuth) {
      manejadorNoAutorizado?.();
    }

    throw apiError;
  },
);
