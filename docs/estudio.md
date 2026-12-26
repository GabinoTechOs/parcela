# Estudio previo (26 de diciembre de 2026)

## Qué hay ya

| | Cómo oculta | Bien | Mal |
|---|---|---|---|
| [IndepenDesk](https://github.com/harungecit/IndepenDesk) 0.4 (C#, MIT) | `ShowWindow` | Sencillo, 8 idiomas, escritorios que se crean solos | Apunta las ventanas **después** de ocultarlas y sin vigilante: si muere en medio, se pierden. Identifica cada ventana solo por su número. Ctrl + Alt + número bloquea @ y # en teclados españoles. Se abre con Windows sin preguntar. |
| [des-k](https://github.com/CanaanGM/des-k) 0.11 (Rust, GPL-3.0) | Función interna de Windows sin documentar | El más completo: buscador, vista general, gestos, fondos | Si se cierra a la fuerza hay que volver a abrirlo para recuperar ([issue 50](https://github.com/CanaanGM/des-k/issues/50)). Pide administrador. Ocupa Win + Tab y Win + 1…9. Puede romperse con una actualización de Windows. En inglés. |
| [Souli Desktops](https://apps.microsoft.com/detail/9NGQZM4G06F9) (Tienda, gratis, cerrado) | No lo dice | Sin administrador, oculta también programas de administrador, firmado por la Tienda | Publicado el 8 de diciembre de 2026, sin valoraciones. Alemán e inglés. |
| [Independent Virtual Desktops](https://apps.microsoft.com/detail/9N99RCLGXK7M) (Tienda, gratis, cerrado) | No lo dice | Gestos y selector visual | A una persona no le funcionó en 25H2 y a otra solo como administrador. En inglés. |

No se ha probado ninguno en este PC. La tabla sale de su documentación, sus incidencias, los comentarios de la
[petición 58](https://github.com/microsoft/PowerToys/issues/58) y, en IndepenDesk, su código. De des-k solo se leyó la
documentación y las incidencias; no se ha copiado código de ninguno.

## Conclusión

El hueco es más pequeño de lo que parecía: quien solo quiera la función ya tiene opciones gratis, y des-k hace más cosas.
Lo que ninguna junta: código abierto, español, sin administrador, recuperación automática al momento y solo funciones
documentadas de Windows. Merece la pena si se quiere exactamente eso, no como «el único que lo hace».

## Formas de ocultar, medidas aquí (Windows 11, compilación 26300)

| | `ShowWindow` | Tapar (interna) | Tapar (`DwmSetWindowAttribute`) | Mover fuera |
|---|---|---|---|---|
| Funciona con ventanas ajenas | Sí | Sí | No (acceso denegado) | Sí |
| Avisa a la barra de tareas | Sí, quita el botón | No, el botón se queda | – | No, se queda |
| Alt + Tab | Sale de la lista (1) | Sale (1) | – | Se queda (1) |
| Vuelve minimizada o maximizada igual | Sí | Sí | – | La maximizada queda descolocada si algo falla |
| Vídeo y sonido en Edge | Siguen; deja de dibujar | Siguen; dibuja como si se viera | – | Siguen; deja de dibujar |
| El programa se entera | Sí | No | – | No |
| Programas de administrador | No | Sí, según des-k y Souli (2) | – | No |
| Documentada por Microsoft | Sí | No | Sí | Sí |

(1) Deducido de las reglas de Windows, no visto en pantalla. (2) No comprobado aquí.

**Elegida: `ShowWindow`** (en su variante que no espera, `ShowWindowAsync`): está documentada, no gasta gráfica con lo que
no se ve, quita el botón de la barra y cualquier proceso puede deshacerla. A cambio no oculta programas de administrador; se avisa.

## Lo que enseñaron las pruebas

- Windows no oculta al momento: deja la orden en la cola de cada programa. Mirar las ventanas justo después engañaba al
  programa y una se perdía. Ahora no se da por vista hasta pasado un segundo, y siempre con una orden de mostrar detrás.
- Lo mismo al recuperar: una ventana que aún se veía podía ocultarse después de morir el programa. El vigilante ordena
  mostrar todas las apuntadas, se vean o no.
- Ctrl + Alt es AltGr. Los atajos de fábrica no usan Ctrl + Alt + número y los ajustes rechazan los que escriben algo.
