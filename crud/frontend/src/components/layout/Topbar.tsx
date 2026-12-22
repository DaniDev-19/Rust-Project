import { Menu } from "lucide-react";
import { Button } from "@/components/ui/Button";
import { Marca } from "@/components/layout/Marca";
import { useUiStore } from "@/store/ui.store";

export function Topbar() {
  const abrirMenu = useUiStore((estado) => estado.abrirMenu);

  return (
    <header className="sticky top-0 z-20 flex h-16 items-center gap-2 border-b border-slate-200 bg-white/90 px-3 backdrop-blur sm:px-4 lg:hidden">
      <Button
        variante="fantasma"
        tamano="icono"
        onClick={abrirMenu}
        aria-label="Abrir menú de navegación"
      >
        <Menu className="size-5" aria-hidden="true" />
      </Button>
      <Marca />
    </header>
  );
}
