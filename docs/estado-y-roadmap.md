# Estado y roadmap

Detalle canónico: [§8 Pruebas](tecnica/04-errores-tests-estado.md#8-pruebas) y [§9 Próximos pasos](tecnica/04-errores-tests-estado.md#9-próximos-pasos).

## Estado

Compila y pasa 23 tests de host (3 `rt`, 2 `io`, 5 `init`, 8 `sh`,
5 `compositor`):

- stubs de syscall devuelven `-ENOSYS` y los wrappers lo convierten a
  `Errno::ENOSYS`;
- tokenizador probado con comillas simples/dobles, escapes, comentarios,
  tokens vacíos y errores léxicos;
- `InitPlan::DEFAULT` válido y rechazo de hostname, shell y mounts inválidos;
- bucle del compositor con backend simulado: presentación de damage, recorte
  a pantalla y salida por `Quit`.

Pendiente: ejecutar de verdad en `x86_64-unknown-none`, montajes reales,
expansión de variables/globs y backend DRM/KMS.

## Próximos pasos

- `fork`/`execve`/`wait4` y lanzamiento real de `/bin/sh` desde `init`.
- Montajes y `sethostname` a través de `kernel-abi`.
- Parser de pipelines, redirecciones y `$VAR`.
- Backend GOP/virtio-gpu que implemente `compositor::Backend`.
