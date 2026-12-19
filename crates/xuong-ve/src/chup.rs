//! Chụp ảnh đích ra file không nén (BMP 24-bit, hoặc PPM nếu đuôi .ppm) để kiểm tự động; đọc BMP + so ảnh.
//! Không dính cửa sổ: `AnhChup` là một ảnh đích ngoài màn hình (XEM-2.1 dùng lại). PNG là việc của `xuong-anh`.

use std::path::Path;

/// BMP 24-bit từ điểm ảnh RGB xếp từ trên xuống.
pub fn bmp(rong: u32, cao: u32, rgb: &[u8]) -> Vec<u8> {
    let dong = (rong as usize * 3).div_ceil(4) * 4;
    let co = 54 + dong * cao as usize;
    let mut ra = Vec::with_capacity(co);
    ra.extend_from_slice(b"BM");
    ra.extend_from_slice(&(co as u32).to_le_bytes());
    ra.extend_from_slice(&[0; 4]);
    ra.extend_from_slice(&54u32.to_le_bytes());
    ra.extend_from_slice(&40u32.to_le_bytes());
    ra.extend_from_slice(&(rong as i32).to_le_bytes());
    ra.extend_from_slice(&(cao as i32).to_le_bytes());
    ra.extend_from_slice(&1u16.to_le_bytes());
    ra.extend_from_slice(&24u16.to_le_bytes());
    ra.extend_from_slice(&[0; 4]);
    ra.extend_from_slice(&((dong * cao as usize) as u32).to_le_bytes());
    ra.extend_from_slice(&[0x13, 0x0B, 0, 0, 0x13, 0x0B, 0, 0]); // 72 dpi
    ra.extend_from_slice(&[0; 8]);
    // BMP xếp dòng từ dưới lên, mỗi điểm là B G R, dòng độn cho chia hết cho 4
    for y in (0..cao as usize).rev() {
        let d = &rgb[y * rong as usize * 3..(y + 1) * rong as usize * 3];
        ra.extend(d.chunks_exact(3).flat_map(|p| [p[2], p[1], p[0]]));
        ra.resize(ra.len() + dong - rong as usize * 3, 0);
    }
    ra
}

pub fn ppm(rong: u32, cao: u32, rgb: &[u8]) -> Vec<u8> {
    let mut ra = format!("P6\n{rong} {cao}\n255\n").into_bytes();
    ra.extend_from_slice(rgb);
    ra
}

/// Ảnh đích ngoài màn hình `rong × cao` (kiểu Unorm của mặt vẽ / `KIEU_NGOAI_MAN`); vẽ vào `nhin` rồi `doc_rgb`/`luu`.
pub struct AnhChup {
    anh: wgpu::Texture,
    pub nhin: wgpu::TextureView,
    pub rong: u32,
    pub cao: u32,
    bgr: bool,
}

impl AnhChup {
    pub fn moi(may: &wgpu::Device, rong: u32, cao: u32, kieu: wgpu::TextureFormat) -> Self {
        let anh = may.create_texture(&wgpu::TextureDescriptor {
            label: Some("anh_chup"),
            size: wgpu::Extent3d { width: rong, height: cao, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: kieu,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let nhin = anh.create_view(&wgpu::TextureViewDescriptor::default());
        AnhChup { anh, nhin, rong, cao, bgr: kieu == wgpu::TextureFormat::Bgra8Unorm }
    }

    /// Đọc ảnh về CPU (sau khi lệnh vẽ đã được nộp): RGB 8 bit, dòng từ trên xuống.
    pub fn doc_rgb(&self, may: &wgpu::Device, hang: &wgpu::Queue) -> Result<Vec<u8>, String> {
        let buoc = (self.rong * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let dem = may.create_buffer(&wgpu::BufferDescriptor {
            label: Some("doc_anh_chup"),
            size: buoc as u64 * self.cao as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut lenh = may.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("chup") });
        lenh.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: &self.anh, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo { buffer: &dem, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(buoc), rows_per_image: Some(self.cao) } },
            wgpu::Extent3d { width: self.rong, height: self.cao, depth_or_array_layers: 1 },
        );
        hang.submit([lenh.finish()]);
        let (gui, nhan) = std::sync::mpsc::channel();
        dem.map_async(wgpu::MapMode::Read, .., move |kq| {
            let _ = gui.send(kq);
        });
        may.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| format!("chụp ảnh: chờ GPU lỗi: {e}"))?;
        nhan.recv().map_err(|e| format!("chụp ảnh: {e}"))?.map_err(|e| format!("chụp ảnh: không đọc được bộ đệm: {e}"))?;
        let tho = dem.get_mapped_range(..).map_err(|e| format!("chụp ảnh: {e}"))?;
        let mut rgb = Vec::with_capacity((self.rong * self.cao * 3) as usize);
        for dong in tho.chunks_exact(buoc as usize) {
            for p in dong[..self.rong as usize * 4].chunks_exact(4) {
                rgb.extend_from_slice(&if self.bgr { [p[2], p[1], p[0]] } else { [p[0], p[1], p[2]] });
            }
        }
        Ok(rgb)
    }

    /// Đọc về và ghi ra file (`.ppm` → PPM, `.png` → PNG qua `xuong-anh`, còn lại BMP).
    pub fn luu(&self, may: &wgpu::Device, hang: &wgpu::Queue, duong: &Path) -> Result<(), String> {
        let rgb = self.doc_rgb(may, hang)?;
        let duoi = duong.extension().map(|d| d.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        let tep = match duoi.as_str() {
            "ppm" => ppm(self.rong, self.cao, &rgb),
            "png" => {
                let dl = rgb.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect();
                let a = crate::kieu::AnhRgba8 { rong: self.rong, cao: self.cao, dl, srgb: true };
                xuong_anh::png::ghi_png(&a).map_err(|e| format!("không mã hoá được PNG: {e:?}"))?
            }
            _ => bmp(self.rong, self.cao, &rgb),
        };
        std::fs::write(duong, tep).map_err(|e| format!("không ghi được ảnh chụp {}: {e}", duong.display()))
    }
}

/// Đọc BMP 24-bit không nén (dạng `bmp` ghi ra) → (rộng, cao, RGB dòng từ trên xuống).
pub fn doc_bmp(b: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let so = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()));
    if b.get(..2) != Some(b"BM") || b.get(28..30) != Some(&[24, 0]) || so(30) != Some(0) {
        return Err("không phải BMP 24-bit không nén".into());
    }
    let (dau, rong, cao_tho) = (so(10).unwrap_or(0) as usize, so(18).unwrap_or(0), so(22).unwrap_or(0) as i32);
    let (cao, lat) = (cao_tho.unsigned_abs(), cao_tho > 0);
    // cỡ ghi trong đầu tệp có thể bậy → nhân có kiểm tràn
    let dong = (rong as usize).checked_mul(3).map(|d| d.div_ceil(4) * 4);
    let can = dong.and_then(|d| d.checked_mul(cao as usize)).and_then(|n| n.checked_add(dau)).filter(|_| (rong as u64) * (cao as u64) * 3 <= u32::MAX as u64);
    let (Some(dong), Some(can)) = (dong, can) else { return Err("BMP cỡ quá lớn".into()) };
    if b.len() < can {
        return Err("BMP cụt".into());
    }
    let mut rgb = Vec::with_capacity((rong * cao * 3) as usize);
    for y in 0..cao as usize {
        let yf = if lat { cao as usize - 1 - y } else { y };
        let d = &b[dau + yf * dong..dau + yf * dong + rong as usize * 3];
        rgb.extend(d.chunks_exact(3).flat_map(|p| [p[2], p[1], p[0]]));
    }
    Ok((rong, cao, rgb))
}

