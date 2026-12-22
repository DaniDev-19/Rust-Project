/**
 * Límites espejo de `backend/src/validation.rs` y `models/paginacion.rs`.
 * Mantener sincronizados si cambia el backend.
 */
export const LIMITES = {
  TITULO_NOTA: 160,
  CONTENIDO_NOTA: 10_000,
  NOMBRE_PRODUCTO: 160,
  SKU: 64,
  NOMBRE_USUARIO: 120,
  EMAIL: 254,
  PASSWORD_MIN: 8,
  PASSWORD_MAX: 128,
  PRECIO_CENTAVOS_MAX: 999_999_999_999,
  STOCK_MAX: 10_000_000,
  LIMITE_MAX: 100,
  OFFSET_MAX: 1_000_000,
} as const;

/** Elementos por página que pide el frontend a los listados. */
export const TAMANO_PAGINA = 10;

/**
 * Formato de moneda para mostrar `precio_centavos`.
 * Cámbialo aquí si prefieres otra moneda o locale.
 */
export const FORMATO_MONEDA = {
  locale: "es-ES",
  currency: "USD",
} as const;
