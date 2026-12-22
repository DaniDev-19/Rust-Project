import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import { ErrorBoundary } from "@/components/errores/ErrorBoundary";
import { AppProviders } from "@/providers/AppProviders";

const raiz = document.getElementById("root");
if (!raiz) {
  throw new Error("No se encontró el elemento #root para montar la aplicación");
}

createRoot(raiz).render(
  <StrictMode>
    <ErrorBoundary>
      <AppProviders />
    </ErrorBoundary>
  </StrictMode>,
);
