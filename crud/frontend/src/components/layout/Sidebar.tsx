import { NavLink, useNavigate } from "react-router";
import { LogOut, Package, StickyNote, UserRound } from "lucide-react";
import { toast } from "sonner";
import { Button } from "@/components/ui/Button";
import { Marca } from "@/components/layout/Marca";
import { useCerrarSesion, useSesion } from "@/hooks/useAuth";
import { useSalud } from "@/hooks/useSalud";
import { cn } from "@/utils/cn";
import { mensajeError } from "@/utils/errores";
import { iniciales } from "@/utils/format";

const ENLACES = [
  { a: "/notas", etiqueta: "Notas", Icono: StickyNote },
  { a: "/productos", etiqueta: "Productos", Icono: Package },
  { a: "/perfil", etiqueta: "Perfil", Icono: UserRound },
] as const;

interface SidebarContenidoProps {
  onNavegar?: () => void;
}

export function SidebarContenido({ onNavegar }: SidebarContenidoProps) {
  const { data: usuario } = useSesion();
  const salud = useSalud();
  const cerrarSesion = useCerrarSesion();
  const navigate = useNavigate();

  const manejarLogout = () => {
    cerrarSesion.mutate(undefined, {
      onSuccess: () => {
        toast.success("Sesión cerrada");
        navigate("/login", { replace: true });
      },
      onError: (error) => {
        toast.error(mensajeError(error));
      },
    });
  };

  const estadoApi = salud.isSuccess
    ? "API conectada"
    : salud.isError
      ? "API sin conexión"
      : "Comprobando API…";

  return (
    <div className="flex h-full flex-col">
      <div className="flex h-16 items-center border-b border-slate-200 px-5">
        <Marca />
      </div>

      <nav
        aria-label="Navegación principal"
        className="flex-1 space-y-1 px-3 py-4"
      >
        {ENLACES.map(({ a, etiqueta, Icono }) => (
          <NavLink
            key={a}
            to={a}
            onClick={onNavegar}
            className={({ isActive }) =>
              cn(
                "flex items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-blue-500/40",
                isActive
                  ? "bg-blue-50 text-blue-700"
                  : "text-slate-600 hover:bg-slate-100 hover:text-slate-900",
              )
            }
          >
            <Icono className="size-4.5" aria-hidden="true" />
            {etiqueta}
          </NavLink>
        ))}
      </nav>

      <div className="space-y-3 border-t border-slate-200 p-4">
        <p className="flex items-center gap-2 text-xs text-slate-500">
          <span
            aria-hidden="true"
            className={cn(
              "size-2 rounded-full",
              salud.isSuccess
                ? "bg-emerald-500"
                : salud.isError
                  ? "bg-red-500"
                  : "animate-pulse bg-slate-300",
            )}
          />
          {estadoApi}
        </p>

        <div className="flex items-center gap-3">
          <div
            aria-hidden="true"
            className="flex size-9 shrink-0 items-center justify-center rounded-full bg-slate-100 text-xs font-semibold text-slate-600"
          >
            {iniciales(usuario?.nombre ?? "")}
          </div>
          <div className="min-w-0 flex-1">
            <p className="truncate text-sm font-medium text-slate-800">
              {usuario?.nombre ?? "—"}
            </p>
            <p className="truncate text-xs text-slate-500">
              {usuario?.email ?? ""}
            </p>
          </div>
          <Button
            variante="fantasma"
            tamano="iconoSm"
            onClick={manejarLogout}
            cargando={cerrarSesion.isPending}
            aria-label="Cerrar sesión"
            title="Cerrar sesión"
          >
            <LogOut className="size-4" aria-hidden="true" />
          </Button>
        </div>
      </div>
    </div>
  );
}

export function Sidebar() {
  return (
    <aside className="fixed inset-y-0 left-0 z-30 hidden w-64 border-r border-slate-200 bg-white lg:block">
      <SidebarContenido />
    </aside>
  );
}
