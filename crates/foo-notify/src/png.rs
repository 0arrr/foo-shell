//! Un codificador de PNG mínimo, para las imágenes de las notificaciones.
//!
//! Algunas aplicaciones (Telegram, Discord, los reproductores de música) mandan la imagen de una
//! notificación como píxeles crudos en el hint `image-data`. La UI necesita un archivo, así que acá
//! se lo convierte a PNG. No comprime (usa bloques «almacenados» de deflate): las imágenes son
//! chicas y viven poco, y así no hace falta una dependencia.

/// Lo más grande que se acepta de lado: por encima de esto no es un ícono de notificación y
/// ocuparía mucha memoria (1024 × 1024 × 4 son 4 MiB).
pub const MAX_SIDE: usize = 1024;

/// Codifica una imagen de 8 bits por canal. `pixels` son las filas seguidas y sin relleno, con
/// `channels` canales por píxel (3: RGB, 4: RGBA). `None` si las medidas no corresponden.
pub fn encode(width: usize, height: usize, channels: usize, pixels: &[u8]) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE || !(channels == 3 || channels == 4)
    {
        return None;
    }
    let row = width * channels;
    if pixels.len() != row * height {
        return None;
    }

    // Cada fila lleva delante un byte de filtro (0: sin filtro).
    let mut raw = Vec::with_capacity((row + 1) * height);
    for line in pixels.chunks(row) {
        raw.push(0);
        raw.extend_from_slice(line);
    }

    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(width as u32).to_be_bytes());
    ihdr.extend_from_slice(&(height as u32).to_be_bytes());
    // 8 bits; tipo de color 2 (RGB) o 6 (RGBA); sin entrelazado.
    ihdr.extend_from_slice(&[8, if channels == 4 { 6 } else { 2 }, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &zlib_stored(&raw));
    chunk(&mut out, b"IEND", &[]);
    Some(out)
}

/// Un flujo zlib con bloques de deflate sin comprimir.
fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    if data.is_empty() {
        out.extend_from_slice(&[1, 0, 0, 0xff, 0xff]);
    }
    let mut blocks = data.chunks(65_535).peekable();
    while let Some(block) = blocks.next() {
        let last = blocks.peek().is_none();
        out.push(u8::from(last));
        out.extend_from_slice(&(block.len() as u16).to_le_bytes());
        out.extend_from_slice(&(!(block.len() as u16)).to_le_bytes());
        out.extend_from_slice(block);
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + u32::from(byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    (b << 16) | a
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xedb8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un lector mínimo de PNG (solo lo que escribe `encode`): valida las firmas, los CRC y la
    /// suma de Adler y devuelve (ancho, alto, canales, píxeles).
    fn decode(png: &[u8]) -> (usize, usize, usize, Vec<u8>) {
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        let (mut at, mut header, mut idat) = (8, None, Vec::new());
        while at < png.len() {
            let len = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
            let kind = &png[at + 4..at + 8];
            let data = &png[at + 8..at + 8 + len];
            let crc = u32::from_be_bytes(png[at + 8 + len..at + 12 + len].try_into().unwrap());
            assert_eq!(crc, crc32(&png[at + 4..at + 8 + len]), "CRC de {}", String::from_utf8_lossy(kind));
            match kind {
                b"IHDR" => header = Some(data.to_vec()),
                b"IDAT" => idat.extend_from_slice(data),
                _ => {}
            }
            at += 12 + len;
        }
        let h = header.unwrap();
        let (w, ht) = (
            u32::from_be_bytes(h[0..4].try_into().unwrap()) as usize,
            u32::from_be_bytes(h[4..8].try_into().unwrap()) as usize,
        );
        let channels = if h[9] == 6 { 4 } else { 3 };
        // zlib: 2 bytes de cabecera, bloques almacenados y 4 bytes de Adler.
        assert_eq!(&idat[..2], [0x78, 0x01]);
        let (mut raw, mut i) = (Vec::new(), 2);
        loop {
            let last = idat[i] & 1 == 1;
            let len = u16::from_le_bytes([idat[i + 1], idat[i + 2]]) as usize;
            let nlen = u16::from_le_bytes([idat[i + 3], idat[i + 4]]);
            assert_eq!(nlen, !(len as u16));
            raw.extend_from_slice(&idat[i + 5..i + 5 + len]);
            i += 5 + len;
            if last {
                break;
            }
        }
        assert_eq!(u32::from_be_bytes(idat[i..i + 4].try_into().unwrap()), adler32(&raw));
        let row = w * channels;
        let mut pixels = Vec::new();
        for line in raw.chunks(row + 1) {
            assert_eq!(line[0], 0, "sin filtro");
            pixels.extend_from_slice(&line[1..]);
        }
        (w, ht, channels, pixels)
    }

    #[test]
    fn the_known_checksums_are_right() {
        // Valores de referencia de la propia especificación y de zlib.
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert_eq!(adler32(b"Wikipedia"), 0x11e6_0398);
    }

    #[test]
    fn roundtrips_rgba_and_rgb() {
        let rgba: Vec<u8> = (0..(5 * 3 * 4)).map(|i| (i * 7 % 256) as u8).collect();
        let png = encode(5, 3, 4, &rgba).unwrap();
        assert_eq!(decode(&png), (5, 3, 4, rgba));
        let rgb: Vec<u8> = (0..(4 * 4 * 3)).map(|i| (i * 11 % 256) as u8).collect();
        assert_eq!(decode(&encode(4, 4, 3, &rgb).unwrap()), (4, 4, 3, rgb));
    }

    #[test]
    fn a_big_image_needs_several_blocks() {
        // 200 × 200 × 4 son 160 000 bytes: más que un bloque de 65 535.
        let pixels: Vec<u8> = (0..200 * 200 * 4).map(|i| (i % 251) as u8).collect();
        let png = encode(200, 200, 4, &pixels).unwrap();
        assert_eq!(decode(&png).3, pixels);
    }

    #[test]
    fn wrong_measures_are_rejected() {
        assert!(encode(0, 4, 4, &[]).is_none());
        assert!(encode(4, 0, 4, &[]).is_none());
        assert!(encode(2, 2, 4, &[0; 15]).is_none(), "faltan bytes");
        assert!(encode(2, 2, 4, &[0; 17]).is_none(), "sobran bytes");
        assert!(encode(2, 2, 2, &[0; 8]).is_none(), "canales raros");
        assert!(encode(MAX_SIDE + 1, 1, 4, &vec![0; (MAX_SIDE + 1) * 4]).is_none(), "demasiado grande");
    }
}
