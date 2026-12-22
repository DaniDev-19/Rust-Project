import type { ComponentPropsWithRef } from "react";
import { clasesCampo } from "@/components/ui/estilos";
import { cn } from "@/utils/cn";

interface InputProps extends ComponentPropsWithRef<"input"> {
  invalido?: boolean;
}

export function Input({ className, invalido, ...props }: InputProps) {
  return (
    <input
      aria-invalid={invalido || undefined}
      className={cn(clasesCampo, className)}
      {...props}
    />
  );
}
