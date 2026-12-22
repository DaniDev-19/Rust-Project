import { http } from "@/services/http";
import type { PaginacionParams } from "@/types/api";
import type {
  ActualizarNotaInput,
  CrearNotaInput,
  Nota,
} from "@/types/nota";

export const notasService = {
  async listar(params: PaginacionParams = {}): Promise<Nota[]> {
    const { data } = await http.get<Nota[]>("/notas", { params });
    return data;
  },

  async obtener(id: number): Promise<Nota> {
    const { data } = await http.get<Nota>(`/notas/${id}`);
    return data;
  },

  async crear(datos: CrearNotaInput): Promise<Nota> {
    const { data } = await http.post<Nota>("/notas", datos);
    return data;
  },

  async actualizar(id: number, datos: ActualizarNotaInput): Promise<Nota> {
    const { data } = await http.patch<Nota>(`/notas/${id}`, datos);
    return data;
  },

  async eliminar(id: number): Promise<void> {
    await http.delete(`/notas/${id}`);
  },
};
