import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Link, useNavigate } from "react-router";
import { toast } from "sonner";
import { Alerta } from "@/components/ui/Alerta";
import { Button } from "@/components/ui/Button";
import { Field } from "@/components/ui/Field";
import { Input } from "@/components/ui/Input";
import { useRegistro } from "@/hooks/useAuth";
import { registroSchema, type RegistroValues } from "@/schemas/auth.schema";
import { LIMITES } from "@/utils/constantes";
import { esApiError, mensajeError } from "@/utils/errores";

const CAMPOS = ["nombre", "email", "password", "confirmarPassword"] as const;

export function RegistroForm() {
  const registro = useRegistro();
  const navigate = useNavigate();

  const {
    register,
    handleSubmit,
    setError,
    formState: { errors },
  } = useForm<RegistroValues>({
    resolver: zodResolver(registroSchema),
    defaultValues: {
      nombre: "",
      email: "",
      password: "",
      confirmarPassword: "",
    },
  });

  const onSubmit = async (valores: RegistroValues) => {
    try {
      await registro.mutateAsync({
        nombre: valores.nombre,
        email: valores.email,
        password: valores.password,
      });
      toast.success("Cuenta creada. Ya tienes la sesión iniciada.");
      navigate("/notas", { replace: true });
    } catch (error) {
      if (esApiError(error) && error.status === 409) {
        setError("email", { message: error.message });
      } else if (
        esApiError(error) &&
        error.campo &&
        (CAMPOS as readonly string[]).includes(error.campo)
      ) {
        const campo = error.campo as (typeof CAMPOS)[number];
        setError(campo, { message: error.message });
      } else {
        setError("root", { message: mensajeError(error) });
      }
    }
  };

  return (
    <form onSubmit={handleSubmit(onSubmit)} noValidate className="space-y-4">
      {errors.root?.message && (
        <Alerta variante="error">{errors.root.message}</Alerta>
      )}

      <Field id="registro-nombre" etiqueta="Nombre" error={errors.nombre?.message}>
        <Input
          id="registro-nombre"
          type="text"
          autoComplete="name"
          placeholder="Tu nombre"
          maxLength={LIMITES.NOMBRE_USUARIO}
          invalido={Boolean(errors.nombre)}
          aria-describedby={errors.nombre ? "registro-nombre-error" : undefined}
          {...register("nombre")}
        />
      </Field>

      <Field id="registro-email" etiqueta="Correo electrónico" error={errors.email?.message}>
        <Input
          id="registro-email"
          type="email"
          autoComplete="email"
          placeholder="tu@ejemplo.com"
          invalido={Boolean(errors.email)}
          aria-describedby={errors.email ? "registro-email-error" : undefined}
          {...register("email")}
        />
      </Field>

      <Field
        id="registro-password"
        etiqueta="Contraseña"
        error={errors.password?.message}
        ayuda={`Entre ${LIMITES.PASSWORD_MIN} y ${LIMITES.PASSWORD_MAX} caracteres.`}
      >
        <Input
          id="registro-password"
          type="password"
          autoComplete="new-password"
          placeholder="••••••••"
          maxLength={LIMITES.PASSWORD_MAX}
          invalido={Boolean(errors.password)}
          aria-describedby={
            errors.password ? "registro-password-error" : "registro-password-ayuda"
          }
          {...register("password")}
        />
      </Field>

      <Field
        id="registro-confirmar"
        etiqueta="Confirmar contraseña"
        error={errors.confirmarPassword?.message}
      >
        <Input
          id="registro-confirmar"
          type="password"
          autoComplete="new-password"
          placeholder="Repite la contraseña"
          maxLength={LIMITES.PASSWORD_MAX}
          invalido={Boolean(errors.confirmarPassword)}
          aria-describedby={
            errors.confirmarPassword ? "registro-confirmar-error" : undefined
          }
          {...register("confirmarPassword")}
        />
      </Field>

      <Button type="submit" className="w-full" cargando={registro.isPending}>
        Crear cuenta
      </Button>

      <p className="text-center text-sm text-slate-500">
        ¿Ya tienes cuenta?{" "}
        <Link
          to="/login"
          className="font-medium text-blue-600 hover:text-blue-700 hover:underline"
        >
          Inicia sesión
        </Link>
      </p>
    </form>
  );
}
