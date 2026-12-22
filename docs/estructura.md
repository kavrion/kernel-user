# kernel-user — estructura

Este documento describe el crate, la responsabilidad de cada módulo y los
límites para añadir código nuevo. `kernel-user` es espacio de usuario: consume
el contrato de `kernel-abi`, no contiene drivers ni lógica de kernel y solo usa
`unsafe` en los wrappers de syscall de `rt`.

## 1. Árbol

```text
kernel-user/
├── Cargo.toml             # Crate no_std; depende de kernel-abi
├── README.md              # índice del repo y enlaces a docs/
├── LICENSE                # Doble licencia GPL-3.0-or-later/comercial
├── NOTICE                 # Copyright y atribución
├── rust-toolchain.toml    # Toolchain 1.100.0 y targets del workspace
├── .gitignore             # Ignora target/
├── docs/
│   ├── README.md          # Índice y punto de entrada
│   ├── proposito-y-capa.md # Propósito, capa y dependencias
│   ├── interfaces.md      # API pública por módulo
│   ├── estado-y-roadmap.md # Estado, cobertura y próximos pasos
│   ├── build-y-testing.md # Comandos de build, tests y check bare-metal
│   ├── licencia.md        # Licencia doble y referencias
│   ├── tecnica.md         # Índice de las páginas técnicas
│   ├── tecnica/           # Contrato por tema: runtime, shell, compositor, estado
│   │   ├── 01-runtime-syscalls.md
│   │   ├── 02-shell.md
│   │   ├── 03-compositor.md
│   │   └── 04-errores-tests-estado.md
│   └── estructura.md      # Este documento
└── src/
    ├── lib.rs             # Atributos del crate y declaración de módulos
    ├── rt.rs              # Wrappers de syscall, errores y E/S básica
    ├── io.rs              # Escritura completa y adaptador fmt::Write
    ├── init.rs            # InitPlan, validación e init_main
    ├── sh.rs              # Tokenizador, builtins y Command
    └── compositor.rs      # Configuración, damage tracking y trait Backend
```

Todos los módulos están por debajo del límite blando de 600 líneas
(`compositor.rs` es el mayor, con 372).

## 2. Responsabilidad de cada archivo

| Archivo | Responsabilidad |
|---|---|
| `src/lib.rs` | Declara `#![cfg_attr(not(test), no_std)]`, `#![deny(unsafe_op_in_unsafe_fn)]`, `extern crate alloc` y los cinco módulos públicos. No contiene lógica. |
| `src/rt.rs` | `syscall0..syscall6` con `core::arch::asm!` en `x86_64-unknown-none` y stubs `-ENOSYS` en host. `check_result` convierte `-errno`; wrappers `write`, `read`, `exit`, `yield_now`, `getpid`, `write_all`, `print_bytes` y `eprint_bytes`. Es el único módulo con `unsafe`. |
| `src/io.rs` | `stdout_write`, `stderr_write`, `write_all`, `FdWriter` (implementa `core::fmt::Write`), `print` y `eprint`. |
| `src/init.rs` | `InitPlan` y `MountSpec`; `InitPlan::DEFAULT`; validación de hostname, shell y mounts; `run` e `init_main` de PID 1. No simula montajes reales. |
| `src/sh.rs` | `tokenize` con comillas/escapes/comentarios, `TokenizeError`, `Builtin`, `detect_builtin` y `Command::parse`. No expande variables, globs ni operadores. |
| `src/compositor.rs` | `Pixel`, `Rect`, `CompositorConfig`, `CompositorError`, `CompositorEvent`, trait `Backend` y `event_loop` con damage tracking. No dibuja ni hace page flip. |
| `README.md` | Documento de uso: interfaces, capa, estado y próximos pasos. |
| `docs/tecnica.md` | Índice de las páginas técnicas por módulo y regla de lectura. |
| `docs/tecnica/*.md` | Contrato detallado de `rt`, `io`, `init`, `sh` y `compositor`; validaciones, errores, pruebas y estado. |
| `Cargo.toml` | Dependencia de `kernel-abi`; sin crates externos. |

## 3. Dónde añadir código nuevo

### Un wrapper de syscall nuevo

1. Usa el número y los tipos de `kernel-abi`; no inventes constantes locales si
   ya existen en el contrato.
2. Añade el wrapper en `src/rt.rs`, con `// SAFETY:` en el bloque `asm!` y sin
   desreferenciar punteros de usuario en Rust.
