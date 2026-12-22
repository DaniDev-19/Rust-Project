import { Component, type ErrorInfo, type ReactNode } from "react";
import { PaginaError } from "@/components/errores/PaginaError";

interface ErrorBoundaryProps {
  children: ReactNode;
}

interface ErrorBoundaryState {
  error: unknown;
}

/** Red de seguridad global: errores de render fuera del router -> pantalla 500. */
export class ErrorBoundary extends Component<
  ErrorBoundaryProps,
  ErrorBoundaryState
> {
  state: ErrorBoundaryState = { error: null };

  static getDerivedStateFromError(error: unknown): ErrorBoundaryState {
    return { error };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error("Error no controlado en la interfaz:", error, info.componentStack);
  }

  render() {
    if (this.state.error !== null) {
      return (
        <PaginaError
          error={this.state.error}
          pantallaCompleta
          onReintentar={() => window.location.reload()}
        />
      );
    }
    return this.props.children;
  }
}
