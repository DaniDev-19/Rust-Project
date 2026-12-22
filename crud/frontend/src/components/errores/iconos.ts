import {
  CircleAlert,
  FileWarning,
  Gauge,
  LockKeyhole,
  SearchX,
  ServerCrash,
  ShieldAlert,
  TimerOff,
  WifiOff,
  type LucideIcon,
} from "lucide-react";
import type { TipoError } from "@/utils/errores";

export const ICONOS_ERROR: Record<TipoError, LucideIcon> = {
  solicitud: FileWarning,
  "no-autorizado": LockKeyhole,
  prohibido: ShieldAlert,
  "no-encontrado": SearchX,
  timeout: TimerOff,
  conflicto: CircleAlert,
  "demasiadas-solicitudes": Gauge,
  servidor: ServerCrash,
  conexion: WifiOff,
  desconocido: CircleAlert,
};
