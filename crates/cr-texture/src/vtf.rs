//! cr-texture::vtf — decodificador de VTF (v7.0–7.5) a RGBA.
//!
//! Decodifica el mipmap de mayor resolución (mip 0), primer fotograma y
//! primera cara. Formatos soportados: RGBA8888, BGRA8888, RGB888, BGR888,
//! DXT1, DXT3 y DXT5.
//!
//! Referencia de layout: mipmaps de menor a mayor; en 7.3+ los datos se
//! localizan por la tabla de recursos.

use cr_app::texture::{RgbaImage, TextureDecoder, TextureError};

const SIGNATURE: &[u8; 4] = b"VTF\0";
const HEADER_MIN: usize = 64;
const RESOURCE_TABLE_START: usize = 80;

const FMT_RGBA8888: i32 = 0;
const FMT_RGB888: i32 = 2;
const FMT_BGR888: i32 = 3;
const FMT_BGRA8888: i32 = 12;
const FMT_DXT1: i32 = 13;
const FMT_DXT3: i32 = 14;
const FMT_DXT5: i32 = 15;

const FLAG_ENVMAP: u32 = 0x4000;
const RESOURCE_FLAG_NO_DATA: u8 = 0x2;

/// Límite de píxeles (16.7 Mpx, el máximo que maneja el motor) para evitar
/// asignaciones absurdas desde cabeceras maliciosas.
const MAX_PIXELS: u64 = 16_777_216;

const TAG_HIGH_RES: [u8; 3] = [0x30, 0x00, 0x00];

/// Decodificador VTF.
#[derive(Debug, Default, Clone, Copy)]
pub struct VtfDecoder;

impl TextureDecoder for VtfDecoder {
    fn decode(&self, bytes: &[u8]) -> Result<RgbaImage, TextureError> {
        decode(bytes)
    }
}

struct Header {
    major: u32,
    minor: u32,
    header_size: usize,
    width: u32,
    height: u32,
    flags: u32,
    frames: u32,
    first_frame: i16,
    format: i32,
    mip_count: u32,
    low_res_format: i32,
    low_res_width: u32,
    low_res_height: u32,
}

impl Header {
    fn read(data: &[u8]) -> Result<Self, TextureError> {
        if data.len() < 4 || &data[0..4] != SIGNATURE {
            return Err(TextureError::NotVtf);
        }
        if data.len() < HEADER_MIN {
            return Err(TextureError::Truncated);
        }

        let major = read_u32(data, 4)?;
        let minor = read_u32(data, 8)?;
        let header_size = read_u32(data, 12)? as usize;
        let width = read_u16(data, 16)? as u32;
        let height = read_u16(data, 18)? as u32;
        let flags = read_u32(data, 20)?;
        let frames = (read_u16(data, 24)? as u32).max(1);
        let first_frame = read_u16(data, 26)? as i16;
        let format = read_i32(data, 52)?;
        let mip_count = read_u8(data, 56)? as u32;
        let low_res_format = read_i32(data, 57)?;
        let low_res_width = read_u8(data, 61)? as u32;
        let low_res_height = read_u8(data, 62)? as u32;

        Ok(Self {
            major,
            minor,
            header_size,
            width,
            height,
            flags,
            frames,
            first_frame,
            format,
            mip_count,
            low_res_format,
            low_res_width,
            low_res_height,
        })
    }

    fn is_7_3_or_newer(&self) -> bool {
        self.major > 7 || (self.major == 7 && self.minor >= 3)
    }

    fn mip_count(&self) -> u32 {
        self.mip_count.max(1)
    }

    fn faces(&self) -> u32 {
        if self.flags & FLAG_ENVMAP == 0 {
            return 1;
        }
        // En versiones < 7.5, firstFrame == -1 implica 7 caras.
        if self.first_frame == -1 && !(self.major > 7 || (self.major == 7 && self.minor >= 5)) {
            7
        } else {
            6
        }
    }
}

