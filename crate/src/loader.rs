use serde_json::Value;

use crate::font::{Canvas, HEIGHT, WIDTH};

#[derive(Debug, Clone, PartialEq)]
pub struct CustomContent {
    pub pixels: Vec<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
    pub reason: String,
}

impl LoadError {
    fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

pub fn parse_file(name: &str, bytes: &[u8]) -> Result<CustomContent, LoadError> {
    let ext = name
        .rsplit('.')
        .next()
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    match ext.as_str() {
        "xbm" => parse_xbm(bytes),
        "bmp" => parse_bmp(bytes),
        "json" => parse_json_layout(bytes),
        _ => Err(LoadError::new(format!(
            "unsupported file extension '{ext}' (use .xbm, .bmp or .json)"
        ))),
    }
}

/// Clean-room parser for X11 Bitmap (.xbm) C source arrays.
pub fn parse_xbm(bytes: &[u8]) -> Result<CustomContent, LoadError> {
    let text = std::str::from_utf8(bytes).map_err(|_| LoadError::new("XBM file is not UTF-8"))?;
    let width = parse_xbm_define(text, "_width")?;
    let height = parse_xbm_define(text, "_height")?;
    if width == 0 || height == 0 || width > 1024 || height > 1024 {
        return Err(LoadError::new("XBM dimensions must be 1..=1024"));
    }

    let body = text
        .split_once('{')
        .and_then(|(_, rest)| rest.split_once('}'))
        .map(|(inside, _)| inside)
        .ok_or_else(|| LoadError::new("XBM missing '{ ... }' byte array"))?;

    let mut data = Vec::new();
    for token in body.split([',', ' ', '\t', '\r', '\n']) {
        let t = token.trim();
        if t.is_empty() {
            continue;
        }
        let val = if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
            u8::from_str_radix(hex, 16)
                .map_err(|_| LoadError::new(format!("invalid hex byte '{t}'")))?
        } else {
            t.parse::<u8>()
                .map_err(|_| LoadError::new(format!("invalid byte '{t}'")))?
        };
        data.push(val);
    }

    let row_bytes = width.div_ceil(8);
    let expected = row_bytes * height;
    if data.len() < expected {
        return Err(LoadError::new(format!(
            "XBM has {} bytes, expected at least {expected}",
            data.len()
        )));
    }

    let mut out = vec![false; WIDTH * HEIGHT];
    let copy_w = width.min(WIDTH);
    let copy_h = height.min(HEIGHT);
    let ox = (WIDTH - copy_w) / 2;
    let oy = (HEIGHT - copy_h) / 2;

    for y in 0..copy_h {
        for x in 0..copy_w {
            let byte = data[y * row_bytes + x / 8];
            let bit = (byte >> (x % 8)) & 1;
            out[(oy + y) * WIDTH + (ox + x)] = bit == 1;
        }
    }
    Ok(CustomContent { pixels: out })
}

fn parse_xbm_define(text: &str, suffix: &str) -> Result<usize, LoadError> {
    for line in text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 3 && parts[0] == "#define" && parts[1].ends_with(suffix) {
            return parts[2]
                .parse::<usize>()
                .map_err(|_| LoadError::new(format!("invalid {suffix} value")));
        }
    }
    Err(LoadError::new(format!("missing #define *{suffix}")))
}

