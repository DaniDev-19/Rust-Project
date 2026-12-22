import { z } from "zod";
import { LIMITES } from "@/utils/constantes";
import {
  emailSchema,
  passwordSchema,
  textoRequerido,
} from "@/schemas/comunes";

export const loginSchema = z.object({
  email: emailSchema,
  password: z
    .string()
    .min(1, "La contraseña es obligatoria")
    .max(
      LIMITES.PASSWORD_MAX,
      `La contraseña no puede superar ${LIMITES.PASSWORD_MAX} caracteres`,
    ),
});

export type LoginValues = z.infer<typeof loginSchema>;

export const registroSchema = z
  .object({
    nombre: textoRequerido(LIMITES.NOMBRE_USUARIO, "El nombre"),
    email: emailSchema,
    password: passwordSchema,
    confirmarPassword: z.string().min(1, "Confirma tu contraseña"),
  })
  .refine((datos) => datos.password === datos.confirmarPassword, {
    message: "Las contraseñas no coinciden",
    path: ["confirmarPassword"],
  });

export type RegistroValues = z.infer<typeof registroSchema>;
