import type { ReactNode } from "react";
import { CircleAlert, Info } from "lucide-react";
import { cn } from "@/utils/cn";

interface AlertaProps {
  variante?: "error" | "info";
  children: ReactNode;
  className?: string;
}

export function Alerta({
  variante = "error",
  children,
  className,
}: AlertaProps) {
  const Icono = variante === "error" ? CircleAlert : Info;
  return (
    <div
      role={variante === "error" ? "alert" : "status"}
      className={cn(
        "flex items-start gap-2.5 rounded-lg border px-3.5 py-2.5 text-sm",
        variante === "error"
          ? "border-red-200 bg-red-50 text-red-700"
          : "border-blue-200 bg-blue-50 text-blue-700",
        className,
      )}
    >
      <Icono className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
      <div>{children}</div>
    </div>
  );
}
