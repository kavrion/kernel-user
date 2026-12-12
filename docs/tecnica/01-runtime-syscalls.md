# Runtime de syscalls, E/S e init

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

Volver al índice: [`tecnica.md`](../tecnica.md).
