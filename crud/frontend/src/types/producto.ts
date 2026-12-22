export interface Producto {
  id: number;
  nombre: string;
  sku: string;
  precio_centavos: number;
  stock: number;
  activo: boolean;
  creado_en: string;
  actualizado_en: string;
}

export interface CrearProductoInput {
  nombre: string;
  sku: string;
  precio_centavos?: number;
  stock?: number;
}

export interface ActualizarProductoInput {
  nombre?: string;
  sku?: string;
  precio_centavos?: number;
  stock?: number;
  activo?: boolean;
}