3. En host, el wrapper debe devolver `Errno::ENOSYS` o un error equivalente para
   que los tests no necesiten kernel.
4. Añade tests de host en `#[cfg(test)] mod tests` de `rt.rs`.
5. Actualiza la tabla de interfaces del README y la página correspondiente de
   `docs/tecnica/`.

### Un módulo de runtime nuevo

1. Crea `src/<dominio>.rs` con API pública, errores tipados y tests inline.
2. Declara el módulo en `src/lib.rs`; no añadas lógica al `lib.rs`.
3. Mantén el módulo en Rust seguro. Si necesita `unsafe`, debe ser un wrapper
   de syscall en `rt` y llevar `// SAFETY:`; cualquier otra excepción requiere
   justificación y revisión.
4. Si supera 600 líneas, divide en `src/<dominio>/mod.rs` más submódulos por
   responsabilidad (`table.rs`, `sched.rs`, `fs.rs`, `user.rs`, `tests.rs`...).
   `mod.rs` solo declara, re-exporta y dispatcha.
5. Documenta la API con `///` en inglés y actualiza README y la página de
   `docs/tecnica/` en español.

### Un paso nuevo de `init`

- Añade el campo o la validación en `init.rs` y actualiza `InitPlan::DEFAULT`.
- Los pasos privilegiados (montajes, `sethostname`, `fork`/`execve` del shell)
  solo se implementan cuando exista el wrapper y el soporte del kernel; no los
  simules ni mientas sobre su efecto.
- Añade tests de validación (hostname inválido, shell relativo, mount
  duplicado, target no absoluto) y actualiza la página de `docs/tecnica/`.

### Un builtin, token o comando de shell

- Amplía `tokenize` solo con reglas documentadas y tests de comillas, escapes,
  comentarios y tokens vacíos.
- Añade el builtin a `Builtin`, a `from_name`/`detect_builtin` y a
  `Command::parse`; actualiza la tabla del README.
- No metas pipelines, redirecciones ni `$VAR` en el tokenizador sin un diseño
  y tests específicos; hoy no están soportados.

### Un backend de compositor

- Implementa el trait `compositor::Backend`
  (`poll_event`/`present`) en un módulo nuevo, por ejemplo
  `src/compositor/gop.rs` o `src/compositor_drm.rs`.
- No añadas dependencias de hardware al crate: el backend concreto debe vivir
  en el crate que tenga acceso al dispositivo y adaptar los tipos de
  `compositor`.
- Si el backend crece, mueve `compositor.rs` a `src/compositor/` con
  `mod.rs`, `config.rs`, `damage.rs`, `backend.rs` y `tests.rs`.

## 4. Dónde van los tests

- Tests de host: en `#[cfg(test)] mod tests` de cada módulo; se ejecutan con
  `cargo test -p kernel-user`.
- Cobertura actual: 23 tests (3 `rt`, 2 `io`, 5 `init`, 8 `sh`,
  5 `compositor`).
- Comprobación bare-metal: `cargo check -p kernel-user --target
  x86_64-unknown-none` para el camino con `asm!`.
- Tests de integración/e2e (syscalls reales, `init` como PID 1, shell,
  compositor): en `kernel-tests` y en el kernel, no aquí.
- No hay carpeta `tests/` ni tests de guest en este repo.

## 5. Qué no debe entrar

- Lógica de kernel, drivers, paginación, interrupciones o acceso directo a
  hardware.
- Crates externos; solo `kernel-abi` (y `alloc` de la librería estándar).
- `std` fuera de `#[cfg(test)]`.
- `unsafe` fuera de `rt`; si aparece, debe ser una excepción justificada y
  documentada.
- `unwrap`/`expect`/`todo!`/`unimplemented!` en código no test; usa `Result` y
  `Errno`.
- Simulaciones de montajes o de `execve` que hagan creer que el paso se ha
  ejecutado.
- Estado global nuevo sin plan de ciclo de vida.
- Un backend de hardware concreto que arrastre dependencias o `unsafe` al
  crate.

## 6. Artefactos generados e ignorados

| Ruta | Origen | Estado |
|---|---|---|
| `target/` | `cargo build`/`cargo test` | Ignorado por `.gitignore`. |

El crate no genera imágenes ni fixtures. La comprobación en `x86_64-unknown-none`
deja artefactos en `target/`; no se versionan.
