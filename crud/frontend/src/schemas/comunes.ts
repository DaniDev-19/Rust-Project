import { z } from "zod";
import { LIMITES } from "@/utils/constantes";

const REGEX_SKU = /^[A-Za-z0-9_-]+$/;

/** Detecta caracteres de control ASCII (0x00–0x1F y 0x7F) sin regex. */
function tieneCaracterControl(valor: string): boolean {
  for (let indice = 0; indice < valor.length; indice += 1) {
    const codigo = valor.charCodeAt(indice);
    if (codigo <= 0x1f || codigo === 0x7f) return true;
  }
  return false;
}

/** Misma comprobación básica que `validation::email` del backend. */
export function esEmailValido(valor: string): boolean {
  const limpio = valor.trim().toLowerCase();
  const partes = limpio.split("@");
  if (partes.length !== 2) return false;

  const [local, dominio] = partes;
  return Boolean(
    local &&
      dominio &&
      limpio.length <= LIMITES.EMAIL &&
      dominio.includes(".") &&
      !dominio.startsWith(".") &&
      !dominio.endsWith(".") &&
      !limpio.includes("..") &&
      !/\s/.test(limpio) &&
      !tieneCaracterControl(limpio),
  );
}

/** Texto obligatorio: recorta, limita longitud y rechaza controles. */
export function textoRequerido(max: number, etiqueta: string) {
  return z
    .string()
    .trim()
    .min(1, `${etiqueta} no puede estar vacío`)
    .max(max, `${etiqueta} no puede superar ${max} caracteres`)
    .refine(
      (valor) => !tieneCaracterControl(valor),
      `${etiqueta} contiene caracteres no permitidos`,
    );
}

/** Texto libre (permite saltos de línea y tabuladores), como el contenido de una nota. */
export function textoLibre(max: number, etiqueta: string) {
  return z
    .string()
    .trim()
    .max(max, `${etiqueta} no puede superar ${max} caracteres`);
}

export const emailSchema = z
  .string()
  .trim()
  .min(1, "El correo es obligatorio")
  .max(LIMITES.EMAIL, `El correo no puede superar ${LIMITES.EMAIL} caracteres`)
  .refine(esEmailValido, "Ingresa un correo electrónico válido");

export const passwordSchema = z
  .string()
  .min(
    LIMITES.PASSWORD_MIN,
    `La contraseña debe tener al menos ${LIMITES.PASSWORD_MIN} caracteres`,
  )
  .max(
    LIMITES.PASSWORD_MAX,
    `La contraseña no puede superar ${LIMITES.PASSWORD_MAX} caracteres`,
  );

export const skuSchema = z
  .string()
  .trim()
  .min(1, "El SKU es obligatorio")
  .max(LIMITES.SKU, `El SKU no puede superar ${LIMITES.SKU} caracteres`)
  .regex(REGEX_SKU, "Solo se permiten letras, números, guiones (-) y guiones bajos (_)")
  .transform((valor) => valor.toUpperCase());
