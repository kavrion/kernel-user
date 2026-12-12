# Errores, tests y estado

El contrato de errores de syscall está en [runtime y E/S](01-runtime-syscalls.md)
§2.2; las validaciones de `init`, `sh` y `compositor` se documentan en sus
páginas. Esta página reúne el alcance, las capas, las pruebas y los próximos
pasos.

## 1. Alcance

`kernel-user` es el punto de partida del espacio de usuario de kernel. El crate es
`#![no_std]` fuera de tests, usa `alloc` y solo depende de `kernel-abi`. El único
`unsafe` está en `rt`, en los wrappers de la instrucción `syscall`; cada bloque
lleva su comentario `// SAFETY:` y el crate activa
`#![deny(unsafe_op_in_unsafe_fn)]`.

## 7. Dependencias y capas

```text
kernel-user -> kernel-abi
```

Sin ciclos y sin acceso directo a `kernel-core`. `rt` es el único módulo con
`unsafe`; el resto es Rust seguro y testeable en host.

## 8. Pruebas

```sh
cargo test -p kernel-user
cargo check -p kernel-user
```

Cobertura actual: 23 tests de host (3 `rt`, 2 `io`, 5 `init`, 8 `sh`,
5 `compositor`).

- `syscall0..6` en host devuelven `-38`;
- `write`, `read`, `yield_now`, `getpid`, `write_all` devuelven
  `Errno::ENOSYS`;
- `check_result` decodifica éxitos y errno, y cae en `EIO` para códigos
  desconocidos;
- `FdWriter` propaga `fmt::Error` cuando la escritura falla;
- tokenizador y `Command` con comillas, escapes, comentarios, tokens vacíos y
  errores; detección de builtins;
- `InitPlan` por defecto válido y rechazo de hostname, shell, mounts y targets
  duplicados;
- `Rect::intersect`/`contains` y validación de `CompositorConfig`;
- bucle del compositor con backend simulado, recorte de damage y `Quit`.

## 9. Próximos pasos

1. Añadir `fork`, `execve`, `wait4`, `mmap` y `clock_gettime` a `rt`.
2. Implementar montajes y `sethostname` desde `init` usando esos wrappers.
3. Ampliar el shell con pipelines, redirecciones, `$VAR` y comillas `$'...'`.
4. Escribir un backend `compositor::Backend` para GOP/virtio-gpu.
5. Probar el crate en `x86_64-unknown-none` con `probe-rs` o QEMU.

Volver al índice: [`tecnica.md`](../tecnica.md).
