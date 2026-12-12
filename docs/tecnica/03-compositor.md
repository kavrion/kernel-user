# 6. Módulo `compositor`

## 6.1 Tipos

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

## 6.2 Backend y bucle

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

Volver al índice: [`tecnica.md`](../tecnica.md).
