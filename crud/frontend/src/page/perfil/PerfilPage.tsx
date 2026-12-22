import { CalendarDays, Hash, Mail, ShieldCheck, UserRound } from "lucide-react";
import { EstadoError } from "@/components/errores/EstadoError";
import { Badge } from "@/components/ui/Badge";
import { Card } from "@/components/ui/Card";
import { PageHeader } from "@/components/ui/PageHeader";
import { Skeleton } from "@/components/ui/Skeleton";
import { useSesion } from "@/hooks/useAuth";
import { formatearFecha, iniciales } from "@/utils/format";

export default function PerfilPage() {
  const { data: usuario, isPending, isError, error, refetch } = useSesion();

  if (isPending) {
    return (
      <div>
        <PageHeader
          titulo="Perfil"
          descripcion="Información de tu cuenta y de tu sesión actual."
        />
        <div className="grid gap-6 lg:grid-cols-[1.4fr_1fr]" aria-busy="true">
          <Skeleton className="h-80" />
          <Skeleton className="h-64" />
        </div>
      </div>
    );
  }

  if (isError) {
    return (
      <div>
        <PageHeader
          titulo="Perfil"
          descripcion="Información de tu cuenta y de tu sesión actual."
        />
        <EstadoError error={error} onReintentar={() => void refetch()} />
      </div>
    );
  }

  if (!usuario) {
    return null;
  }

  const datos = [
    { Icono: UserRound, etiqueta: "Nombre", valor: usuario.nombre },
    { Icono: Mail, etiqueta: "Correo electrónico", valor: usuario.email },
    { Icono: Hash, etiqueta: "Identificador", valor: `#${usuario.id}` },
    {
      Icono: CalendarDays,
      etiqueta: "Cuenta creada",
      valor: formatearFecha(usuario.creado_en),
    },
    {
      Icono: CalendarDays,
      etiqueta: "Última actualización",
      valor: formatearFecha(usuario.actualizado_en),
    },
  ];

  return (
    <div>
      <PageHeader
        titulo="Perfil"
        descripcion="Información de tu cuenta y de tu sesión actual."
      />

      <div className="grid gap-6 lg:grid-cols-[1.4fr_1fr]">
        <Card className="p-6">
          <div className="flex flex-col gap-4 border-b border-slate-100 pb-6 sm:flex-row sm:items-center">
            <div
              aria-hidden="true"
              className="flex size-16 shrink-0 items-center justify-center rounded-2xl bg-blue-600 text-xl font-semibold text-white shadow-sm"
            >
              {iniciales(usuario.nombre)}
            </div>
            <div className="min-w-0">
              <h2 className="truncate text-lg font-semibold text-slate-900">
                {usuario.nombre}
              </h2>
              <p className="truncate text-sm text-slate-500">{usuario.email}</p>
              <div className="mt-2">
                <Badge variante="exito">Sesión activa</Badge>
              </div>
            </div>
          </div>

          <dl className="mt-6 grid gap-5 sm:grid-cols-2">
            {datos.map(({ Icono, etiqueta, valor }) => (
              <div key={etiqueta} className="flex items-start gap-3">
                <div className="mt-0.5 flex size-9 shrink-0 items-center justify-center rounded-lg bg-slate-100 text-slate-500">
                  <Icono className="size-4" aria-hidden="true" />
                </div>
                <div className="min-w-0">
                  <dt className="text-xs font-medium uppercase tracking-wide text-slate-400">
                    {etiqueta}
                  </dt>
                  <dd className="mt-0.5 break-words text-sm font-medium text-slate-800">
                    {valor}
                  </dd>
                </div>
              </div>
            ))}
          </dl>
        </Card>

        <Card className="p-6">
          <div className="flex items-center gap-3">
            <div className="flex size-10 items-center justify-center rounded-xl bg-emerald-50 text-emerald-600">
              <ShieldCheck className="size-5" aria-hidden="true" />
            </div>
            <div>
              <h2 className="text-base font-semibold text-slate-900">
                Seguridad de la sesión
              </h2>
              <p className="text-xs text-slate-500">
                Protegida con cookies HttpOnly y CSRF
              </p>
            </div>
          </div>

          <ul className="mt-5 space-y-4 text-sm text-slate-600">
            <li className="flex gap-3">
              <span
                aria-hidden="true"
                className="mt-2 size-1.5 shrink-0 rounded-full bg-blue-500"
              />
              <span>
                Tu sesión viaja en una cookie <strong>HttpOnly</strong>, por lo
                que JavaScript no puede leer el token de acceso.
              </span>
            </li>
            <li className="flex gap-3">
              <span
                aria-hidden="true"
                className="mt-2 size-1.5 shrink-0 rounded-full bg-blue-500"
              />
              <span>
                Las acciones de escritura están protegidas con un token{" "}
                <strong>CSRF</strong> que solo vive en memoria.
              </span>
            </li>
            <li className="flex gap-3">
              <span
                aria-hidden="true"
                className="mt-2 size-1.5 shrink-0 rounded-full bg-blue-500"
              />
              <span>
                No se guarda ningún token en <code>localStorage</code> ni en{" "}
                <code>sessionStorage</code>.
              </span>
            </li>
          </ul>
        </Card>
      </div>
    </div>
  );
}
