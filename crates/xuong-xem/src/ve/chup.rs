//! Chụp khung hình ra file ảnh để kiểm tự động: đuôi `.png` → PNG thật (`xuong-anh`), `.ppm` → PPM, `.bmp` → BMP 24-bit.
//! Đuôi khác (hoặc không đuôi) → CẢNH BÁO rồi ghi `.bmp` cạnh đó (không ghi BMP vào tệp mang đuôi khác).

use super::thiet_bi::ThietBi;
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

/// Ghi ảnh RGB (trên xuống) theo đuôi của `duong`; đuôi lạ → cảnh báo + `.bmp` cạnh đó. Trả lỗi dạng chữ.
pub fn ghi_anh(duong: &Path, rong: u32, cao: u32, rgb: &[u8]) -> Result<(), String> {
    let duoi = duong.extension().and_then(|d| d.to_str()).unwrap_or("").to_ascii_lowercase();
    let loi = |d: &Path, e: String| format!("không ghi được ảnh chụp {}: {e}", d.display());
    match duoi.as_str() {
        "png" => {
            let dl = rgb.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect();
            let anh = xuong_kieu::vat_lieu::AnhRgba8 { rong, cao, dl, srgb: true };
            xuong_anh::tep::ghi_tep(duong, &anh).map_err(|e| loi(duong, e.to_string()))
        }
        "ppm" => std::fs::write(duong, ppm(rong, cao, rgb)).map_err(|e| loi(duong, e.to_string())),
        "bmp" => std::fs::write(duong, bmp(rong, cao, rgb)).map_err(|e| loi(duong, e.to_string())),
        _ => {
            let bmp_canh = duong.with_extension("bmp");
            eprintln!("xuong-xem: CẢNH BÁO: đuôi ảnh chụp \"{duoi}\" không nhận (chỉ .bmp, .ppm, .png); ghi BMP vào {}", bmp_canh.display());
            std::fs::write(&bmp_canh, bmp(rong, cao, rgb)).map_err(|e| loi(&bmp_canh, e.to_string()))
        }
    }
}

/// Ảnh ngoài màn hình cùng cỡ, cùng kiểu với mặt vẽ; vẽ vào `nhin` rồi gọi `luu`.
pub struct AnhChup {
    anh: wgpu::Texture,
    pub nhin: wgpu::TextureView,
    rong: u32,
    cao: u32,
    bgr: bool,
}

impl AnhChup {
    pub fn moi(tb: &ThietBi) -> Self {
        let (rong, cao) = tb.co();
        let anh = tb.may.create_texture(&wgpu::TextureDescriptor {
            label: Some("anh_chup"),
            size: wgpu::Extent3d { width: rong, height: cao, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: tb.kieu(),
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let nhin = anh.create_view(&wgpu::TextureViewDescriptor::default());
        AnhChup { anh, nhin, rong, cao, bgr: tb.kieu() == wgpu::TextureFormat::Bgra8Unorm }
    }

    /// Đọc ảnh về (sau khi lệnh vẽ đã được nộp) và ghi ra file.
    pub fn luu(&self, tb: &ThietBi, duong: &Path) -> Result<(), String> {
        let buoc = (self.rong * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let dem = tb.may.create_buffer(&wgpu::BufferDescriptor {
            label: Some("doc_anh_chup"),
            size: buoc as u64 * self.cao as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut lenh = tb.may.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("chup") });
        lenh.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: &self.anh, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo { buffer: &dem, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(buoc), rows_per_image: Some(self.cao) } },
            wgpu::Extent3d { width: self.rong, height: self.cao, depth_or_array_layers: 1 },
        );
        tb.hang.submit([lenh.finish()]);
        let (gui, nhan) = std::sync::mpsc::channel();
        dem.map_async(wgpu::MapMode::Read, .., move |kq| {
            let _ = gui.send(kq);
        });
        tb.may.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| format!("chụp ảnh: chờ GPU lỗi: {e}"))?;
        nhan.recv().map_err(|e| format!("chụp ảnh: {e}"))?.map_err(|e| format!("chụp ảnh: không đọc được bộ đệm: {e}"))?;
        let tho = dem.get_mapped_range(..).map_err(|e| format!("chụp ảnh: {e}"))?;
        let mut rgb = Vec::with_capacity((self.rong * self.cao * 3) as usize);
        for dong in tho.chunks_exact(buoc as usize) {
            for p in dong[..self.rong as usize * 4].chunks_exact(4) {
                rgb.extend_from_slice(&if self.bgr { [p[2], p[1], p[0]] } else { [p[0], p[1], p[2]] });
            }
        }
        ghi_anh(duong, self.rong, self.cao, &rgb)
    }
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
    fn ppm_co_dau_de() {
        assert_eq!(ppm(1, 1, &[1, 2, 3]), b"P6\n1 1\n255\n\x01\x02\x03");
    }
}
