Primera versión de prueba de Parcela: en Windows 11, cada pantalla con sus propios escritorios. Cambias el de una y las demás se quedan como están.

## Cómo usarla

1. Descarga `Parcela-0.1.1-windows-x64.zip` y descomprímelo en una carpeta fija, por ejemplo `C:\Parcela`.
2. Abre `parcela.exe`. Se queda en el icono junto al reloj.
3. Pon el ratón en una pantalla y pulsa **Ctrl + Alt + →** o **←**.

Si te falta una ventana, **Win + Ctrl + Alt + 0** las muestra todas.

## Antes de abrirla

El programa no está firmado y Windows puede avisar de que el editor es desconocido. Para comprobar que el archivo es el de esta página, compara el resultado con `SHA256SUMS.txt`:

```powershell
Get-FileHash .\Parcela-0.1.1-windows-x64.zip
```

## Es una versión de prueba

- Solo se ha usado en un PC, con dos pantallas.
- Falta comprobar en la práctica qué pasa al desconectar una pantalla, suspender el PC o reiniciar el Explorador de Windows. Está previsto en el programa y probado con simulaciones.
- Los programas de administrador no se pueden ocultar: se quedan a la vista.

Si algo falla, [cuéntalo](https://github.com/GabinoTechOs/parcela/issues).
