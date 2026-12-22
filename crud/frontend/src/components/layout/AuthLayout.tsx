import { Suspense } from "react";
import { Outlet } from "react-router";
import { CargandoPantalla } from "@/components/ui/CargandoPantalla";
import { Marca } from "@/components/layout/Marca";

export function AuthLayout() {
  return (
    <div className="flex min-h-screen flex-col items-center justify-center bg-slate-50 px-4 py-10">
      <div className="mb-8">
        <Marca />
      </div>
      <main className="w-full max-w-md rounded-2xl border border-slate-200 bg-white p-6 shadow-sm sm:p-8">
        <Suspense fallback={<CargandoPantalla completa={false} />}>
          <Outlet />
        </Suspense>
      </main>
      <p className="mt-6 text-xs text-slate-400">
        API en Rust · Sesión segura con cookies HttpOnly
      </p>
    </div>
  );
}
