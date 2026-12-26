import { invoke, isTauri } from "@tauri-apps/api/core";
import type { Snippet, SnippetInput } from "../types/snippet";

function requireTauri() {
  if (!isTauri()) {
    throw new Error(
      "Esta aplicacion necesita el entorno Tauri. Ejecutala con \"npm run tauri dev\", no desde un navegador normal.",
    );
  }
}

export const snippetsApi = {
  list: () => {
    requireTauri();
    return invoke<Snippet[]>("list_snippets");
  },
  copy: (id: string) => {
    requireTauri();
    return invoke<void>("copy_snippet", { id });
  },
  create: (input: SnippetInput) => {
    requireTauri();
    return invoke<Snippet>("create_snippet", { input });
  },
  update: (id: string, input: SnippetInput) => {
    requireTauri();
    return invoke<Snippet>("update_snippet", { id, input });
  },
  duplicate: (id: string) => {
    requireTauri();
    return invoke<Snippet>("duplicate_snippet", { id });
  },
  togglePinned: (id: string) => {
    requireTauri();
    return invoke<Snippet>("toggle_pinned", { id });
  },
  remove: (id: string) => {
    requireTauri();
    return invoke<void>("delete_snippet", { id });
  },
};
