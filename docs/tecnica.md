# kernel-user — documentación técnica

**Versión:** 0.2 · **Estado:** esqueletos compilables y probados en host, 23 tests

Documentación relacionada: [`README.md`](../README.md) (API y estado),
[`estructura.md`](estructura.md) (árbol y límites) y
[`README.md` de docs](README.md) (índice).

## 1. Alcance

`kernel-user` es el punto de partida del espacio de usuario de kernel. El crate es
`#![no_std]` fuera de tests, usa `alloc` y solo depende de `kernel-abi`. El único
`unsafe` está en `rt`, en los wrappers de la instrucción `syscall`; cada bloque
lleva su comentario `// SAFETY:` y el crate activa
`#![deny(unsafe_op_in_unsafe_fn)]`.

## 2. Módulo `rt`

### 2.1 Convención

En `x86_64-unknown-none` se usa la convención Linux x86_64:

- número en `rax`;
- argumentos en `rdi`, `rsi`, `rdx`, `r10`, `r8`, `r9`;
- resultado en `rax`, negativo = `-errno`;
- `rcx` y `r11` los destruye la instrucción y se declaran clobbered.

Las siete funciones (`syscall0`..`syscall6`) son `#[inline]` y usan
`core::arch::asm!` con `options(nostack)`. No se declara `preserves_flags`
porque el contrato de flags no se asume.

En cualquier otro target (host de tests, CI) las mismas funciones son stubs
que devuelven `-ENOSYS`. Esto permite compilar y enlazar `kernel-user` en el host
sin emular el kernel.

### 2.2 Conversión de errores

`check_result(raw)`:

- `raw >= 0` → `Ok(raw as usize)`;
- `raw < 0` → se interpreta `unsigned_abs()` como `errno`, se convierte con
  `Errno::from_i32` y se devuelve `Err`; si el código no está modelado se usa
  `EIO`.

No hay `unwrap` ni `expect` en el camino de error.

### 2.3 Wrappers

- `write(fd, &[u8])`: `nr::WRITE`; el puntero se pasa como `usize`, sin
  desreferenciar en Rust.
- `read(fd, &mut [u8])`: `nr::READ`.
- `exit(status) -> !`: `nr::EXIT`; tras la llamada entra en `spin_loop`
  (nunca debería volver).
- `yield_now()`: `nr::SCHED_YIELD`.
- `getpid()`: `nr::GETPID`, con conversión a `i32`.
- `write_all(fd, bytes)`: reintenta escrituras parciales; un `0` se trata como
  `EIO`; propaga el primer errno.
- `print_bytes` / `eprint_bytes`: azúcar sobre `write_all` con los descriptores
  de `kernel-abi`.

## 3. Módulo `io`

`FdWriter` implementa `core::fmt::Write` sobre un descriptor. `stdout_write`,
`stderr_write` y `write_all` escriben el buffer completo. `print` y `eprint`
reciben `fmt::Arguments` y descartan el error de E/S, igual que un `printf` de
kernel que no puede hacer nada útil si la consola falla.

## 4. Módulo `init`

### 4.1 Plan

`InitPlan` es `Copy` y contiene:

- `hostname`;
- `shell` y `shell_args`;
- `mounts: &'static [MountSpec]`;
- `start_shell`.

`MountSpec` describe `source`, `target`, `fstype` y flags `MS_*`.

`InitPlan::DEFAULT` usa hostname `kernel`, `/bin/sh -i`, y monta `proc`, `sysfs`,
`devtmpfs` y `tmpfs` en `/proc`, `/sys`, `/dev` y `/tmp`.

### 4.2 Validación

`validate` comprueba:

- hostname no vacío, máximo 64 bytes y solo `[A-Za-z0-9._-]`;
- shell no vacío y absoluto;
- cada mount con `source` y `fstype` no vacíos y `target` absoluto;
- targets duplicados (comparación O(n²) sin asignar memoria).

`run` valida y devuelve `Ok(())`. Los pasos privilegiados no se simulan: el
esqueleto no debe mentir sobre haber montado nada.

### 4.3 Entrada

`init_main` valida `InitPlan::DEFAULT`, informa por stderr si falla y llama a
`rt::exit(0)` o `rt::exit(1)`. Más adelante aquí irán montajes, `sethostname`,
`fork`/`execve` del shell y el bucle de `wait4`.

## 5. Módulo `sh`

### 5.1 Tokenizador

`tokenize(&str) -> Result<Vec<String>, TokenizeError>` sigue reglas POSIX
básicas:

- separadores: espacio, tabulador, `\n`, `\r`;
- comillas simples literales;
- comillas dobles conservan espacios y permiten `\"`, `\\`, `\$`, ``\` `` y
  salto de línea escapado; cualquier otro `\x` conserva la barra;
- barra invertida fuera de comillas escapa el siguiente carácter;
- `#` al inicio de token inicia un comentario hasta fin de línea;
- las comillas vacías producen un token vacío;
- token adyacente a comillas se concatena (`a"b c"d` → `ab cd`).

Errores: `UnterminatedQuote(char)` y `TrailingEscape`. No se expanden
variables, globs ni se interpretan operadores.

### 5.2 Builtins

`Builtin` enumera `cd`, `echo`, `exit`, `export`, `pwd`, `set`, `unset`,
`true` y `false`. `Builtin::from_name` usa una tabla y comparación de bytes en
`const fn`; `detect_builtin` mira el primer token.

### 5.3 Comando

`Command::parse` tokeniza, toma el primer token como programa, el resto como
argumentos y resuelve el builtin. Devuelve `Ok(None)` para líneas vacías o
comentarios.

## 6. Módulo `compositor`

### 6.1 Tipos

- `Pixel`: `#[repr(C)]` BGRA de 4 bytes, con `BLACK`, `rgb` y `rgba`.
- `Rect`: `x`, `y`, `width`, `height`; `is_empty`, `right`, `bottom`,
  `contains` e `intersect` (con aritmética `i64`, sin overflow).
- `CompositorConfig`: resolución, `max_surfaces`, `damage_tracking`, `vsync`,
  `target_fps` y color de fondo. `DEFAULT` es 1920x1080, 64 superficies, 60
  FPS y negro.
- `CompositorError`: dimensiones, límite de superficies, frame rate o fallo de
  backend.

`validate` rechaza dimensiones cero, `max_surfaces == 0`, FPS fuera de
`1..=1000` y desbordamiento de `width * height * 4`.

### 6.2 Backend y bucle

`Backend` abstrae GOP/virtio-gpu/DRM:

```text
poll_event(timeout_ms) -> Result<Option<CompositorEvent>, CompositorError>
present(&[Rect])       -> Result<(), CompositorError>
```

`event_loop` valida la configuración, mantiene una lista de damage y:

- recorta cada `SurfaceDamaged`/`OutputDamaged` contra la pantalla y lo acumula
  si `damage_tracking` está activo;
- en `Present`, llama a `present` con el damage acumulado (o con la pantalla
  completa si el tracking está desactivado) y limpia la lista;
- termina con `Quit`;
- ignora eventos de ciclo de vida y timeouts (`None`) en este esqueleto.

No dibuja superficies ni hace page flip; eso corresponde al backend.

## 7. Dependencias y capas

```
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
