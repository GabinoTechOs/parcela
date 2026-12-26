# Parcela

Para Windows 11: cada pantalla tiene sus propios escritorios. Cambias el de una y las demás se quedan como están.

Gratis, en español, sin cuenta, sin permisos de administrador y sin conectarse a internet.

*[English below](#english)*

![La pantalla izquierda cambia de escritorio y la derecha se queda como está](docs/pantallas.svg)

> **Versión de prueba.** Funciona en el PC donde se ha hecho, con dos pantallas. Si algo falla en el tuyo, [cuéntalo](https://github.com/GabinoTechOs/parcela/issues).

## Descargar

**[Descargar Parcela para Windows 11 (x64)](https://github.com/GabinoTechOs/parcela/releases)**

1. Descomprime el ZIP en una carpeta fija, por ejemplo `C:\Parcela`.
2. Abre `parcela.exe`.

No está firmado, así que Windows puede avisar de que el editor es desconocido. En la página de descarga está el SHA-256 para comprobar el archivo.

## Usar

La primera vez salen los ajustes; después vive en el icono junto al reloj.

| Teclas | Qué hacen |
|---|---|
| Ctrl + Alt + ← / → | Escritorio anterior / siguiente de la pantalla donde está el ratón |
| Ctrl + Alt + Mayús + ← / → | Llevar la ventana al anterior / siguiente, e ir con ella |
| Win + Ctrl + Alt + 1 … 4 | Ir a un escritorio |
| Win + Ctrl + Alt + 0 | Mostrar todas las ventanas |

Se cambian en **Ajustes**, igual que cuántos escritorios tiene cada pantalla (de 2 a 4). No se abre con Windows si no lo marcas.

![Ventana de ajustes](docs/ajustes.png)

## Tus ventanas no se pierden

- Antes de ocultar una ventana, la apunta en el disco. Si no puede apuntarla, no la oculta.
- Un segundo proceso muy pequeño espera por si el programa se cierra de golpe y las muestra al momento.
- Si murieran los dos, vuelven al abrir el programa.
- Al salir, o con **Mostrar todas las ventanas**, aparecen todas.

## Límites

- Los programas de administrador, como el Administrador de tareas, no se pueden ocultar: se quedan a la vista y te avisa.
- Win + Ctrl + ← / → sigue cambiando los escritorios de Windows, en todas las pantallas a la vez.
- Al cerrar el programa se olvida qué ventana estaba en qué escritorio.
- Un juego a pantalla completa exclusiva no se oculta.
- Todavía no hay gestos táctiles.
- Falta comprobar en la práctica qué pasa al desconectar una pantalla, suspender el PC o reiniciar el Explorador de Windows. Está previsto y probado con simulaciones.

En reposo no gasta procesador y ocupa unos 22 MB de memoria, medido en un Ryzen 7 5800X.

## Privacidad

No se conecta a internet. Guarda los ajustes y qué ventanas están ocultas, sin sus títulos. Más en [PRIVACIDAD.md](PRIVACIDAD.md).

## Desinstalar

Desmarca **Abrir al encender el PC**, pulsa **Salir** en el icono junto al reloj y borra la carpeta.

## Compilar

Necesitas Windows 11, [Rust](https://rustup.rs) y las herramientas de C++ de Visual Studio 2022.

```
cargo build --release
cargo test
```

Las pruebas con ventanas de verdad abren las suyas y no tocan las tuyas:

```
cargo build --examples
cargo test --test real -- --ignored --test-threads=1 --skip relevo
```

El porqué de cada decisión está en [docs/estudio.md](docs/estudio.md).

Código con licencia [MIT](LICENSE).

## English

Parcela gives each monitor its own virtual desktops on Windows 11: switch one screen and the others stay put. Ctrl + Alt + ← / → switches the screen under the mouse; add Shift to take the active window with you; Win + Ctrl + Alt + 0 shows every window. Hidden windows are written to disk before they are hidden, and a tiny watchdog process brings them back at once if the program is killed. It uses only documented Windows functions, needs no admin rights and never goes online. Windows of elevated programs can't be hidden. The interface is in Spanish. This is a test release: portable, unsigned, on the [Releases](https://github.com/GabinoTechOs/parcela/releases) page.
