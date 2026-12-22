export interface Usuario {
  id: number;
  nombre: string;
  email: string;
  creado_en: string;
  actualizado_en: string;
}

/** Respuesta de login y registro (el JWT viaja solo en la cookie HttpOnly). */
export interface RespuestaSesion {
  usuario: Usuario;
  expira_en: string;
  csrf_token: string;
}

export interface RespuestaCsrf {
  csrf_token: string;
}

export interface CredencialesLogin {
  email: string;
  password: string;
}

export interface DatosRegistro {
  nombre: string;
  email: string;
  password: string;
}