fn decode(data: &[u8]) -> Result<RgbaImage, TextureError> {
    let header = Header::read(data)?;

    if header.width == 0 || header.height == 0 {
        return Err(TextureError::Truncated);
    }
    let pixels = header.width as u64 * header.height as u64;
    if pixels > MAX_PIXELS {
        return Err(TextureError::Truncated);
    }

    if !is_supported_format(header.format) {
        return Err(TextureError::Unsupported(header.format as u32));
    }

    let mip_start = mip_data_start(data, &header)?;
    let layers = header.frames as u64 * header.faces() as u64;

    // Offset de mip 0 = suma de los mips menores (que se almacenan primero).
    let mut offset: u64 = 0;
    for level in 1..header.mip_count() {
        let w = shift_dim(header.width, level);
        let h = shift_dim(header.height, level);
        let size = mip_size(header.format, w, h).ok_or(TextureError::Truncated)?;
        let layer_size = size.checked_mul(layers).ok_or(TextureError::Truncated)?;
        offset = offset
            .checked_add(layer_size)
            .ok_or(TextureError::Truncated)?;
    }

    let mip0_size = mip_size(header.format, header.width, header.height)
        .ok_or(TextureError::Truncated)? as usize;
    let start = (mip_start as u64)
        .checked_add(offset)
        .ok_or(TextureError::Truncated)? as usize;
    let end = start
        .checked_add(mip0_size)
        .ok_or(TextureError::Truncated)?;
    if end > data.len() {
        return Err(TextureError::Truncated);
    }

    let pixels = decode_mip0(
        header.format,
        header.width,
        header.height,
        &data[start..end],
    )?;

    Ok(RgbaImage {
        width: header.width,
        height: header.height,
        pixels,
    })
}

/// Offset absoluto del inicio de los mipmaps (antes del mip 0).
fn mip_data_start(data: &[u8], header: &Header) -> Result<usize, TextureError> {
    if header.is_7_3_or_newer()
        && let Some(offset) = find_resource(data, header.header_size, TAG_HIGH_RES)?
    {
        return Ok(offset);
    }

    // Layout secuencial: header, [low-res image], mipmaps.
    let mut start = header.header_size;
    if header.low_res_format != -1 && header.low_res_width > 0 && header.low_res_height > 0 {
        let size = lowres_size(header.low_res_width, header.low_res_height)
            .ok_or(TextureError::Truncated)?;
        start = start
            .checked_add(size as usize)
            .ok_or(TextureError::Truncated)?;
    }
    Ok(start)
}

/// Busca un tag en la tabla de recursos (7.3+), dentro de `[80, header_size)`.
fn find_resource(
    data: &[u8],
    header_size: usize,
    tag: [u8; 3],
) -> Result<Option<usize>, TextureError> {
    if data.len() < RESOURCE_TABLE_START {
        return Err(TextureError::Truncated);
    }
    let num_resources = read_u32(data, 68)? as usize;
    let table_end = header_size.min(data.len());

    let mut offset = RESOURCE_TABLE_START;
    for _ in 0..num_resources {
        if offset + 8 > table_end {
            break;
        }
        let entry_tag = [data[offset], data[offset + 1], data[offset + 2]];
        let flags = data[offset + 3];
        let data_offset = u32::from_le_bytes([
            data[offset + 4],
            data[offset + 5],
            data[offset + 6],
            data[offset + 7],
        ]) as usize;
        if entry_tag == tag {
            if flags & RESOURCE_FLAG_NO_DATA != 0 {
                return Ok(None);
            }
            return Ok(Some(data_offset));
        }
        offset += 8;
    }
    Ok(None)
}

fn is_supported_format(format: i32) -> bool {
    matches!(
        format,
        FMT_RGBA8888 | FMT_RGB888 | FMT_BGR888 | FMT_BGRA8888 | FMT_DXT1 | FMT_DXT3 | FMT_DXT5
    )
}

/// `dim >> level`, con 0→1 para no colapsar a cero.
fn shift_dim(dim: u32, level: u32) -> u32 {
    let shifted = if level >= 32 { 0 } else { dim >> level };
    shifted.max(1)
}

fn mip_size(format: i32, width: u32, height: u32) -> Option<u64> {
    let w = width.max(1) as u64;
    let h = height.max(1) as u64;
    match format {
        FMT_RGBA8888 | FMT_BGRA8888 => w.checked_mul(h)?.checked_mul(4),
        FMT_RGB888 | FMT_BGR888 => w.checked_mul(h)?.checked_mul(3),
        FMT_DXT1 => blocks(w, h)?.checked_mul(8),
        FMT_DXT3 | FMT_DXT5 => blocks(w, h)?.checked_mul(16),
        _ => None,
    }
}

