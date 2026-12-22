import { LoginForm } from "@/components/auth/LoginForm";

export default function LoginPage() {
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-xl font-semibold tracking-tight text-slate-900">
          Iniciar sesión
        </h1>
        <p className="mt-1 text-sm text-slate-500">
          Accede para gestionar tus notas y productos.
        </p>
      </div>
      <LoginForm />
    </div>
  );
}
