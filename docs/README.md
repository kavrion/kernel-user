# kernel-user — documentación

`kernel-user` es la capa de espacio de usuario del proyecto: runtime de
syscalls, plan de `init`, tokenizador de shell y esqueleto de compositor. El
crate es `no_std` fuera de tests, usa `alloc` y solo depende de `kernel-abi`.
Este directorio es el portal de navegación; el contrato detallado vive en
[`tecnica.md`](tecnica.md) (índice) y sus páginas, y el árbol de archivos en
[`estructura.md`](estructura.md).

## 1. Qué hay en docs/ y cómo usarla

`docs/` no contiene código ni pruebas: contiene el índice, el contrato técnico y
las reglas de estructura. La documentación de uso (interfaces, estado y
comandos) está en [`interfaces.md`](interfaces.md), [`estado-y-roadmap.md`](estado-y-roadmap.md) y [`build-y-testing.md`](build-y-testing.md).

| Documento | Responde a | Cuándo abrirlo |
|---|---|---|
| [`../README.md`](../README.md) | Índice del repositorio | Enlaces a las páginas de `docs/` |
| [`README.md`](README.md) | Este portal: estado de integración, mapa de módulos y tareas. | Para orientarse antes de tocar código. |
| [`proposito-y-capa.md`](proposito-y-capa.md) | Qué es el crate, capa, dependencias y workspace. | Primera lectura. |
| [`interfaces.md`](interfaces.md) | API pública por módulo (`rt`, `io`, `init`, `sh`, `compositor`). | Para consultar firmas y entry points. |
| [`estado-y-roadmap.md`](estado-y-roadmap.md) | Estado, tests, límites y próximos pasos. | Para revisar cobertura y deuda. |
| [`build-y-testing.md`](build-y-testing.md) | Comandos de test, check y comprobación bare-metal. | Antes de validar un cambio. |
| [`licencia.md`](licencia.md) | Licencia doble y archivos de licencia. | Para distribución. |
| [`tecnica.md`](tecnica.md) | Índice de las páginas técnicas y regla de lectura. | Para localizar el contrato por módulo. |
| [`tecnica/01-runtime-syscalls.md`](tecnica/01-runtime-syscalls.md), [`02-shell.md`](tecnica/02-shell.md), [`03-compositor.md`](tecnica/03-compositor.md), [`04-errores-tests-estado.md`](tecnica/04-errores-tests-estado.md) | Contrato de `rt`, `io`, `init`, `sh` y `compositor`; errores, pruebas y estado. | Antes de cambiar una API o una validación. |
| [`estructura.md`](estructura.md) | Árbol, responsabilidad de cada archivo, dónde añadir código/tests y qué no debe entrar. | Antes de crear un módulo, un wrapper o un backend. |

Orden recomendado:

1. Lee el README raíz para la visión de conjunto.
2. Usa este índice para localizar el módulo y el estado real.
3. Consulta `tecnica.md` (índice) y la página del módulo para el contrato, y
   `estructura.md` para el encaje.
4. Ejecuta los tests de host antes y después del cambio.

## 2. Estado de integración

Corte de diciembre de 2026. El crate compila y pasa 23 tests de host, pero
**todavía no es el userland que arranca la imagen**. El `init` que ejecutan los
smokes de QEMU es `repos/kernel-tests/userland/shell.rs`; `kernel-user` es una
biblioteca de usuario probada en host, no un binario del initramfs.

| Área | Estado | Evidencia o límite |
|---|---|---|
| Crate y módulos | Compila en host y en `x86_64-unknown-none`. | 23 tests: 3 `rt`, 2 `io`, 5 `init`, 8 `sh`, 5 `compositor`. |
| `rt` | Wrappers `syscall0..6` y E/S básica. | En host devuelven `-ENOSYS`; el camino real exige kernel. |
| `io` | Escritura completa y `fmt::Write`. | Sin `unsafe`; errores de E/S se propagan o se ignoran en `print`. |
| `init` | `InitPlan` y `init_main` validan el plan. | No monta, no cambia hostname y no lanza shell. |
| `sh` | Tokenizador, builtins y `Command::parse`. | Sin pipelines, redirecciones, `$VAR` ni globs. |
| `compositor` | Configuración, damage tracking y trait `Backend`. | No dibuja ni hace page flip; no hay backend GOP/DRM. |
| Integración en arranque | Pendiente. | No hay referencia al crate desde el kernel ni desde `kernel-tests`. |
| Dependencia `kernel-abi` | Única dependencia. | Sin crates externos; `alloc` de la librería estándar. |

El estado de integración es deliberado: el crate valida y prueba contratos sin
simular operaciones privilegiadas. Cuando se conecte al arranque, el kernel
deberá lanzar `init_main` como PID 1 y el plan deberá ejecutar los pasos reales.

## 3. Mapa de módulos y entry points

