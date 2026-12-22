import { z } from "zod";
import { LIMITES } from "@/utils/constantes";
import { formatearMoneda, precioValido } from "@/utils/format";
import { skuSchema, textoRequerido } from "@/schemas/comunes";

export const productoSchema = z.object({
  nombre: textoRequerido(LIMITES.NOMBRE_PRODUCTO, "El nombre"),
  sku: skuSchema,
  precio: z
    .string()
    .trim()
    .min(1, "El precio es obligatorio")
    .refine(
      precioValido,
      `Ingresa un precio válido (máx. ${formatearMoneda(LIMITES.PRECIO_CENTAVOS_MAX)})`,
    ),
  stock: z
    .string()
    .trim()
    .min(1, "El stock es obligatorio")
    .regex(/^\d+$/, "El stock debe ser un número entero")
    .refine(
      (valor) => Number(valor) <= LIMITES.STOCK_MAX,
      `El stock no puede superar ${LIMITES.STOCK_MAX}`,
    ),
});

export type ProductoValues = z.infer<typeof productoSchema>;
