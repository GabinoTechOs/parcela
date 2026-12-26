# Parcela

Para Windows 11: cada pantalla tiene sus propios escritorios. Cambias el de una y las demás se quedan como están.

Gratis, en español, sin cuenta, sin permisos de administrador y sin conectarse a internet.

## Empezar

Abre `parcela.exe`. La primera vez salen los ajustes; después vive en el icono junto al reloj.

| Teclas | Qué hacen |
|---|---|
| Ctrl + Alt + ← / → | Escritorio anterior / siguiente de la pantalla donde está el ratón |
| Ctrl + Alt + Mayús + ← / → | Llevar la ventana al anterior / siguiente, e ir con ella |
| Win + Ctrl + Alt + 1 … 4 | Ir a un escritorio |
| Win + Ctrl + Alt + 0 | Mostrar todas las ventanas |

Se cambian en **Ajustes**, igual que cuántos escritorios tiene cada pantalla (de 2 a 4). No se abre con Windows si no lo marcas.

## Tus ventanas no se pierden

- Antes de ocultar una ventana, la apunta en el disco. Si no puede apuntarla, no la oculta.
- Un segundo proceso muy pequeño espera por si el programa se cierra de golpe y las muestra al momento.
- Si murieran los dos, vuelven al abrir el programa.
- Al salir, o con **Mostrar todas las ventanas**, aparecen todas.

## Si usabas la versión llamada «Escritorios»

Abre `parcela.exe`: te propone cerrar la anterior, muestra sus ventanas y conserva tus ajustes si las dos carpetas están juntas.

## Límites

- Los programas de administrador, como el Administrador de tareas, no se pueden ocultar: se quedan a la vista y te avisa.
- Win + Ctrl + ← / → sigue cambiando los escritorios de Windows, en todas las pantallas a la vez.
- Al cerrar el programa se olvida qué ventana estaba en qué escritorio.
- Un juego a pantalla completa exclusiva no se oculta.
- Todavía no hay gestos táctiles.

## Compilar

```
cargo build --release
cargo test
```

Las pruebas con ventanas de verdad abren las suyas y no tocan las tuyas:

```
cargo build --examples
cargo test --test real -- --ignored --test-threads=1
```

El porqué de cada decisión está en [docs/estudio.md](docs/estudio.md).

Licencia MIT.