/// Clean-room parser for uncompressed BMP (1-bit, 24-bit, 32-bit).
pub fn parse_bmp(bytes: &[u8]) -> Result<CustomContent, LoadError> {
    if bytes.len() < 54 || &bytes[0..2] != b"BM" {
        return Err(LoadError::new("not a valid BMP file"));
    }
    let data_offset = read_u32_le(bytes, 10)? as usize;
    let dib_size = read_u32_le(bytes, 14)?;
    if dib_size < 40 {
        return Err(LoadError::new("unsupported BMP header"));
    }
    let w_raw = read_i32_le(bytes, 18)?;
    let h_raw = read_i32_le(bytes, 22)?;
    let bpp = read_u16_le(bytes, 28)?;
    let compression = read_u32_le(bytes, 30)?;
    if compression != 0 {
        return Err(LoadError::new("compressed BMP is not supported"));
    }
    if w_raw <= 0 || h_raw == 0 || w_raw > 2048 || h_raw.abs() > 2048 {
        return Err(LoadError::new("BMP dimensions out of range"));
    }
    let src_w = w_raw as usize;
    let src_h = h_raw.unsigned_abs() as usize;
    let top_down = h_raw < 0;

    let row_stride = (src_w * usize::from(bpp)).div_ceil(32) * 4;
    let needed = data_offset.saturating_add(row_stride.saturating_mul(src_h));
    if bytes.len() < needed {
        return Err(LoadError::new("BMP pixel data truncated"));
    }

    let mut out = vec![false; WIDTH * HEIGHT];
    for dy in 0..HEIGHT {
        let sy = (dy * src_h) / HEIGHT;
        let row_idx = if top_down { sy } else { src_h - 1 - sy };
        let row_start = data_offset + row_idx * row_stride;
        for dx in 0..WIDTH {
            let sx = (dx * src_w) / WIDTH;
            let on = match bpp {
                1 => {
                    let b = bytes[row_start + sx / 8];
                    ((b >> (7 - (sx % 8))) & 1) == 1
                }
                24 => {
                    let p = row_start + sx * 3;
                    let luma = (u32::from(bytes[p])
                        + u32::from(bytes[p + 1]) * 2
                        + u32::from(bytes[p + 2]))
                        / 4;
                    luma >= 128
                }
                32 => {
                    let p = row_start + sx * 4;
                    let luma = (u32::from(bytes[p])
                        + u32::from(bytes[p + 1]) * 2
                        + u32::from(bytes[p + 2]))
                        / 4;
                    luma >= 128 && bytes[p + 3] >= 128
                }
                _ => return Err(LoadError::new(format!("unsupported BMP bit depth {bpp}"))),
            };
            out[dy * WIDTH + dx] = on;
        }
    }
    Ok(CustomContent { pixels: out })
}

/// Clean-room parser for declarative JSON OLED layouts:
/// `{"title": "Node 1", "lines": ["TEMP 22.4C", "HUM  48%"], "bars": [{"label": "CPU", "value": 0.65}]}`
pub fn parse_json_layout(bytes: &[u8]) -> Result<CustomContent, LoadError> {
    let val: Value = serde_json::from_slice(bytes)
        .map_err(|e| LoadError::new(format!("invalid JSON layout: {e}")))?;
    let obj = val
        .as_object()
        .ok_or_else(|| LoadError::new("JSON layout root must be an object"))?;

    let mut canvas = Canvas::new();
    let title = obj
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or("CUSTOM OLED");
    canvas.draw_text(2, 3, title, 1);
    canvas.draw_hline(0, 14, WIDTH as i32);

    let mut y = 19;
    if let Some(lines) = obj.get("lines").and_then(Value::as_array) {
        for line in lines.iter().take(4) {
            if let Some(s) = line.as_str() {
                canvas.draw_text(2, y, s, 1);
                y += 10;
            }
        }
    }
    if let Some(bars) = obj.get("bars").and_then(Value::as_array) {
        for bar in bars.iter().take(2) {
            if y + 9 > HEIGHT as i32 {
                break;
            }
            let label = bar.get("label").and_then(Value::as_str).unwrap_or("");
            let value = bar.get("value").and_then(Value::as_f64).unwrap_or(0.0) as f32;
            canvas.draw_text(2, y, label, 1);
            let bar_x = (label.len() as i32 * 6 + 6).min(72);
            canvas.draw_progress_bar(bar_x, y - 1, WIDTH as i32 - bar_x - 2, 9, value);
            y += 12;
        }
    }

    let mut pixels = vec![false; WIDTH * HEIGHT];
    for (i, px) in canvas.rgba.as_chunks::<4>().0.iter().enumerate() {
        pixels[i] = px[0] > 0;
    }
    Ok(CustomContent { pixels })
}

fn read_u16_le(bytes: &[u8], off: usize) -> Result<u16, LoadError> {
    let slice = bytes
        .get(off..off + 2)
        .ok_or_else(|| LoadError::new("unexpected EOF"))?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32_le(bytes: &[u8], off: usize) -> Result<u32, LoadError> {
    let slice = bytes
        .get(off..off + 4)
        .ok_or_else(|| LoadError::new("unexpected EOF"))?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_i32_le(bytes: &[u8], off: usize) -> Result<i32, LoadError> {
    let slice = bytes
        .get(off..off + 4)
        .ok_or_else(|| LoadError::new("unexpected EOF"))?;
    Ok(i32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}
