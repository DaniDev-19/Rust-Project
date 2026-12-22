import { useSearchParams } from "react-router";
import { parsearOffset } from "@/schemas/paginacion.schema";
import { TAMANO_PAGINA } from "@/utils/constantes";

/**
 * Paginación por `offset` sincronizada con la URL (?offset=20).
 * El backend devuelve un array sin total, así que solo hay anterior/siguiente.
 */
export function usePaginacionUrl(tamano: number = TAMANO_PAGINA) {
  const [searchParams, setSearchParams] = useSearchParams();
  const { offset, valido } = parsearOffset(searchParams.get("offset"));

  const irAOffset = (nuevoOffset: number) => {
    const siguientes = new URLSearchParams(searchParams);
    if (nuevoOffset <= 0) {
      siguientes.delete("offset");
    } else {
      siguientes.set("offset", String(nuevoOffset));
    }
    setSearchParams(siguientes);
  };

  return {
    offset,
    limite: tamano,
    pagina: Math.floor(offset / tamano) + 1,
    valido,
    irAnterior: () => irAOffset(Math.max(0, offset - tamano)),
    irSiguiente: () => irAOffset(offset + tamano),
    irAlInicio: () => irAOffset(0),
  };
}
