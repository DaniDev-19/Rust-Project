import { z } from "zod";
import { LIMITES } from "@/utils/constantes";

const offsetSchema = z
  .string()
  .regex(/^\d+$/, "Offset inválido")
  .transform((valor) => Number(valor))
  .pipe(z.number().int().min(0).max(LIMITES.OFFSET_MAX));

/**
 * Lee `?offset=` de la URL. Si no existe usa 0; si existe pero no es válido
 * devuelve `valido: false` para que la página muestre un error 400.
 */
export function parsearOffset(valor: string | null): {
  offset: number;
  valido: boolean;
} {
  if (valor === null || valor === "") {
    return { offset: 0, valido: true };
  }

  const resultado = offsetSchema.safeParse(valor);
  return resultado.success
    ? { offset: resultado.data, valido: true }
    : { offset: 0, valido: false };
}
