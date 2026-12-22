import { http, actualizarCsrf, limpiarCsrf } from "@/services/http";
import type {
  CredencialesLogin,
  DatosRegistro,
  RespuestaSesion,
  Usuario,
} from "@/types/auth";

export const authService = {
  async perfil(): Promise<Usuario> {
    const { data } = await http.get<Usuario>("/auth/perfil");
    return data;
  },

  async login(datos: CredencialesLogin): Promise<RespuestaSesion> {
    const { data } = await http.post<RespuestaSesion>("/auth/login", datos);
    actualizarCsrf(data.csrf_token);
    return data;
  },

  async registro(datos: DatosRegistro): Promise<RespuestaSesion> {
    const { data } = await http.post<RespuestaSesion>("/auth/registro", datos);
    actualizarCsrf(data.csrf_token);
    return data;
  },

  async logout(): Promise<void> {
    await http.post("/auth/logout");
    limpiarCsrf();
  },
};
