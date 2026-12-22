import { http } from "@/services/http";

export interface EstadoSalud {
  estado: string;
  base_datos: string;
}

export const saludService = {
  async estado(): Promise<EstadoSalud> {
    const { data } = await http.get<EstadoSalud>("/health");
    return data;
  },
};
