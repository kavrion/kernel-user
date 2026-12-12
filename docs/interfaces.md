# Interfaces principales

Detalle canónico: [`tecnica/01-runtime-syscalls.md`](tecnica/01-runtime-syscalls.md) §2-§4, [`tecnica/02-shell.md`](tecnica/02-shell.md) §5 y [`tecnica/03-compositor.md`](tecnica/03-compositor.md) §6.

| Módulo | API |
|---|---|
| `rt` | `syscall0..6`, `check_result`, `write`, `read`, `exit`, `yield_now`, `getpid`, `write_all`, `print_bytes`, `eprint_bytes`, `ENOSYS` |
| `io` | `stdout_write`, `stderr_write`, `write_all`, `FdWriter`, `print`, `eprint` |
| `init` | `InitPlan` (con `DEFAULT`), `MountSpec`, `InitError`, `run`, `init_main` |
| `sh` | `tokenize`, `TokenizeError`, `Builtin`, `detect_builtin`, `Command::parse` |
| `compositor` | `CompositorConfig` (con `DEFAULT`), `CompositorError`, `CompositorEvent`, `Backend`, `event_loop`, `Rect`, `Pixel` |