fn blocks(w: u64, h: u64) -> Option<u64> {
    let bx = w.div_ceil(4);
    let by = h.div_ceil(4);
    bx.checked_mul(by)
}

fn lowres_size(width: u32, height: u32) -> Option<u64> {
    blocks(width as u64, height as u64)?.checked_mul(8)
}

fn decode_mip0(format: i32, width: u32, height: u32, src: &[u8]) -> Result<Vec<u8>, TextureError> {
    let pixel_count = width as usize * height as usize;
    let mut out = vec![0u8; pixel_count * 4];

    match format {
        FMT_RGBA8888 => {
            let len = out.len();
            if src.len() < len {
                return Err(TextureError::Truncated);
            }
            out.copy_from_slice(&src[..len]);
        }
        FMT_BGRA8888 => {
            for i in 0..pixel_count {
                let s = i * 4;
                let d = i * 4;
                out[d] = src[s + 2];
                out[d + 1] = src[s + 1];
                out[d + 2] = src[s];
                out[d + 3] = src[s + 3];
            }
        }
        FMT_RGB888 => {
            for i in 0..pixel_count {
                let s = i * 3;
                let d = i * 4;
                out[d] = src[s];
                out[d + 1] = src[s + 1];
                out[d + 2] = src[s + 2];
                out[d + 3] = 255;
            }
        }
        FMT_BGR888 => {
            for i in 0..pixel_count {
                let s = i * 3;
                let d = i * 4;
                out[d] = src[s + 2];
                out[d + 1] = src[s + 1];
                out[d + 2] = src[s];
                out[d + 3] = 255;
            }
        }
        FMT_DXT1 | FMT_DXT3 | FMT_DXT5 => {
            decode_blocks(format, width, height, src, &mut out)?;
        }
        _ => return Err(TextureError::Unsupported(format as u32)),
    }

    Ok(out)
}

fn decode_blocks(
    format: i32,
    width: u32,
    height: u32,
    src: &[u8],
    out: &mut [u8],
) -> Result<(), TextureError> {
    let block_size = if format == FMT_DXT1 { 8 } else { 16 };
    let blocks_x = width.div_ceil(4) as usize;
    let blocks_y = height.div_ceil(4) as usize;

    for by in 0..blocks_y {
        for bx in 0..blocks_x {
            let offset = (by * blocks_x + bx) * block_size;
            if offset + block_size > src.len() {
                return Err(TextureError::Truncated);
            }
            let block = &src[offset..offset + block_size];
            let mut rgba = [0u8; 64];
            match format {
                FMT_DXT1 => decode_dxt1_block(block, &mut rgba),
                FMT_DXT3 => decode_dxt3_block(block, &mut rgba),
                FMT_DXT5 => decode_dxt5_block(block, &mut rgba),
                _ => return Err(TextureError::Unsupported(format as u32)),
            }

            for py in 0..4u32 {
                for px in 0..4u32 {
                    let x = bx as u32 * 4 + px;
                    let y = by as u32 * 4 + py;
                    if x < width && y < height {
                        let dst = (y as usize * width as usize + x as usize) * 4;
                        let src_px = (py as usize * 4 + px as usize) * 4;
                        out[dst..dst + 4].copy_from_slice(&rgba[src_px..src_px + 4]);
                    }
                }
            }
        }
    }
    Ok(())
}

fn decode_dxt1_block(block: &[u8], out: &mut [u8; 64]) {
    let color0 = u16::from_le_bytes([block[0], block[1]]);
    let color1 = u16::from_le_bytes([block[2], block[3]]);
    let indices = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
    let colors = dxt_colors(color0, color1, color0 > color1);
    for i in 0..16 {
        let idx = ((indices >> (2 * i)) & 0x3) as usize;
        out[i * 4..i * 4 + 4].copy_from_slice(&colors[idx]);
    }
}

