export interface Nota {
  id: number;
  titulo: string;
  contenido: string;
  archivada: boolean;
  creado_en: string;
  actualizado_en: string;
}

export interface CrearNotaInput {
  titulo: string;
  contenido?: string;
}

export interface ActualizarNotaInput {
  titulo?: string;
  contenido?: string;
  archivada?: boolean;
}
