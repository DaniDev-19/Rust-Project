import { Suspense, useEffect, useRef } from "react";
import { Outlet, useLocation } from "react-router";
import { CargandoPantalla } from "@/components/ui/CargandoPantalla";
import { Sidebar, SidebarContenido } from "@/components/layout/Sidebar";
import { Topbar } from "@/components/layout/Topbar";
import { useUiStore } from "@/store/ui.store";

export function AppLayout() {
  const menuMovilAbierto = useUiStore((estado) => estado.menuMovilAbierto);
  const cerrarMenu = useUiStore((estado) => estado.cerrarMenu);
  const location = useLocation();
  const dialogoRef = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    cerrarMenu();
  }, [location.pathname, cerrarMenu]);

  useEffect(() => {
    const dialogo = dialogoRef.current;
    if (!dialogo) return;

    if (menuMovilAbierto) {
      if (!dialogo.open) dialogo.showModal();
    } else if (dialogo.open) {
      dialogo.close();
    }
  }, [menuMovilAbierto]);

  return (
    <div className="min-h-screen bg-slate-50">
      <Sidebar />

      <div className="lg:pl-64">
        <Topbar />
        <main className="mx-auto w-full max-w-6xl px-4 py-6 sm:px-6 lg:px-8 lg:py-8">
          <Suspense fallback={<CargandoPantalla completa={false} />}>
            <Outlet />
          </Suspense>
        </main>
      </div>

      <dialog
        ref={dialogoRef}
        aria-label="Menú de navegación"
        onCancel={(evento) => {
          evento.preventDefault();
          cerrarMenu();
        }}
        onClick={(evento) => {
          if (evento.target === dialogoRef.current) cerrarMenu();
        }}
        className="fixed inset-y-0 left-0 right-auto m-0 h-dvh max-h-none w-72 max-w-[85vw] rounded-none border-0 border-r border-slate-200 bg-white p-0 text-slate-900 shadow-xl lg:hidden"
      >
        {menuMovilAbierto && <SidebarContenido onNavegar={cerrarMenu} />}
      </dialog>
    </div>
  );
}
