import { z } from "zod";
import { LIMITES } from "@/utils/constantes";
import { textoLibre, textoRequerido } from "@/schemas/comunes";

export const notaSchema = z.object({
  titulo: textoRequerido(LIMITES.TITULO_NOTA, "El título"),
  contenido: textoLibre(LIMITES.CONTENIDO_NOTA, "El contenido"),
});

export type NotaValues = z.infer<typeof notaSchema>;
