import { useEffect } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";
import { Alerta } from "@/components/ui/Alerta";
import { Button } from "@/components/ui/Button";
import { Field } from "@/components/ui/Field";
import { Input } from "@/components/ui/Input";
import { Modal } from "@/components/ui/Modal";
import { useActualizarProducto, useCrearProducto } from "@/hooks/useProductos";
import {
  productoSchema,
  type ProductoValues,
} from "@/schemas/producto.schema";
import type { ActualizarProductoInput, Producto } from "@/types/producto";
import { LIMITES } from "@/utils/constantes";
import { esApiError, mensajeError } from "@/utils/errores";
import {
  formatearPrecioInput,
  parsearPrecioACentavos,
} from "@/utils/format";

interface ProductoFormModalProps {
  abierto: boolean;
  producto: Producto | null;
  onCerrar: () => void;
}

export function ProductoFormModal({
  abierto,
  producto,
  onCerrar,
}: ProductoFormModalProps) {
  const crear = useCrearProducto();
  const actualizar = useActualizarProducto();
  const cargando = crear.isPending || actualizar.isPending;

  const {
    register,
    handleSubmit,
    reset,
    setError,
    clearErrors,
    formState: { errors },
  } = useForm<ProductoValues>({
    resolver: zodResolver(productoSchema),
    defaultValues: { nombre: "", sku: "", precio: "", stock: "" },
  });

  useEffect(() => {
    if (!abierto) return;
    clearErrors("root");
    reset({
      nombre: producto?.nombre ?? "",
      sku: producto?.sku ?? "",
      precio: producto ? formatearPrecioInput(producto.precio_centavos) : "",
      stock: producto ? String(producto.stock) : "",
    });
  }, [abierto, producto, reset, clearErrors]);

  const onSubmit = async (valores: ProductoValues) => {
    const precioCentavos = parsearPrecioACentavos(valores.precio);
    if (precioCentavos === null) {
      setError("precio", { message: "Ingresa un precio válido." });
      return;
    }
    const stock = Number(valores.stock);

    try {
      if (producto) {
        // PATCH parcial: solo se envían los campos que cambiaron.
        const datos: ActualizarProductoInput = {};
        if (valores.nombre !== producto.nombre) datos.nombre = valores.nombre;
        if (valores.sku !== producto.sku) datos.sku = valores.sku;
        if (precioCentavos !== producto.precio_centavos) {
          datos.precio_centavos = precioCentavos;
        }
        if (stock !== producto.stock) datos.stock = stock;

        if (Object.keys(datos).length === 0) {
          toast.info("No hay cambios que guardar");
          onCerrar();
          return;
        }

        await actualizar.mutateAsync({ id: producto.id, datos });
        toast.success("Producto actualizado");
      } else {
        await crear.mutateAsync({
          nombre: valores.nombre,
          sku: valores.sku,
          precio_centavos: precioCentavos,
          stock,
        });
        toast.success("Producto creado");
      }
      onCerrar();
    } catch (error) {
      if (esApiError(error) && error.status === 409) {
        setError("sku", { message: error.message });
      } else if (esApiError(error) && error.campo === "precio_centavos") {
        setError("precio", { message: error.message });
      } else if (
        esApiError(error) &&
        (error.campo === "nombre" ||
          error.campo === "sku" ||
          error.campo === "stock")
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
      titulo={producto ? "Editar producto" : "Nuevo producto"}
      descripcion={
        producto
          ? "Modifica los campos que quieras y guarda los cambios."
          : "Completa los datos del producto. El SKU debe ser único."
      }
    >
      <form onSubmit={handleSubmit(onSubmit)} noValidate className="space-y-4">
        {errors.root?.message && (
          <Alerta variante="error">{errors.root.message}</Alerta>
        )}

        <Field
          id="producto-nombre"
          etiqueta="Nombre"
          error={errors.nombre?.message}
        >
          <Input
            id="producto-nombre"
            type="text"
            autoFocus
            placeholder="Nombre del producto"
            maxLength={LIMITES.NOMBRE_PRODUCTO}
            invalido={Boolean(errors.nombre)}
            aria-describedby={
              errors.nombre ? "producto-nombre-error" : undefined
            }
            {...register("nombre")}
          />
        </Field>

        <Field
          id="producto-sku"
          etiqueta="SKU"
          error={errors.sku?.message}
          ayuda="Letras, números, guiones y guiones bajos. Se guarda en mayúsculas."
        >
          <Input
            id="producto-sku"
            type="text"
            placeholder="Ej. TEC-001"
            maxLength={LIMITES.SKU}
            className="uppercase"
            invalido={Boolean(errors.sku)}
            aria-describedby={
              errors.sku ? "producto-sku-error" : "producto-sku-ayuda"
            }
            {...register("sku")}
          />
        </Field>

        <div className="grid gap-4 sm:grid-cols-2">
          <Field
            id="producto-precio"
            etiqueta="Precio"
            error={errors.precio?.message}
            ayuda="Usa punto o coma para los decimales."
          >
            <Input
              id="producto-precio"
              type="text"
              inputMode="decimal"
              placeholder="0.00"
              invalido={Boolean(errors.precio)}
              aria-describedby={
                errors.precio ? "producto-precio-error" : "producto-precio-ayuda"
              }
              {...register("precio")}
            />
          </Field>

          <Field
            id="producto-stock"
            etiqueta="Stock"
            error={errors.stock?.message}
          >
            <Input
              id="producto-stock"
              type="text"
              inputMode="numeric"
              placeholder="0"
              invalido={Boolean(errors.stock)}
              aria-describedby={
                errors.stock ? "producto-stock-error" : undefined
              }
              {...register("stock")}
            />
          </Field>
        </div>

        <div className="flex justify-end gap-2 pt-1">
          <Button variante="secundario" onClick={onCerrar} disabled={cargando}>
            Cancelar
          </Button>
          <Button type="submit" cargando={cargando}>
            {producto ? "Guardar cambios" : "Crear producto"}
          </Button>
        </div>
      </form>
    </Modal>
  );
}