| Archivo | Entry points públicos | Responsabilidad |
|---|---|---|
| `src/lib.rs` | Declaración de módulos. | `#![cfg_attr(not(test), no_std)]`, `#![deny(unsafe_op_in_unsafe_fn)]`, `alloc` y los cinco módulos. |
| `src/rt.rs` | `syscall0..6`, `check_result`, `write`, `read`, `exit`, `yield_now`, `getpid`, `write_all`, `print_bytes`, `eprint_bytes`. | ABI Linux x86_64 y conversión `-errno`; único módulo con `unsafe`. |
| `src/io.rs` | `stdout_write`, `stderr_write`, `write_all`, `FdWriter`, `print`, `eprint`. | E/S completa sobre descriptores y adaptador `core::fmt::Write`. |
| `src/init.rs` | `InitPlan`, `MountSpec`, `InitError`, `run`, `init_main`, `HOSTNAME_MAX`. | Plan declarativo, validación y entrada de PID 1. |
| `src/sh.rs` | `tokenize`, `TokenizeError`, `Builtin`, `detect_builtin`, `Command`. | Léxico POSIX básico y resolución de builtins. |
| `src/compositor.rs` | `Pixel`, `Rect`, `CompositorConfig`, `CompositorError`, `CompositorEvent`, `Backend`, `event_loop`. | Modelo de compositor software y bucle de damage. |

Notas de lectura:

- `lib.rs` no tiene lógica: si añades un dominio, declara el módulo y deja la
  implementación en su archivo.
- `rt` es el único lugar con `unsafe`; cada bloque `asm!` lleva su comentario
  `// SAFETY:` y los punteros se pasan como enteros, sin desreferenciar en Rust.
- `init_main` termina con `rt::exit`; no debe usarse como `main` de un binario
  ordinario sin revisar el enlace y el stack inicial.
- `CompositorConfig::DEFAULT` es 1920x1080, 64 superficies, 60 FPS y fondo
  negro; `validate` rechaza dimensiones, límites y FPS inválidos.

## 4. Relación con kernel-abi

La frontera es unidireccional:

```text
kernel-user -> kernel-abi
```

| Elemento de `kernel-abi` | Uso en `kernel-user` |
|---|---|
| `Errno` y `Result<T>` | `Sysresult`, decodificación de `-errno` y errores tipados. |
| `syscall::nr` | Números de syscall; no se declaran constantes locales duplicadas. |
| `types::STDOUT_FILENO` / `STDERR_FILENO` | `io` y los helpers de impresión. |
| Contrato de tipos | `getpid`, descriptores y resultados de syscall. |

Reglas:

- No importes `kernel-core` ni módulos internos del kernel: `kernel-user` no
  debe conocer la implementación del kernel.
- Si una constante ya existe en `kernel-abi`, úsala; no la reinventes.
- Un wrapper nuevo se añade en `rt`, con su test de host y su entrada en la
  tabla de interfaces de [`interfaces.md`](interfaces.md).
- En host, los wrappers deben devolver `Errno::ENOSYS` o un error equivalente
  para que los tests no necesiten un kernel real.

## 5. Flujo de arranque previsto y límites

El flujo objetivo de PID 1 es:

1. El kernel carga `init` y entra en `init_main`.
2. `InitPlan::DEFAULT` se valida antes de cualquier operación privilegiada.
3. Se montan `proc`, `sysfs`, `devtmpfs` y `tmpfs` mediante wrappers.
4. Se aplica el hostname.
5. Se lanza `/bin/sh -i` con `fork` + `execve`.
6. `init` espera a los hijos con `wait4` y reinicia la shell si procede.

Hoy solo existen los pasos 1 y 2: `validate` comprueba hostname, shell y mounts,
y `run` devuelve `Ok(())`. `init_main` informa del error y sale con 0 o 1. No se
simulan montajes ni `execve`; esa decisión evita que el esqueleto mienta sobre
su efecto.

Límites actuales del crate:

- No hay wrappers de `fork`, `execve`, `wait4`, `mmap`, `mount` ni
  `sethostname`.
- `sh` no interpreta operadores, pipelines, redirecciones ni expansión de
  variables.
- El compositor no tiene backend de hardware ni presenta píxeles.
- El crate no se empaqueta en el initramfs ni se enlaza en la imagen UEFI.

## 6. Mapa orientado a tareas

