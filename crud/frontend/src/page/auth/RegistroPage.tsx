import { RegistroForm } from "@/components/auth/RegistroForm";

export default function RegistroPage() {
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-xl font-semibold tracking-tight text-slate-900">
          Crear cuenta
        </h1>
        <p className="mt-1 text-sm text-slate-500">
          Empieza a organizar tus notas y productos en segundos.
        </p>
      </div>
      <RegistroForm />
    </div>
  );
}
