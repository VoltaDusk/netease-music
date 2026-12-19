use gpui::{Hsla, RenderImage};
use image::{Frame, Rgba, RgbaImage};
use qrcode::QrCode;
use reqwest::Client;
use smallvec::smallvec;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::Semaphore;

const MAX_CACHED_IMAGES: usize = 120;
const MAX_FAILED_URLS: usize = 500;
const MAX_DECODED_DIM: u32 = 160;
const MAX_CONCURRENT_FETCHES: usize = 6;
const APP_LOGO_PNG: &[u8] = include_bytes!("../assets/app_logo.png");

struct CacheEntry {
    image: Arc<RenderImage>,
    dominant_color: Option<Hsla>,
    last_used: u64,
}

pub struct ImageCache {
    entries: HashMap<String, CacheEntry>,
    tick: u64,
    pending: HashSet<String>,
    failed: HashSet<String>,
    to_drop: Vec<Arc<RenderImage>>,
    fallback_cover: Arc<RenderImage>,
    app_logo: Arc<RenderImage>,
    pub semaphore: Arc<Semaphore>,
}

impl ImageCache {
    pub fn new() -> Self {
        let fallback_cover = Arc::new(build_fallback_cover());
        let app_logo = decode_bytes_to_render_image(APP_LOGO_PNG)
            .unwrap_or_else(|| fallback_cover.clone());
        Self {
            entries: HashMap::new(),
            tick: 0,
            pending: HashSet::new(),
            failed: HashSet::new(),
            to_drop: Vec::new(),
            fallback_cover,
            app_logo,
            semaphore: Arc::new(Semaphore::new(MAX_CONCURRENT_FETCHES)),
        }
    }

    pub fn fallback(&self) -> Arc<RenderImage> {
        self.fallback_cover.clone()
    }

    pub fn app_logo(&self) -> Arc<RenderImage> {
        self.app_logo.clone()
    }

    pub fn get(&mut self, url: &str) -> Option<Arc<RenderImage>> {
        self.tick = self.tick.wrapping_add(1);
        let now = self.tick;
        if let Some(entry) = self.entries.get_mut(url) {
            entry.last_used = now;
            return Some(entry.image.clone());
        }
        None
    }

    pub fn dominant_color(&self, url: &str) -> Option<Hsla> {
        self.entries.get(url).and_then(|entry| entry.dominant_color)
    }

    /// Marks url as pending only if never failed, not cached, and not already in-flight.
    pub fn should_fetch(&mut self, url: &str) -> bool {
        if url.is_empty()
            || self.entries.contains_key(url)
            || self.pending.contains(url)
            || self.failed.contains(url)
        {
            return false;
        }
        self.pending.insert(url.to_string());
        true
    }

    /// Returns true if a new image was inserted and UI should repaint.
    pub fn insert(&mut self, url: String, image: Option<Arc<RenderImage>>) -> bool {
        self.pending.remove(&url);
        match image {
            Some(img) => {
                self.tick = self.tick.wrapping_add(1);
                let now = self.tick;

                if !self.entries.contains_key(&url) && self.entries.len() >= MAX_CACHED_IMAGES {
                    // Evict least-recently-used entry and schedule GPU atlas cleanup
                    if let Some(oldest_key) = self
                        .entries
                        .iter()
                        .min_by_key(|(_, e)| e.last_used)
                        .map(|(k, _)| k.clone())
                    {
                        if let Some(removed) = self.entries.remove(&oldest_key) {
                            self.to_drop.push(removed.image);
                        }
                    }
                }

                let dominant_color = extract_dominant_color(&img);
                if let Some(prev) = self.entries.insert(
                    url,
                    CacheEntry {
                        image: img,
                        dominant_color,
                        last_used: now,
                    },
                ) {
                    self.to_drop.push(prev.image);
                }
                true
            }
            None => {
                if self.failed.len() >= MAX_FAILED_URLS {
                    self.failed.clear();
                }
                self.failed.insert(url);
                false
            }
        }
    }

    pub fn schedule_drop(&mut self, img: Arc<RenderImage>) {
        self.to_drop.push(img);
    }

    pub fn take_evicted(&mut self) -> Vec<Arc<RenderImage>> {
        std::mem::take(&mut self.to_drop)
    }
}

pub async fn fetch_and_decode_image(
    http: &Client,
    semaphore: Arc<Semaphore>,
    url: &str,
) -> Option<Arc<RenderImage>> {
    let _permit = semaphore.acquire_owned().await.ok()?;
    let resp = http
        .get(url)
        .header(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
        )
        .header("Referer", "https://music.163.com/")
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let bytes = resp.bytes().await.ok()?;
    // Guard against absurdly huge responses
    if bytes.len() > 8 * 1024 * 1024 {
        return None;
    }
    decode_bytes_to_render_image(&bytes)
}