| Quiero... | Empieza por | Archivo | Comando de comprobación |
|---|---|---|---|
| Entender la API pública | [`interfaces.md`](interfaces.md) y [`tecnica.md`](tecnica.md) (índice). | `src/lib.rs` | `cargo test -p kernel-user` |
| Añadir un wrapper de syscall | [`tecnica/01-runtime-syscalls.md`](tecnica/01-runtime-syscalls.md) §2 y `estructura.md` §3. | `src/rt.rs` | `cargo test -p kernel-user` y `cargo check -p kernel-user --target x86_64-unknown-none` |
| Cambiar el plan de `init` | [`tecnica/01-runtime-syscalls.md`](tecnica/01-runtime-syscalls.md) §4 y `estructura.md` §3. | `src/init.rs` | `cargo test -p kernel-user` |
| Ampliar el tokenizador o un builtin | [`tecnica/02-shell.md`](tecnica/02-shell.md) §5 y `estructura.md` §3. | `src/sh.rs` | `cargo test -p kernel-user` |
| Tocar el bucle del compositor | [`tecnica/03-compositor.md`](tecnica/03-compositor.md) §6 y `estructura.md` §3. | `src/compositor.rs` | `cargo test -p kernel-user` |
| Implementar un backend real | `estructura.md` §3 (backend de compositor). | Módulo nuevo que implemente `Backend`. | `cargo check -p kernel-user` |
| Comprobar el camino con `asm!` | [`build-y-testing.md`](build-y-testing.md), sección «Cómo probar». | `src/rt.rs` | `cargo check -p kernel-user --target x86_64-unknown-none` |
| Integrar el crate en el arranque | Este documento §5. | `init.rs` y el cargador del kernel. | `cargo xtask image` desde el workspace |
| Añadir una prueba e2e | `kernel-tests` (fuera de este repo). | Fixture y smoke del sistema. | Ver la documentación de `kernel-tests`. |

Los tests de host viven en `#[cfg(test)] mod tests` dentro de cada módulo; no
hay carpeta `tests/` ni pruebas de guest en este repo.

## 7. Pruebas y compilación

Desde la raíz del workspace, con el toolchain del repo:

```bash
source scripts/env.sh

cargo test -p kernel-user --offline
cargo check -p kernel-user --offline
cargo check -p kernel-user --target x86_64-unknown-none --offline

cargo fmt --all -- --check
cargo clippy -p kernel-user --all-targets --offline -- -D warnings
```

Cobertura actual:

- `rt`: los stubs de host devuelven `-38`, los wrappers lo convierten a
  `Errno::ENOSYS`, y `check_result` decodifica éxitos, errno conocidos y
  desconocidos.
- `io`: escritura completa, `FdWriter` y `print`/`eprint` sin pánico cuando la
  syscall falla.
- `init`: plan por defecto válido y rechazo de hostname, shell, mounts y targets
  duplicados.
- `sh`: comillas, escapes, comentarios, tokens vacíos, errores léxicos,
  builtins y `Command::parse`.
- `compositor`: layout de `Pixel`/`Rect`, intersección, validación de
  configuración, recorte de damage y salida por `Quit`.

El crate no genera imágenes ni fixtures. `target/` es el único artefacto y está
ignorado por git.

## 8. Límites, deuda y próximos pasos

Deuda del crate, en orden de dependencia:

1. Añadir a `rt` los wrappers de proceso y memoria que el kernel ya expone:
   `fork`, `execve`, `wait4`, `mmap`, `munmap`, `mprotect`, `clock_gettime` y
   `sethostname`/`mount` cuando correspondan.
2. Convertir `init` en un PID 1 real: montajes, hostname, `fork`/`execve` del
   shell y bucle de `wait4` con manejo de errores.
3. Ampliar `sh` con pipelines, redirecciones, `$VAR` y globs, manteniendo el
   tokenizador separado del parser.
4. Implementar un `compositor::Backend` sobre GOP/virtio-gpu/DRM en el crate
   que tenga acceso al dispositivo, no aquí.
5. Añadir pruebas de integración en `kernel-tests` cuando el crate forme parte
   del initramfs.

La deuda de F2.1 y F3 es del kernel y de `kernel-tests`: compartición de page
cache/refcounts, job control completo de PTY y `/dev/tty`; después, 9p/virtio-fs,
red, ext4 RW y nodos de bloque en VFS. Este crate no debe duplicar esas piezas;
solo consumirá la ABI cuando se integre.

## 9. Documentos relacionados y mantenimiento

| Documento | Uso |
|---|---|
| [`../README.md`](../README.md) | Índice del repositorio y enlaces a las páginas. |
| [`tecnica.md`](tecnica.md) | Índice de las páginas de contrato, validaciones y cobertura. |
| [`estructura.md`](estructura.md) | Árbol, límites y guía para añadir código. |
| [`../src/rt.rs`](../src/rt.rs) | Implementación de la ABI de syscalls. |
| [`../src/init.rs`](../src/init.rs) | Plan y entrada de PID 1. |
| [`../src/sh.rs`](../src/sh.rs) | Tokenizador y builtins. |
| [`../src/compositor.rs`](../src/compositor.rs) | Configuración, damage y `Backend`. |

Mantenimiento de este índice:

- Actualiza la tabla de estado cuando el crate se integre en el arranque o
  cambie el número de tests.
- Añade una fila al inventario si aparece un documento nuevo en `docs/`.
- Mantén los enlaces relativos y comprueba que los archivos existen.
- No dupliques en este README el contrato de las páginas de `tecnica/` ni el
  árbol de `estructura.md`; enlaza a la sección correspondiente.
- No incluyas rutas locales, artefactos generados ni credenciales.
