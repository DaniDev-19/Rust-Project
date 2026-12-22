import { useQuery } from "@tanstack/react-query";
import { saludService } from "@/services/salud.service";

export function useSalud() {
  return useQuery({
    queryKey: ["salud"],
    queryFn: () => saludService.estado(),
    staleTime: 60_000,
    retry: false,
  });
}
