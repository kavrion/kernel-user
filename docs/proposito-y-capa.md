# Propósito y capa

Userland de kernel: runtime de syscalls, `init`, shell y esqueleto de compositor.
Depende solo de `kernel-abi`, no usa crates externos y es `no_std` fuera de tests.

Documentación: [README.md](README.md) (índice y estado),
[tecnica.md](tecnica.md) (índice de diseño y cobertura) y
[estructura.md](estructura.md) (árbol y límites del repo).

## Propósito

Reunir las piezas mínimas del espacio de usuario que el kernel lanzará en v1:

- **`rt`**: wrappers `syscall0..syscall6` con `syscall` inline en
  `x86_64-unknown-none`; en host devuelven `-ENOSYS`. Incluye `write`, `read`,
  `exit`, `yield_now`, `getpid` y conversión de `-errno`.
- **`io`**: escritura completa a stdout/stderr y adaptador `core::fmt::Write`.
- **`init`**: `InitPlan` declarativo, validación y `init_main` de PID 1.
- **`sh`**: tokenizador con comillas/escapes, detección de builtins y
  `Command`.
- **`compositor`**: `CompositorConfig`, `Rect`, `Pixel`, eventos, trait
  `Backend` y bucle de eventos con damage tracking.

## Capa

Espacio de usuario. Consume el contrato de `kernel-abi` (`Errno`, números de
syscall, `STDOUT_FILENO`, ...). No contiene drivers ni lógica de kernel.

## Dependencias

- `kernel-abi` (workspace).
- Ningún crate externo.
- `alloc` para tokens, argumentos y listas de damage.

## Workspace

This repository is part of the Kavrion kernel workspace. Cross-repo crates use
sibling path dependencies (`../kernel-*`); check out the full workspace to build.
