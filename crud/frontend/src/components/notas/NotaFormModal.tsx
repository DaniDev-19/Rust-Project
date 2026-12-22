import { useEffect } from "react";
import { useForm, useWatch } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";
import { Alerta } from "@/components/ui/Alerta";
import { Button } from "@/components/ui/Button";
import { Field } from "@/components/ui/Field";
import { Input } from "@/components/ui/Input";
import { Modal } from "@/components/ui/Modal";
import { Textarea } from "@/components/ui/Textarea";
import { useActualizarNota, useCrearNota } from "@/hooks/useNotas";
import { notaSchema, type NotaValues } from "@/schemas/nota.schema";
import type { ActualizarNotaInput, Nota } from "@/types/nota";
import { LIMITES } from "@/utils/constantes";
import { esApiError, mensajeError } from "@/utils/errores";

interface NotaFormModalProps {
  abierto: boolean;
  nota: Nota | null;
  onCerrar: () => void;
}

export function NotaFormModal({ abierto, nota, onCerrar }: NotaFormModalProps) {
  const crear = useCrearNota();
  const actualizar = useActualizarNota();
  const cargando = crear.isPending || actualizar.isPending;

  const {
    register,
    handleSubmit,
    reset,
    control,
    setError,
    clearErrors,
    formState: { errors },
  } = useForm<NotaValues>({
    resolver: zodResolver(notaSchema),
    defaultValues: { titulo: "", contenido: "" },
  });

  useEffect(() => {
    if (!abierto) return;
    clearErrors("root");
    reset({
      titulo: nota?.titulo ?? "",
      contenido: nota?.contenido ?? "",
    });
  }, [abierto, nota, reset, clearErrors]);

  const contenidoActual = useWatch({ control, name: "contenido" }) ?? "";

  const onSubmit = async (valores: NotaValues) => {
    try {
      if (nota) {
        // PATCH parcial: solo se envían los campos que cambiaron.
        const datos: ActualizarNotaInput = {};
        if (valores.titulo !== nota.titulo) datos.titulo = valores.titulo;
        if (valores.contenido !== nota.contenido) datos.contenido = valores.contenido;

        if (Object.keys(datos).length === 0) {
          toast.info("No hay cambios que guardar");
          onCerrar();
          return;
        }

        await actualizar.mutateAsync({ id: nota.id, datos });
        toast.success("Nota actualizada");
      } else {
        await crear.mutateAsync({
          titulo: valores.titulo,
          contenido: valores.contenido,
        });
        toast.success("Nota creada");
      }
      onCerrar();
    } catch (error) {
      if (
        esApiError(error) &&
        (error.campo === "titulo" || error.campo === "contenido")
      ) {
        setError(error.campo, { message: error.message });
      } else {
        setError("root", { message: mensajeError(error) });
      }
    }
  };

  return (
    <Modal
      abierto={abierto}
      onCerrar={onCerrar}
      titulo={nota ? "Editar nota" : "Nueva nota"}
      descripcion={
        nota
          ? "Modifica los campos que quieras y guarda los cambios."
          : "Escribe un título y, si quieres, añade contenido."
      }
    >
      <form onSubmit={handleSubmit(onSubmit)} noValidate className="space-y-4">
        {errors.root?.message && (
          <Alerta variante="error">{errors.root.message}</Alerta>
        )}

        <Field id="nota-titulo" etiqueta="Título" error={errors.titulo?.message}>
          <Input
            id="nota-titulo"
            type="text"
            autoFocus
            placeholder="Título de la nota"
            maxLength={LIMITES.TITULO_NOTA}
            invalido={Boolean(errors.titulo)}
            aria-describedby={errors.titulo ? "nota-titulo-error" : undefined}
            {...register("titulo")}
          />
        </Field>

        <Field
          id="nota-contenido"
          etiqueta="Contenido"
          error={errors.contenido?.message}
          contador={`${contenidoActual.length}/${LIMITES.CONTENIDO_NOTA}`}
        >
          <Textarea
            id="nota-contenido"
            rows={6}
            placeholder="Escribe el contenido de la nota…"
            maxLength={LIMITES.CONTENIDO_NOTA}
            invalido={Boolean(errors.contenido)}
            aria-describedby={
              errors.contenido ? "nota-contenido-error" : undefined
            }
            {...register("contenido")}
          />
        </Field>

        <div className="flex justify-end gap-2 pt-1">
          <Button variante="secundario" onClick={onCerrar} disabled={cargando}>
            Cancelar
          </Button>
          <Button type="submit" cargando={cargando}>
            {nota ? "Guardar cambios" : "Crear nota"}
          </Button>
        </div>
      </form>
    </Modal>
  );
}
