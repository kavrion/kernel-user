# 5. Módulo `sh`

## 5.1 Tokenizador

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

## 5.2 Builtins

`Builtin` enumera `cd`, `echo`, `exit`, `export`, `pwd`, `set`, `unset`,
`true` y `false`. `Builtin::from_name` usa una tabla y comparación de bytes en
`const fn`; `detect_builtin` mira el primer token.

## 5.3 Comando

`Command::parse` tokeniza, toma el primer token como programa, el resto como
argumentos y resuelve el builtin. Devuelve `Ok(None)` para líneas vacías o
comentarios.

Volver al índice: [`tecnica.md`](../tecnica.md).
