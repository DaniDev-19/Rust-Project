/**
 * Devuelve una ruta interna segura guardada en `location.state.from`.
 * Evita redirecciones abiertas a dominios externos (`//evil.com`, `https://...`).
 */
export function rutaInternaDesdeEstado(
  state: unknown,
  porDefecto = "/notas",
): string {
  if (state && typeof state === "object" && "from" in state) {
    const from = (state as { from?: unknown }).from;
    if (
      typeof from === "string" &&
      from.startsWith("/") &&
      !from.startsWith("//") &&
      !from.startsWith("/login") &&
      !from.startsWith("/registro")
    ) {
      return from;
    }
  }
  return porDefecto;
}
