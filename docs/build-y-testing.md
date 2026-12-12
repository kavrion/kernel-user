# Build y testing

Detalle canónico: [§8 Pruebas](tecnica/04-errores-tests-estado.md#8-pruebas).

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