pub fn decode_bytes_to_render_image(bytes: &[u8]) -> Option<Arc<RenderImage>> {
    let mut img = image::load_from_memory(bytes).ok()?;
    if img.width() > MAX_DECODED_DIM || img.height() > MAX_DECODED_DIM {
        img = img.thumbnail(MAX_DECODED_DIM, MAX_DECODED_DIM);
    }
    let rgba = img.to_rgba8();
    Some(Arc::new(rgba_to_render_image(rgba)))
}

pub fn rgba_to_render_image(mut rgba: RgbaImage) -> RenderImage {
    // GPUI RenderImage expects BGRA pixel layout
    for pixel in rgba.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    RenderImage::new(smallvec![Frame::new(rgba)])
}

/// Builds a clockwise-rotated, circularly clipped (anti-aliased) cover directly
/// from an existing GPUI BGRA `RenderImage` using fast fixed-point bilinear sampling.
pub fn build_rotated_circular_cover(
    src: &RenderImage,
    angle_deg: f32,
    out_dim: u32,
) -> Option<Arc<RenderImage>> {
    let src_bytes = src.as_bytes(0)?;
    let src_size = src.size(0);
    let sw = src_size.width.0 as i32;
    let sh = src_size.height.0 as i32;
    if sw <= 0 || sh <= 0 || src_bytes.len() < (sw * sh * 4) as usize {
        return None;
    }

    let dim = out_dim.max(32);
    let mut out = vec![0u8; (dim * dim * 4) as usize];

    let half = dim as f32 * 0.5;
    let r_outer = half - 0.75;
    let r_max = r_outer + 0.55;
    let r_inner = (r_outer - 0.55).max(0.0);
    let r_max_sq = r_max * r_max;
    let r_inner_sq = r_inner * r_inner;

    let src_cx = sw as f32 * 0.5 - 0.5;
    let src_cy = sh as f32 * 0.5 - 0.5;
    let src_crop_half = (sw.min(sh) as f32) * 0.5;
    let scale = src_crop_half / half;

    // Inverse rotation maps destination pixel -> source pixel for clockwise visual spin
    let rad = -angle_deg.to_radians();
    let cos_a = rad.cos() * scale;
    let sin_a = rad.sin() * scale;

    const FP_SHIFT: i32 = 16;
    const FP_SCALE: f32 = 65536.0;
    let d_sx = (cos_a * FP_SCALE) as i32;
    let d_sy = (sin_a * FP_SCALE) as i32;
    let max_x = sw - 1;
    let max_y = sh - 1;
    let stride = (sw * 4) as usize;

    for y in 0..dim {
        let dy = y as f32 + 0.5 - half;
        let dy2 = dy * dy;
        if dy2 >= r_max_sq {
            continue;
        }
        let x_span = (r_max_sq - dy2).sqrt();
        let x_start = ((half - x_span - 0.5).floor().max(0.0) as u32).min(dim);
        let x_end = ((half + x_span + 0.5).ceil().max(0.0) as u32).min(dim);
        if x_start >= x_end {
            continue;
        }

        let dx0 = x_start as f32 + 0.5 - half;
        let mut sx_fp = ((dx0 * cos_a - dy * sin_a + src_cx) * FP_SCALE) as i32;
        let mut sy_fp = ((dx0 * sin_a + dy * cos_a + src_cy) * FP_SCALE) as i32;
        let row_off = (y * dim * 4) as usize;

        for x in x_start..x_end {
            let dx = x as f32 + 0.5 - half;
            let dist_sq = dx * dx + dy2;
            if dist_sq < r_max_sq {
                let x0 = (sx_fp >> FP_SHIFT).clamp(0, max_x);
                let y0 = (sy_fp >> FP_SHIFT).clamp(0, max_y);
                let x1 = (x0 + 1).min(max_x);
                let y1 = (y0 + 1).min(max_y);

                let fx = ((sx_fp >> 8) & 0xFF) as u32;
                let fy = ((sy_fp >> 8) & 0xFF) as u32;
                let ifx = 256 - fx;
                let ify = 256 - fy;
                let w00 = ifx * ify;
                let w10 = fx * ify;
                let w01 = ifx * fy;
                let w11 = fx * fy;

                let i00 = y0 as usize * stride + (x0 as usize) * 4;
                let i10 = y0 as usize * stride + (x1 as usize) * 4;
                let i01 = y1 as usize * stride + (x0 as usize) * 4;
                let i11 = y1 as usize * stride + (x1 as usize) * 4;

                let b = (src_bytes[i00] as u32 * w00
                    + src_bytes[i10] as u32 * w10
                    + src_bytes[i01] as u32 * w01
                    + src_bytes[i11] as u32 * w11)
                    >> 16;
                let g = (src_bytes[i00 + 1] as u32 * w00
                    + src_bytes[i10 + 1] as u32 * w10
                    + src_bytes[i01 + 1] as u32 * w01
                    + src_bytes[i11 + 1] as u32 * w11)
                    >> 16;
                let r = (src_bytes[i00 + 2] as u32 * w00
                    + src_bytes[i10 + 2] as u32 * w10
                    + src_bytes[i01 + 2] as u32 * w01
                    + src_bytes[i11 + 2] as u32 * w11)
                    >> 16;
                let mut a = (src_bytes[i00 + 3] as u32 * w00
                    + src_bytes[i10 + 3] as u32 * w10
                    + src_bytes[i01 + 3] as u32 * w01
                    + src_bytes[i11 + 3] as u32 * w11)
                    >> 16;

                if dist_sq > r_inner_sq {
                    let edge = ((r_max - dist_sq.sqrt()) * 256.0).clamp(0.0, 256.0) as u32;
                    a = (a * edge) >> 8;
                }

                let dst = row_off + (x as usize) * 4;
                out[dst] = b as u8;
                out[dst + 1] = g as u8;
                out[dst + 2] = r as u8;
                out[dst + 3] = a as u8;
            }
            sx_fp = sx_fp.wrapping_add(d_sx);
            sy_fp = sy_fp.wrapping_add(d_sy);
        }
    }

    let bgra = RgbaImage::from_raw(dim, dim, out)?;
    Some(Arc::new(RenderImage::new(smallvec![Frame::new(bgra)])))
}

