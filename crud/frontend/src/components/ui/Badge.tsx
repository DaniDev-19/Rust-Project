import type { ReactNode } from "react";
import { cn } from "@/utils/cn";

type VarianteBadge = "neutro" | "exito" | "aviso" | "peligro" | "info";

const VARIANTES: Record<VarianteBadge, string> = {
  neutro: "bg-slate-100 text-slate-600",
  exito: "bg-emerald-50 text-emerald-700 ring-1 ring-inset ring-emerald-600/15",
  aviso: "bg-amber-50 text-amber-700 ring-1 ring-inset ring-amber-600/15",
  peligro: "bg-red-50 text-red-700 ring-1 ring-inset ring-red-600/15",
  info: "bg-blue-50 text-blue-700 ring-1 ring-inset ring-blue-600/15",
};

interface BadgeProps {
  variante?: VarianteBadge;
  children: ReactNode;
  className?: string;
}

export function Badge({
  variante = "neutro",
  children,
  className,
}: BadgeProps) {
  return (
    <span
      className={cn(
        "inline-flex items-center rounded-full px-2 py-0.5 text-xs font-medium",
        VARIANTES[variante],
        className,
      )}
    >
      {children}
    </span>
  );
}
