# kernel-user — documentación técnica

**Versión:** 0.2 · **Estado:** esqueletos compilables y probados en host, 23 tests

Documentación relacionada: [`interfaces.md`](interfaces.md) (API), [`estado-y-roadmap.md`](estado-y-roadmap.md) (estado),
[`estructura.md`](estructura.md) (árbol y límites) y
[`README.md` de docs](README.md) (índice).

Esta página es el índice de la documentación técnica. El contrato de cada tema
vive en `tecnica/`:

| Página | Contenido | Secciones |
|---|---|---|
| [`01-runtime-syscalls.md`](tecnica/01-runtime-syscalls.md) | `rt`, `io` e `init`: ABI, errores, E/S y plan de PID 1. | §2-§4 |
| [`02-shell.md`](tecnica/02-shell.md) | Tokenizador, builtins y `Command::parse`. | §5.1-§5.3 |
| [`03-compositor.md`](tecnica/03-compositor.md) | Tipos, configuración, `Backend` y bucle de damage. | §6.1-§6.2 |
| [`04-errores-tests-estado.md`](tecnica/04-errores-tests-estado.md) | Alcance, dependencias, pruebas y próximos pasos. | §1, §7-§9 |

Regla de lectura: empieza por la página del módulo que vas a tocar; consulta
`estructura.md` para el encaje y `README.md` de docs para el mapa de tareas.
Las referencias §N conservan la numeración de la antigua página única.
