# kernel-user

Userland de kernel: runtime de syscalls, `init`, shell y esqueleto de compositor.
Depende solo de `kernel-abi`, no usa crates externos y es `no_std` fuera de tests.

Documentación: [`docs/README.md`](docs/README.md) (índice y estado),
[`docs/tecnica.md`](docs/tecnica.md) (diseño y cobertura) y
[`docs/estructura.md`](docs/estructura.md) (árbol y límites del repo).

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

## Interfaces principales

| Módulo | API |
|---|---|
| `rt` | `syscall0..6`, `check_result`, `write`, `read`, `exit`, `yield_now`, `getpid`, `write_all`, `print_bytes`, `eprint_bytes`, `ENOSYS` |
| `io` | `stdout_write`, `stderr_write`, `write_all`, `FdWriter`, `print`, `eprint` |
| `init` | `InitPlan` (con `DEFAULT`), `MountSpec`, `InitError`, `run`, `init_main` |
| `sh` | `tokenize`, `TokenizeError`, `Builtin`, `detect_builtin`, `Command::parse` |
| `compositor` | `CompositorConfig` (con `DEFAULT`), `CompositorError`, `CompositorEvent`, `Backend`, `event_loop`, `Rect`, `Pixel` |

## Dependencias

- `kernel-abi` (workspace).
- Ningún crate externo.
- `alloc` para tokens, argumentos y listas de damage.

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

## Cómo probar

```sh
cargo test -p kernel-user
cargo check -p kernel-user
```

Para comprobar el camino con `asm` hace falta el target bare-metal:

```sh
rustup target add x86_64-unknown-none
cargo check -p kernel-user \
  --target x86_64-unknown-none
```

## Próximos pasos

- `fork`/`execve`/`wait4` y lanzamiento real de `/bin/sh` desde `init`.
- Montajes y `sethostname` a través de `kernel-abi`.
- Parser de pipelines, redirecciones y `$VAR`.
- Backend GOP/virtio-gpu que implemente `compositor::Backend`.

## License

Doble licencia: GPL-3.0-or-later o comercial Kavrion - X - Xscriptor. Copyright (C) 2026 Kavrion - X - Xscriptor <x@xscriptor.com>. See `LICENSE`, `LICENSE-GPL-3.0` and `COMMERCIAL.md`.

## Workspace

This repository is part of the Kavrion kernel workspace. Cross-repo crates use
sibling path dependencies (`../kernel-*`); check out the full workspace to build.
