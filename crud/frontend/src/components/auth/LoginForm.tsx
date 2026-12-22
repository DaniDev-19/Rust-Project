import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Link, useLocation, useNavigate, useSearchParams } from "react-router";
import { toast } from "sonner";
import { Alerta } from "@/components/ui/Alerta";
import { Button } from "@/components/ui/Button";
import { Field } from "@/components/ui/Field";
import { Input } from "@/components/ui/Input";
import { useLogin } from "@/hooks/useAuth";
import { loginSchema, type LoginValues } from "@/schemas/auth.schema";
import { esApiError, mensajeError } from "@/utils/errores";
import { rutaInternaDesdeEstado } from "@/utils/navegacion";

export function LoginForm() {
  const login = useLogin();
  const navigate = useNavigate();
  const location = useLocation();
  const [searchParams] = useSearchParams();
  const sesionExpirada = searchParams.get("motivo") === "sesion-expirada";

  const {
    register,
    handleSubmit,
    setError,
    formState: { errors },
  } = useForm<LoginValues>({
    resolver: zodResolver(loginSchema),
    defaultValues: { email: "", password: "" },
  });

  const onSubmit = async (valores: LoginValues) => {
    try {
      await login.mutateAsync(valores);
      toast.success("Bienvenido de nuevo");
      navigate(rutaInternaDesdeEstado(location.state), { replace: true });
    } catch (error) {
      if (
        esApiError(error) &&
        error.campo &&
        (error.campo === "email" || error.campo === "password")
      ) {
        setError(error.campo, { message: error.message });
      } else {
        setError("root", { message: mensajeError(error) });
      }
    }
  };

  return (
    <form onSubmit={handleSubmit(onSubmit)} noValidate className="space-y-4">
      {sesionExpirada && (
        <Alerta variante="info">
          Tu sesión ha expirado. Inicia sesión de nuevo para continuar.
        </Alerta>
      )}

      {errors.root?.message && (
        <Alerta variante="error">{errors.root.message}</Alerta>
      )}

      <Field id="login-email" etiqueta="Correo electrónico" error={errors.email?.message}>
        <Input
          id="login-email"
          type="email"
          autoComplete="email"
          placeholder="tu@ejemplo.com"
          invalido={Boolean(errors.email)}
          aria-describedby={errors.email ? "login-email-error" : undefined}
          {...register("email")}
        />
      </Field>

      <Field
        id="login-password"
        etiqueta="Contraseña"
        error={errors.password?.message}
      >
        <Input
          id="login-password"
          type="password"
          autoComplete="current-password"
          placeholder="••••••••"
          invalido={Boolean(errors.password)}
          aria-describedby={errors.password ? "login-password-error" : undefined}
          {...register("password")}
        />
      </Field>

      <Button type="submit" className="w-full" cargando={login.isPending}>
        Iniciar sesión
      </Button>

      <p className="text-center text-sm text-slate-500">
        ¿No tienes cuenta?{" "}
        <Link
          to="/registro"
          className="font-medium text-blue-600 hover:text-blue-700 hover:underline"
        >
          Créala gratis
        </Link>
      </p>
    </form>
  );
}
