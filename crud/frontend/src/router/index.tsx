import type { ComponentType } from "react";
import { createBrowserRouter, Navigate } from "react-router";
import { AuthLayout } from "@/components/layout/AuthLayout";
import { AppLayout } from "@/components/layout/AppLayout";
import { PaginaError } from "@/components/errores/PaginaError";
import { RouteErrorPage } from "@/components/errores/RouteErrorPage";
import { GuestOnly, RequireAuth } from "@/router/guardas";
import { RootLayout } from "@/router/RootLayout";

/** Envuelve una página lazy para que React Router cargue su chunk al entrar. */
function paginaLazy(cargar: () => Promise<{ default: ComponentType }>) {
  return async () => {
    const { default: Component } = await cargar();
    return { Component };
  };
}

export const router = createBrowserRouter([
  {
    element: <RootLayout />,
    errorElement: <RouteErrorPage pantallaCompleta />,
    children: [
      {
        element: <GuestOnly />,
        children: [
          {
            element: <AuthLayout />,
            children: [
              {
                path: "/login",
                lazy: paginaLazy(() => import("@/page/auth/LoginPage")),
              },
              {
                path: "/registro",
                lazy: paginaLazy(() => import("@/page/auth/RegistroPage")),
              },
            ],
          },
        ],
      },
      {
        element: <RequireAuth />,
        children: [
          {
            element: <AppLayout />,
            children: [
              {
                // Errores de una página protegida se muestran dentro del layout.
                errorElement: <RouteErrorPage />,
                children: [
                  {
                    index: true,
                    element: <Navigate to="/notas" replace />,
                  },
                  {
                    path: "notas",
                    lazy: paginaLazy(() => import("@/page/notas/NotasPage")),
                  },
                  {
                    path: "productos",
                    lazy: paginaLazy(
                      () => import("@/page/productos/ProductosPage"),
                    ),
                  },
                  {
                    path: "perfil",
                    lazy: paginaLazy(() => import("@/page/perfil/PerfilPage")),
                  },
                ],
              },
            ],
          },
        ],
      },
      {
        path: "*",
        element: <PaginaError status={404} pantallaCompleta />,
      },
    ],
  },
]);
