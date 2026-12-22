import { Link } from "react-router";
import { NotebookTabs } from "lucide-react";

export function Marca() {
  return (
    <Link
      to="/"
      className="inline-flex items-center gap-2.5 rounded-lg focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-blue-500/40 focus-visible:ring-offset-2"
    >
      <span className="flex size-8 items-center justify-center rounded-lg bg-blue-600 text-white shadow-xs">
        <NotebookTabs className="size-4.5" aria-hidden="true" />
      </span>
      <span className="text-base font-semibold tracking-tight text-slate-900">
        Gestor
      </span>
    </Link>
  );
}
