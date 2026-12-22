import type { ComponentPropsWithRef } from "react";
import { clasesCampo } from "@/components/ui/estilos";
import { cn } from "@/utils/cn";

interface TextareaProps extends ComponentPropsWithRef<"textarea"> {
  invalido?: boolean;
}

export function Textarea({ className, invalido, ...props }: TextareaProps) {
  return (
    <textarea
      aria-invalid={invalido || undefined}
      className={cn(clasesCampo, "min-h-28 resize-y", className)}
      {...props}
    />
  );
}