pub fn build_qr_render_image(data: &str) -> Option<Arc<RenderImage>> {
    let code = QrCode::new(data.as_bytes()).ok()?;
    let width = code.width();
    let quiet = 2usize;
    let scale = 6usize;
    let img_dim = ((width + quiet * 2) * scale) as u32;
    let mut rgba = RgbaImage::from_pixel(img_dim, img_dim, Rgba([255, 255, 255, 255]));

    for y in 0..width {
        for x in 0..width {
            if code[(x, y)] == qrcode::Color::Dark {
                let px0 = ((x + quiet) * scale) as u32;
                let py0 = ((y + quiet) * scale) as u32;
                for dy in 0..scale as u32 {
                    for dx in 0..scale as u32 {
                        rgba.put_pixel(px0 + dx, py0 + dy, Rgba([16, 16, 20, 255]));
                    }
                }
            }
        }
    }
    Some(Arc::new(rgba_to_render_image(rgba)))
}

fn build_fallback_cover() -> RenderImage {
    let size = 120u32;
    let center = size as f32 / 2.0;
    let mut rgba = RgbaImage::from_pixel(size, size, Rgba([23, 23, 27, 255]));

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            let color = if dist < 6.0 {
                Rgba([15, 15, 18, 255])
            } else if dist < 17.0 {
                Rgba([229, 72, 77, 255])
            } else if dist < 19.0 {
                Rgba([160, 48, 52, 255])
            } else if dist < 44.0 {
                let ring = if ((dist as i32) % 4) == 0 { 36 } else { 29 };
                Rgba([ring, ring, ring + 4, 255])
            } else if dist < 46.0 {
                Rgba([48, 48, 56, 255])
            } else {
                Rgba([23, 23, 27, 255])
            };
            rgba.put_pixel(x, y, color);
        }
    }

    rgba_to_render_image(rgba)
}

