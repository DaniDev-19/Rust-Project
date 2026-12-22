import { http } from "@/services/http";
import type { PaginacionParams } from "@/types/api";
import type {
  ActualizarProductoInput,
  CrearProductoInput,
  Producto,
} from "@/types/producto";

export const productosService = {
  async listar(params: PaginacionParams = {}): Promise<Producto[]> {
    const { data } = await http.get<Producto[]>("/productos", { params });
    return data;
  },

  async obtener(id: number): Promise<Producto> {
    const { data } = await http.get<Producto>(`/productos/${id}`);
    return data;
  },

  async crear(datos: CrearProductoInput): Promise<Producto> {
    const { data } = await http.post<Producto>("/productos", datos);
    return data;
  },

  async actualizar(id: number, datos: ActualizarProductoInput): Promise<Producto> {
    const { data } = await http.patch<Producto>(`/productos/${id}`, datos);
    return data;
  },

  async eliminar(id: number): Promise<void> {
    await http.delete(`/productos/${id}`);
  },
};