/// Tỉ lệ điểm ảnh (0..1) có ít nhất một kênh lệch quá `nguong` (0..255). Khác số điểm → 1.
pub fn ti_le_lech(a: &[u8], b: &[u8], nguong: u8) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return 1.0;
    }
    let lech = a.chunks_exact(3).zip(b.chunks_exact(3)).filter(|(p, q)| p.iter().zip(*q).any(|(x, y)| x.abs_diff(*y) > nguong)).count();
    lech as f64 / (a.len() / 3) as f64
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn bmp_3x2_dung_khuon() {
        // dòng trên: đỏ, lục, lam; dòng dưới: trắng, đen, xám
        let rgb = [255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255, 0, 0, 0, 128, 128, 128];
        let b = bmp(3, 2, &rgb);
        assert_eq!(&b[..2], b"BM");
        assert_eq!(b.len(), 54 + 12 * 2, "mỗi dòng 9 byte độn lên 12");
        assert_eq!(u32::from_le_bytes(b[2..6].try_into().unwrap()) as usize, b.len());
        assert_eq!(i32::from_le_bytes(b[18..22].try_into().unwrap()), 3);
        assert_eq!(i32::from_le_bytes(b[22..26].try_into().unwrap()), 2);
        // dòng đầu trong file là dòng DƯỚI của ảnh, thứ tự BGR
        assert_eq!(&b[54..66], &[255, 255, 255, 0, 0, 0, 128, 128, 128, 0, 0, 0]);
        assert_eq!(&b[66..78], &[0, 0, 255, 0, 255, 0, 255, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn doc_lai_bmp_va_so() {
        let rgb: Vec<u8> = (0..5 * 3 * 3).map(|i| (i * 7) as u8).collect();
        assert_eq!(doc_bmp(&bmp(5, 3, &rgb)).unwrap(), (5, 3, rgb.clone()));
        assert!(doc_bmp(b"BMxx").is_err());
        // đầu tệp ghi cỡ khổng lồ → Err, không tràn, không cấp phát
        let mut to = bmp(1, 1, &[1, 2, 3]);
        to[18..22].copy_from_slice(&u32::MAX.to_le_bytes());
        to[22..26].copy_from_slice(&(i32::MAX).to_le_bytes());
        assert!(doc_bmp(&to).is_err());
        let mut khac = rgb.clone();
        khac[0] = khac[0].wrapping_add(2);
        khac[3] = khac[3].wrapping_add(3);
        assert_eq!(ti_le_lech(&rgb, &khac, 2), 1.0 / 15.0);
        assert_eq!(ti_le_lech(&rgb, &rgb, 0), 0.0);
        assert_eq!(ti_le_lech(&rgb, &rgb[3..], 2), 1.0);
    }

    #[test]
    fn ppm_co_dau_de() {
        assert_eq!(ppm(1, 1, &[1, 2, 3]), b"P6\n1 1\n255\n\x01\x02\x03");
    }
}
