// El icono: dos pantallas, cada una con su escritorio. Lo usan la ventana, la bandeja y, al compilar, el .exe.

const FONDO: [f32; 3] = [31.0, 35.0, 58.0];
const CIELO: [f32; 3] = [108.0, 182.0, 255.0];
const MIEL: [f32; 3] = [255.0, 196.0, 87.0];

/// Imagen cuadrada en RGBA.
pub fn icono(tam: usize) -> Vec<u8> {
    const M: usize = 6;
    // Distancia al borde de un rectángulo redondeado con centro (cx, cy).
    let caja = |x: f32, y: f32, cx: f32, cy: f32, an: f32, al: f32, r: f32| ((x - cx).abs() - an + r).max(0.0).hypot(((y - cy).abs() - al + r).max(0.0)) - r;
    let mut salida = Vec::with_capacity(tam * tam * 4);
    for y in 0..tam {
        for x in 0..tam {
            let mut suma = [0f32; 4];
            for k in 0..M * M {
                let u = (x as f32 + ((k % M) as f32 + 0.5) / M as f32) / tam as f32 * 2.0 - 1.0;
                let v = (y as f32 + ((k / M) as f32 + 0.5) / M as f32) / tam as f32 * 2.0 - 1.0;
                if caja(u, v, 0.0, 0.0, 0.96, 0.96, 0.42) > 0.0 {
                    continue;
                }
                let mut c = FONDO;
                if caja(u, v, -0.4, -0.08, 0.33, 0.5, 0.1) < 0.0 {
                    c = CIELO;
                }
                if caja(u, v, 0.4, -0.08, 0.33, 0.5, 0.1) < 0.0 {
                    c = MIEL;
                }
                // Debajo, qué escritorio tiene cada una: primero y segundo.
                if tam > 20 {
                    for (cx, color, lleno) in [(-0.54, CIELO, true), (-0.26, CIELO, false), (0.26, MIEL, false), (0.54, MIEL, true)] {
                        if (u - cx).hypot(v - 0.66) < if lleno { 0.11 } else { 0.06 } {
                            c = color;
                        }
                    }
                }
                (0..3).for_each(|i| suma[i] += c[i]);
                suma[3] += 1.0;
            }
            let n = suma[3].max(1.0);
            salida.extend([suma[0] / n, suma[1] / n, suma[2] / n, suma[3] * 255.0 / (M * M) as f32].map(|x| x.round() as u8));
        }
    }
    salida
}

/// El mismo icono en el formato de Windows: cabecera, color de abajo arriba y máscara.
pub fn imagen(tam: usize) -> Vec<u8> {
    let mut v = 40u32.to_le_bytes().to_vec();
    v.extend((tam as u32).to_le_bytes());
    v.extend((tam as u32 * 2).to_le_bytes());
    v.extend([1, 0, 32, 0]);
    v.extend([0; 24]);
    for fila in icono(tam).chunks(tam * 4).rev() {
        v.extend(fila.chunks(4).flat_map(|p| [p[2], p[1], p[0], p[3]]));
    }
    v.resize(v.len() + tam.div_ceil(32) * 4 * tam, 0);
    v
}