/// Extracts a representative dominant theme color (as GPUI `Hsla`) from a BGRA `RenderImage`.
/// Returns `None` when the cover is effectively monochrome/achromatic so callers can fall back
/// to the neutral light palette.
pub fn extract_dominant_color(src: &RenderImage) -> Option<Hsla> {
    let bytes = src.as_bytes(0)?;
    let dim = src.size(0);
    let w = dim.width.0 as usize;
    let h = dim.height.0 as usize;
    if w == 0 || h == 0 || bytes.len() < w * h * 4 {
        return None;
    }

    const BINS: usize = 24;
    let mut bin_weight = [0.0_f32; BINS];
    let mut bin_sin = [0.0_f32; BINS];
    let mut bin_cos = [0.0_f32; BINS];
    let mut bin_sat = [0.0_f32; BINS];
    let mut bin_lit = [0.0_f32; BINS];

    let step = (w.max(h) / 48).max(1);
    let mut sampled_pixels = 0usize;
    let mut total_chromatic_weight = 0.0_f32;

    for y in (0..h).step_by(step) {
        let row = y * w * 4;
        for x in (0..w).step_by(step) {
            let i = row + x * 4;
            let a = bytes[i + 3];
            if a < 128 {
                continue;
            }
            sampled_pixels += 1;

            // RenderImage uses BGRA byte order
            let b = bytes[i] as f32 / 255.0;
            let g = bytes[i + 1] as f32 / 255.0;
            let r = bytes[i + 2] as f32 / 255.0;

            let (hue, sat, lit) = rgb_to_hsl(r, g, b);
            // Ignore near-gray, near-black, and near-white pixels
            if sat < 0.05 || lit < 0.05 || lit > 0.96 {
                continue;
            }

            // Favor vivid, mid-tone colors that define the cover's visual mood
            let mid_factor = (1.0 - (2.0 * lit - 1.0).abs()).max(0.20);
            let weight = sat.powf(1.25) * mid_factor;

            let bin = ((hue * BINS as f32).floor() as usize) % BINS;
            let angle = hue * std::f32::consts::TAU;
            bin_weight[bin] += weight;
            bin_sin[bin] += angle.sin() * weight;
            bin_cos[bin] += angle.cos() * weight;
            bin_sat[bin] += sat * weight;
            bin_lit[bin] += lit * weight;
            total_chromatic_weight += weight;
        }
    }

    if sampled_pixels == 0 || total_chromatic_weight < (sampled_pixels as f32) * 0.003 {
        return None;
    }

    // Smooth circularly across neighboring bins so hues near bin edges don't split
    let mut best_bin = 0usize;
    let mut best_score = -1.0_f32;
    for b in 0..BINS {
        let prev = (b + BINS - 1) % BINS;
        let next = (b + 1) % BINS;
        let score = bin_weight[b] + 0.35 * (bin_weight[prev] + bin_weight[next]);
        if score > best_score {
            best_score = score;
            best_bin = b;
        }
    }

    let prev = (best_bin + BINS - 1) % BINS;
    let next = (best_bin + 1) % BINS;
    let mut sum_w = 0.0_f32;
    let mut sum_sin = 0.0_f32;
    let mut sum_cos = 0.0_f32;
    let mut sum_sat = 0.0_f32;
    let mut sum_lit = 0.0_f32;

    for (idx, factor) in [(best_bin, 1.0_f32), (prev, 0.35_f32), (next, 0.35_f32)] {
        sum_w += bin_weight[idx] * factor;
        sum_sin += bin_sin[idx] * factor;
        sum_cos += bin_cos[idx] * factor;
        sum_sat += bin_sat[idx] * factor;
        sum_lit += bin_lit[idx] * factor;
    }

    if sum_w <= 1e-5 {
        return None;
    }

    let mut hue = sum_sin.atan2(sum_cos) / std::f32::consts::TAU;
    if hue < 0.0 {
        hue += 1.0;
    }
    let sat = (sum_sat / sum_w).clamp(0.0, 1.0);
    let lit = (sum_lit / sum_w).clamp(0.0, 1.0);

    Some(Hsla {
        h: hue,
        s: sat,
        l: lit,
        a: 1.0,
    })
}

fn rgb_to_hsl(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let lit = (max + min) * 0.5;
    let delta = max - min;

    if delta <= 1e-5 {
        return (0.0, 0.0, lit);
    }

    let sat = if lit > 0.5 {
        delta / (2.0 - max - min).max(1e-5)
    } else {
        delta / (max + min).max(1e-5)
    };

    let mut hue = if (max - r).abs() <= 1e-5 {
        (g - b) / delta + if g < b { 6.0 } else { 0.0 }
    } else if (max - g).abs() <= 1e-5 {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    };
    hue /= 6.0;

    (hue.rem_euclid(1.0), sat.clamp(0.0, 1.0), lit.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_vivid_blue_dominant_color() {
        let img = RgbaImage::from_pixel(40, 40, Rgba([40, 110, 220, 255]));
        let render_img = rgba_to_render_image(img);
        let dom = extract_dominant_color(&render_img).expect("expected chromatic dominant color");
        // Blue hue is around 0.60 (216 deg)
        assert!(dom.h > 0.52 && dom.h < 0.68, "unexpected hue: {}", dom.h);
        assert!(dom.s > 0.5, "unexpected saturation: {}", dom.s);
    }

    #[test]
    fn returns_none_for_grayscale_cover() {
        let img = RgbaImage::from_pixel(40, 40, Rgba([180, 180, 180, 255]));
        let render_img = rgba_to_render_image(img);
        assert!(extract_dominant_color(&render_img).is_none());
    }
}
