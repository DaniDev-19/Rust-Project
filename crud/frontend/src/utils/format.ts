import { FORMATO_MONEDA, LIMITES } from "@/utils/constantes";

const formatoMoneda = new Intl.NumberFormat(FORMATO_MONEDA.locale, {
  style: "currency",
  currency: FORMATO_MONEDA.currency,
  minimumFractionDigits: 2,
  maximumFractionDigits: 2,
});

const formatoFecha = new Intl.DateTimeFormat("es-ES", {
  dateStyle: "medium",
  timeStyle: "short",
});

/** Convierte centavos (entero del backend) a texto de moneda. */
export function formatearMoneda(centavos: number): string {
  return formatoMoneda.format(centavos / 100);
}

/**
 * Convierte lo que escribe el usuario (ej. "49,99" o "49.99") a centavos
 * usando aritmética de strings, sin errores de coma flotante.
 * Devuelve `null` si el formato es inválido o supera el máximo del backend.
 */
export function parsearPrecioACentavos(texto: string): number | null {
  const limpio = texto.trim();
  if (!/^\d{1,12}([.,]\d{1,2})?$/.test(limpio)) {
    return null;
  }

  const [parteEntera, parteDecimal = ""] = limpio.split(/[.,]/);
  const decimales = parteDecimal.padEnd(2, "0");
  const centavos = Number(parteEntera) * 100 + Number(decimales);

  if (!Number.isSafeInteger(centavos) || centavos < 0) {
    return null;
  }
  return centavos;
}

/** Formatea centavos para rellenar el input de edición (ej. "49.99"). */
export function formatearPrecioInput(centavos: number): string {
  const enteros = Math.trunc(centavos / 100);
  const decimales = Math.abs(centavos % 100)
    .toString()
    .padStart(2, "0");
  return `${enteros}.${decimales}`;
}

/** ¿El precio en texto es válido y está dentro del máximo permitido? */
export function precioValido(texto: string): boolean {
  const centavos = parsearPrecioACentavos(texto);
  return (
    centavos !== null &&
    centavos >= 0 &&
    centavos <= LIMITES.PRECIO_CENTAVOS_MAX
  );
}

/** Formatea una fecha ISO-8601 del backend en hora local española. */
export function formatearFecha(iso: string): string {
  const fecha = new Date(iso);
  if (Number.isNaN(fecha.getTime())) {
    return "—";
  }
  return formatoFecha.format(fecha);
}

/** Devuelve las iniciales (máx. 2) de un nombre para avatares. */
export function iniciales(nombre: string): string {
  const partes = nombre.trim().split(/\s+/).filter(Boolean);
  if (partes.length === 0) return "?";
  const primera = partes[0]?.[0] ?? "";
  const segunda = partes.length > 1 ? (partes.at(-1)?.[0] ?? "") : "";
  return `${primera}${segunda}`.toUpperCase();
}
