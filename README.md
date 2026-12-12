# kernel-user

Userland de kernel: runtime de syscalls, `init`, shell y esqueleto de
compositor. Depende solo de `kernel-abi`, no usa crates externos y es `no_std`
fuera de tests.

Estado: compila y pasa 23 tests de host; es una biblioteca de usuario probada
en host, todavía no el `init` que arranca la imagen.

| Documento | Contenido |
|---|---|
| [`docs/proposito-y-capa.md`](docs/proposito-y-capa.md) | Propósito, capa, dependencias y workspace. |
| [`docs/interfaces.md`](docs/interfaces.md) | Tabla de API por módulo: `rt`, `io`, `init`, `sh` y `compositor`. |
| [`docs/estado-y-roadmap.md`](docs/estado-y-roadmap.md) | Estado, tests, límites y próximos pasos. |
| [`docs/build-y-testing.md`](docs/build-y-testing.md) | Comandos de test, check y comprobación bare-metal. |
| [`docs/licencia.md`](docs/licencia.md) | Licencia doble y archivos de licencia. |
| [`docs/tecnica.md`](docs/tecnica.md) | Índice de la documentación técnica por tema: runtime, shell, compositor y estado. |
| [`docs/estructura.md`](docs/estructura.md) | Árbol, responsabilidades, límites y dónde añadir código. |

Portal de documentación: [`docs/README.md`](docs/README.md) (índice y estado).

Licencia: doble GPL-3.0-or-later o comercial Kavrion - X - Xscriptor; ver [`LICENSE`](LICENSE), [`LICENSE-GPL-3.0`](LICENSE-GPL-3.0) y [`COMMERCIAL.md`](COMMERCIAL.md).
