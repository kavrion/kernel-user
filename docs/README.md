# kernel-user — documentación

`kernel-user` reúne las piezas mínimas del espacio de usuario que el kernel
lanzará: runtime de syscalls, `init` declarativo, tokenizador de shell, E/S
sobre descriptores y esqueleto de compositor. Es `no_std` fuera de tests, usa
`alloc` y solo depende de `kernel-abi`.

## Estado

- Compila y pasa 23 tests de host: 3 de `rt`, 2 de `io`, 5 de `init`,
  8 de `sh` y 5 de `compositor`.
- El único `unsafe` está en `rt`, en los wrappers de la instrucción `syscall`,
  con `#![deny(unsafe_op_in_unsafe_fn)]` y `// SAFETY:` en cada bloque.
- `rt` usa la ABI Linux x86_64 en `x86_64-unknown-none`; en host devuelve
  `-ENOSYS` para permitir tests sin kernel.
- `init` y `sh` son esqueletos seguros y testeables: no montan ni lanzan nada
  real todavía.
- `compositor` modela configuración, damage tracking y un trait `Backend`; no
  dibuja ni hace page flip.

Pendiente: ejecutar de verdad en `x86_64-unknown-none`, montajes reales,
`fork`/`execve`/`wait4` desde `init`, expansión de variables/globs y un backend
DRM/KMS o GOP/virtio-gpu.

## Índice

| Documento | Qué contiene |
|---|---|
| [`../README.md`](../README.md) | Propósito, interfaces principales, estado y cómo probar. |
| [`tecnica.md`](tecnica.md) | Contrato de `rt`, `io`, `init`, `sh` y `compositor`; errores y cobertura. |
| [`estructura.md`](estructura.md) | Árbol, responsabilidad de cada módulo, dónde añadir código/tests y qué no debe entrar. |

## Por dónde empezar

1. Lee el README del repo para la visión de conjunto y las interfaces públicas.
2. Usa `tecnica.md` si vas a tocar la ABI de syscalls, la validación de `init`,
   el tokenizador o el bucle del compositor.
3. Consulta `estructura.md` antes de añadir un módulo, un wrapper o un backend.
4. Comprueba los cambios en host:

   ```bash
   cargo test -p kernel-user
   cargo check -p kernel-user
   ```

   Para el camino con `asm`, comprueba también el target bare-metal:

   ```bash
   cargo check -p kernel-user --target x86_64-unknown-none
   ```

## Convenciones

- Documentación en español; código, identificadores y comentarios técnicos en
  inglés.
- Sin crates externos: solo `kernel-abi`. `rt` es el único módulo con `unsafe`.
- Sin `unwrap`/`expect` fuera de tests; los errores se devuelven con
  `kernel_abi::Result` o se convierten en `Errno`.
- Los tests viven en `#[cfg(test)] mod tests` dentro de cada módulo; los e2e de
  integración pertenecen a `kernel-tests`.
- Un módulo que supere 600 líneas se divide en una carpeta de dominio con
  `mod.rs` y submódulos por responsabilidad.
