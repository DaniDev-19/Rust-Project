import { create } from "zustand";

interface UiState {
  menuMovilAbierto: boolean;
  abrirMenu: () => void;
  cerrarMenu: () => void;
}

/** Estado de UI puramente visual (nada sensible se guarda en el store). */
export const useUiStore = create<UiState>((set) => ({
  menuMovilAbierto: false,
  abrirMenu: () => set({ menuMovilAbierto: true }),
  cerrarMenu: () => set({ menuMovilAbierto: false }),
}));