fn decode_dxt3_block(block: &[u8], out: &mut [u8; 64]) {
    let color0 = u16::from_le_bytes([block[8], block[9]]);
    let color1 = u16::from_le_bytes([block[10], block[11]]);
    let indices = u32::from_le_bytes([block[12], block[13], block[14], block[15]]);
    let colors = dxt_colors(color0, color1, true);
    let alpha_bits = u64::from_le_bytes(block[0..8].try_into().unwrap_or([0u8; 8]));
    for i in 0..16 {
        let idx = ((indices >> (2 * i)) & 0x3) as usize;
        let alpha = (((alpha_bits >> (4 * i)) & 0xF) as u8) * 17;
        out[i * 4..i * 4 + 4].copy_from_slice(&colors[idx]);
        out[i * 4 + 3] = alpha;
    }
}

fn decode_dxt5_block(block: &[u8], out: &mut [u8; 64]) {
    let alphas = dxt5_alphas(block[0], block[1]);
    let alpha_indices = u64::from_le_bytes([
        block[2], block[3], block[4], block[5], block[6], block[7], 0, 0,
    ]);

    let color0 = u16::from_le_bytes([block[8], block[9]]);
    let color1 = u16::from_le_bytes([block[10], block[11]]);
    let indices = u32::from_le_bytes([block[12], block[13], block[14], block[15]]);
    let colors = dxt_colors(color0, color1, true);

    for i in 0..16 {
        let idx = ((indices >> (2 * i)) & 0x3) as usize;
        let alpha_idx = ((alpha_indices >> (3 * i)) & 0x7) as usize;
        out[i * 4..i * 4 + 4].copy_from_slice(&colors[idx]);
        out[i * 4 + 3] = alphas[alpha_idx];
    }
}

fn dxt_colors(color0: u16, color1: u16, four_color: bool) -> [[u8; 4]; 4] {
    let [r0, g0, b0] = rgb565(color0);
    let [r1, g1, b1] = rgb565(color1);

    let mut colors = [[0u8; 4]; 4];
    colors[0] = [r0, g0, b0, 255];
    colors[1] = [r1, g1, b1, 255];
    if four_color {
        colors[2] = [mid(2, r0, r1, 3), mid(2, g0, g1, 3), mid(2, b0, b1, 3), 255];
        colors[3] = [mid(1, r0, r1, 3), mid(1, g0, g1, 3), mid(1, b0, b1, 3), 255];
    } else {
        colors[2] = [avg(r0, r1), avg(g0, g1), avg(b0, b1), 255];
        colors[3] = [0, 0, 0, 0];
    }
    colors
}

fn dxt5_alphas(a0: u8, a1: u8) -> [u8; 8] {
    let mut alphas = [0u8; 8];
    alphas[0] = a0;
    alphas[1] = a1;
    if a0 > a1 {
        for i in 1..7u32 {
            alphas[i as usize + 1] = (((7 - i) * a0 as u32 + i * a1 as u32) / 7) as u8;
        }
    } else {
        for i in 1..5u32 {
            alphas[i as usize + 1] = (((5 - i) * a0 as u32 + i * a1 as u32) / 5) as u8;
        }
        alphas[6] = 0;
        alphas[7] = 255;
    }
    alphas
}

fn rgb565(color: u16) -> [u8; 3] {
    let r = (color >> 11) & 0x1F;
    let g = (color >> 5) & 0x3F;
    let b = color & 0x1F;
    [
        ((r << 3) | (r >> 2)) as u8,
        ((g << 2) | (g >> 4)) as u8,
        ((b << 3) | (b >> 2)) as u8,
    ]
}

fn mid(weight0: u32, a: u8, b: u8, weight_sum: u32) -> u8 {
    ((weight0 * a as u32 + (weight_sum - weight0) * b as u32) / weight_sum) as u8
}

fn avg(a: u8, b: u8) -> u8 {
    ((a as u32 + b as u32) / 2) as u8
}

fn read_u8(data: &[u8], offset: usize) -> Result<u8, TextureError> {
    data.get(offset).copied().ok_or(TextureError::Truncated)
}

fn read_u16(data: &[u8], offset: usize) -> Result<u16, TextureError> {
    let bytes = data
        .get(offset..offset + 2)
        .ok_or(TextureError::Truncated)?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn read_u32(data: &[u8], offset: usize) -> Result<u32, TextureError> {
    let bytes = data
        .get(offset..offset + 4)
        .ok_or(TextureError::Truncated)?;
    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn read_i32(data: &[u8], offset: usize) -> Result<i32, TextureError> {
    let bytes = data
        .get(offset..offset + 4)
        .ok_or(TextureError::Truncated)?;
    Ok(i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}
