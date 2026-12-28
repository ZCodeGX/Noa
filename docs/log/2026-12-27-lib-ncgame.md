# Desarrollo de `Lib::ncgame`

- **Fecha:** 2026-12-27
- **Tipo:** sesión
- **Estado:** resuelto

## Qué pasó

Se implementó `Lib::ncgame` con módulos públicos anidados y un driver SDL2.
SDL2_image no estaba instalado y `apt-get install` no pudo obtener el bloqueo
de `dpkg`, que ya estaba ocupado por otro `apt full-upgrade`.

## Qué se intentó

- Se conservó el proceso `apt` ajeno y no se modificó el estado global del
  gestor de paquetes.
- Se descargaron y extrajeron los paquetes aprobados en `/tmp` para compilar
  y ejecutar la prueba SDL2 con `SDL_VIDEODRIVER=dummy`.
- La primera prueba reveló una incompatibilidad de nombre de familia (`blit`
  frente a `blit_clip`) y una lectura de handle tras `surface.free`; ambos
  casos se corrigieron.

## Resultado

La prueba end-to-end con SDL2_image pasó usando las bibliotecas extraídas.
El paquete no se instaló en el sistema; sigue siendo un requisito para
proyectos que importen `Lib::ncgame`.

## Pendiente / siguiente

No queda trabajo de implementación. Para instalar la dependencia del sistema,
espera a que termine el `apt full-upgrade` concurrente y luego instala
`libsdl2-image-dev`. El informe está en
[`../reports/2026-12-27-revision-ncgame.md`](../reports/2026-12-27-revision-ncgame.md).
