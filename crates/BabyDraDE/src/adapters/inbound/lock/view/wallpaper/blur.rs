use gtk4::gdk;
use gtk4::gdk_pixbuf::Pixbuf;
use gtk4::glib;
use gtk4::prelude::*;

pub(super) fn pixbuf_to_rgba(pixbuf: &Pixbuf) -> Option<(Vec<u8>, i32, i32)> {
    let rgba_pixbuf = if pixbuf.has_alpha() && pixbuf.n_channels() == 4 {
        pixbuf.clone()
    } else {
        pixbuf.add_alpha(false, 0, 0, 0).ok()?
    };
    let width = rgba_pixbuf.width();
    let height = rgba_pixbuf.height();
    let rowstride = rgba_pixbuf.rowstride() as usize;
    let tight_stride = (width as usize) * 4;
    let raw = rgba_pixbuf.read_pixel_bytes();
    let src = raw.as_ref();

    if rowstride == tight_stride {
        return Some((src.to_vec(), width, height));
    }

    let mut tight = Vec::with_capacity(tight_stride * height as usize);
    for y in 0..height as usize {
        let start = y * rowstride;
        let end = start + tight_stride;
        if end > src.len() {
            return None;
        }
        tight.extend_from_slice(&src[start..end]);
    }
    Some((tight, width, height))
}

pub(super) fn rgba_to_texture(rgba: Vec<u8>, width: i32, height: i32) -> gdk::Texture {
    let stride = (width as usize) * 4;
    let bytes = glib::Bytes::from_owned(rgba);
    gdk::MemoryTexture::new(width, height, gdk::MemoryFormat::R8g8b8a8, &bytes, stride).upcast()
}

fn add_rgba_pixel(sums: &mut [u32; 4], buf: &[u8], idx: usize) {
    for (sum, byte) in sums.iter_mut().zip(&buf[idx..idx + 4]) {
        *sum += u32::from(*byte);
    }
}

fn step_rgba_window(sums: &mut [u32; 4], buf: &[u8], out_idx: usize, in_idx: usize) {
    for ((sum, out_byte), in_byte) in sums
        .iter_mut()
        .zip(&buf[out_idx..out_idx + 4])
        .zip(&buf[in_idx..in_idx + 4])
    {
        *sum = *sum + u32::from(*in_byte) - u32::from(*out_byte);
    }
}

fn write_rgba_average(dst: &mut [u8], out: usize, sums: &[u32; 4], window: u32) {
    for (dst_byte, sum) in dst[out..out + 4].iter_mut().zip(sums) {
        *dst_byte = (*sum / window) as u8;
    }
}

fn clamped_index(coord: isize, limit: usize) -> usize {
    coord.clamp(0, limit as isize - 1) as usize
}

pub(super) fn box_blur_rgba_passes(
    buf: &mut [u8],
    width: usize,
    height: usize,
    radius: usize,
    passes: usize,
) {
    let required = width * height * 4;
    if width == 0 || height == 0 || radius == 0 || passes == 0 || buf.len() < required {
        return;
    }

    let mut temp = vec![0u8; buf.len()];
    let window = (radius * 2 + 1) as u32;
    let radius_i = radius as isize;

    for _ in 0..passes {
        for y in 0..height {
            let row_offset = y * width * 4;
            let mut sums = [0u32; 4];

            for dx in -radius_i..=radius_i {
                let x = clamped_index(dx, width);
                add_rgba_pixel(&mut sums, buf, row_offset + x * 4);
            }

            for x in 0..width {
                let out = row_offset + x * 4;
                write_rgba_average(&mut temp, out, &sums, window);

                let left_x = clamped_index(x as isize - radius_i, width);
                let right_x = clamped_index(x as isize + radius_i + 1, width);
                step_rgba_window(
                    &mut sums,
                    buf,
                    row_offset + left_x * 4,
                    row_offset + right_x * 4,
                );
            }
        }

        for x in 0..width {
            let mut sums = [0u32; 4];

            for dy in -radius_i..=radius_i {
                let y = clamped_index(dy, height);
                add_rgba_pixel(&mut sums, &temp, (y * width + x) * 4);
            }

            for y in 0..height {
                let out = (y * width + x) * 4;
                write_rgba_average(buf, out, &sums, window);

                let top_y = clamped_index(y as isize - radius_i, height);
                let bot_y = clamped_index(y as isize + radius_i + 1, height);
                step_rgba_window(
                    &mut sums,
                    &temp,
                    (top_y * width + x) * 4,
                    (bot_y * width + x) * 4,
                );
            }
        }
    }
}
