//! Kho ảnh theo `IdAnh`: tải RGBA8 (sRGB hoặc tuyến tính) lên GPU kèm đủ chuỗi mipmap tính trên CPU (XEM-2.3).
//!
//! Mipmap: lọc hộp 2×2 trên GIÁ TRỊ BYTE ĐÃ LƯU (không đổi sRGB → tuyến tính, không nhân trước alpha) — cùng
//! lựa chọn với `xuong_anh::mip`, nên mức 1×1 = trung bình byte của ảnh. Lọc trong không gian tuyến tính đúng vật
//! lý hơn cho ảnh màu sRGB (mức nhỏ đỡ tối đi một chút) nhưng chậm hơn và lệch tiêu chí "1×1 = trung bình ảnh";
//! khi cần thì đổi ở `buoc` (thêm bảng tra sRGB↔tuyến tính), không đổi interface.
//! - Cạnh là luỹ thừa của 2 (ca thường gặp): đường nhanh, giữa các mức giữ số cố định 8.8 bit trong u16 (sai số
//!   tích luỹ < 1/255 qua mọi mức), chia hàng cho các luồng CPU.
//! - Cạnh khác: dùng `xuong_anh::mip::mipmap` (lọc hộp theo diện tích, số thực) — chậm hơn nhưng đúng.
//!
//! Byte ảnh KHÔNG cộng vào bộ đếm byte lưới của `KhoLuoi` (XEM-8.1/8.4 chỉ đo lưới); kho này có `byte_tong` riêng.

use std::collections::BTreeMap;

use crate::kieu::{AnhRgba8, IdAnh};

/// Số mức mipmap của ảnh `rong × cao` (tới 1×1) = ⌊log2(max(rộng, cao))⌋ + 1.
pub fn so_muc(rong: u32, cao: u32) -> u32 {
    32 - rong.max(cao).max(1).leading_zeros()
}

/// Kiểm bất biến: cỡ > 0 và đủ `rong·cao·4` byte (nhân có kiểm tràn: cỡ khổng lồ → Err, không panic).
pub fn kiem_anh(a: &AnhRgba8) -> Result<(), String> {
    let can = (a.rong as u64).checked_mul(a.cao as u64).and_then(|n| n.checked_mul(4));
    let Some(can) = can else {
        return Err(format!("ảnh {}×{}: cỡ tràn số (rộng × cao × 4 vượt u64)", a.rong, a.cao));
    };
    if a.rong == 0 || a.cao == 0 || a.dl.len() as u64 != can {
        return Err(format!("ảnh {}×{} có {} byte (cần {can})", a.rong, a.cao, a.dl.len()));
    }
    Ok(())
}

/// Một bước thu nửa: `src` cỡ w×h (4 kênh) → (w/2 hoặc 1)×(h/2 hoặc 1), giá trị ra = 8.8 bit cố định.
/// `he_so` = 256 khi nguồn là byte, 1 khi nguồn đã là 8.8. Chia hàng ra cho các luồng nếu ảnh lớn.
fn buoc<T: Copy + Into<u32> + Sync>(src: &[T], w: usize, h: usize, he_so: u32) -> (Vec<u16>, usize, usize) {
    let (fx, fy) = (if w > 1 { 2 } else { 1 }, if h > 1 { 2 } else { 1 });
    let (nw, nh) = (w / fx, h / fy);
    // fy == 1 thì d0 == d1 (cộng 2 lần) → chia cho fx·2; fy == 2 → chia cho fx·2 luôn
    let k = (fx * 2) as u32;
    let mut ra = vec![0u16; nw * nh * 4];
    let lam_hang = |y: usize, o: &mut [u16]| {
        let (d0, d1) = (&src[y * fy * w * 4..][..w * 4], &src[(y * fy + fy - 1) * w * 4..][..w * 4]);
        for x in 0..nw {
            for c in 0..4 {
                let (a, b) = (x * fx * 4 + c, (x * fx + fx - 1) * 4 + c);
                let mut s: u32 = d0[a].into() + d1[a].into();
                if fx == 2 {
                    s += d0[b].into() + d1[b].into();
                }
                o[x * 4 + c] = ((s * he_so + k / 2) / k) as u16;
            }
        }
    };
    let so_luong = std::thread::available_parallelism().map_or(1, |n| n.get()).min(nh.max(1));
    if nw * nh < 1 << 16 || so_luong < 2 {
        ra.chunks_mut(nw * 4).enumerate().for_each(|(y, o)| lam_hang(y, o));
    } else {
        let hang_moi = nh.div_ceil(so_luong);
        std::thread::scope(|pv| {
            for (i, khoi) in ra.chunks_mut(hang_moi * nw * 4).enumerate() {
                let lam = &lam_hang;
                pv.spawn(move || khoi.chunks_mut(nw * 4).enumerate().for_each(|(y, o)| lam(i * hang_moi + y, o)));
            }
        });
    }
    (ra, nw, nh)
}

fn ra_byte(v: &[u16], rong: usize, cao: usize, srgb: bool) -> AnhRgba8 {
    let dl = v.iter().map(|&x| ((x as u32 + 128) >> 8).min(255) as u8).collect();
    AnhRgba8 { rong: rong as u32, cao: cao as u32, dl, srgb }
}

/// Các mức mipmap 1.. (KHÔNG gồm mức 0 = ảnh gốc), mức cuối 1×1. Hàm thuần, không cần GPU.
/// Ảnh sai bất biến → `Err`; ảnh 1×1 → danh sách rỗng.
pub fn cac_muc_nho(a: &AnhRgba8) -> Result<Vec<AnhRgba8>, String> {
    kiem_anh(a)?;
    if !(a.rong.is_power_of_two() && a.cao.is_power_of_two()) {
        let mut muc = xuong_anh::mip::mipmap(a);
        muc.remove(0);
        return Ok(muc);
    }
    let mut ra = Vec::with_capacity(so_muc(a.rong, a.cao) as usize - 1);
    let (w, h) = (a.rong as usize, a.cao as usize);
    if w == 1 && h == 1 {
        return Ok(ra);
    }
    let (mut v, mut w, mut h) = buoc(&a.dl, w, h, 256);
    ra.push(ra_byte(&v, w, h, a.srgb));
    while w > 1 || h > 1 {
        (v, w, h) = buoc(&v, w, h, 1);
        ra.push(ra_byte(&v, w, h, a.srgb));
    }
    Ok(ra)
}

/// Ảnh đã nằm trên GPU (đủ mipmap). `nhin` dùng thẳng trong nhóm gắn của shader vật liệu.
pub struct AnhGpu {
    pub anh: wgpu::Texture,
    pub nhin: wgpu::TextureView,
    pub rong: u32,
    pub cao: u32,
    pub so_muc: u32,
    pub srgb: bool,
}

/// Kho ảnh GPU. Id do người gọi cấp (`KhoLuoi` dùng chung bộ đếm với lưới).
pub struct KhoAnh {
    may: wgpu::Device,
    hang: wgpu::Queue,
    anh: BTreeMap<IdAnh, AnhGpu>,
    /// Tổng byte điểm ảnh (mọi mức) đã ghi lên GPU từ lúc mở.
    pub byte_tong: u64,
    /// Thế hệ kho: tăng mỗi khi tập ảnh đổi (tải, thay, bỏ) — nhóm gắn đã dựng phải dựng lại (`ve_vl`).
    the_he: u64,
}

fn ghi_muc(hang: &wgpu::Queue, anh: &wgpu::Texture, muc: u32, a: &AnhRgba8) {
    hang.write_texture(
        wgpu::TexelCopyTextureInfo { texture: anh, mip_level: muc, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        &a.dl,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(a.rong * 4), rows_per_image: Some(a.cao) },
        wgpu::Extent3d { width: a.rong, height: a.cao, depth_or_array_layers: 1 },
    );
}

impl KhoAnh {
    pub fn moi(may: &wgpu::Device, hang: &wgpu::Queue) -> Self {
        KhoAnh { may: may.clone(), hang: hang.clone(), anh: BTreeMap::new(), byte_tong: 0, the_he: 0 }
    }

    /// Tính mipmap, tạo texture (`Rgba8UnormSrgb` nếu `a.srgb`, không thì `Rgba8Unorm`) và ghi mọi mức dưới `id`.
    /// Ảnh sai bất biến hoặc vượt cỡ tối đa của card → `Err`, kho không đổi.
    pub fn tai(&mut self, id: IdAnh, a: &AnhRgba8) -> Result<(), String> {
        self.kiem_tai(id, a)?;
        self.tai_san(id, a, &cac_muc_nho(a)?)
    }

    fn kiem_tai(&self, id: IdAnh, a: &AnhRgba8) -> Result<(), String> {
        if id == crate::vat_lieu::ANH_SOI {
            return Err("id ảnh ANH_SOI dành riêng cho tóc sợi".into());
        }
        kiem_anh(a)?;
        let toi_da = self.may.limits().max_texture_dimension_2d;
        if a.rong > toi_da || a.cao > toi_da {
            return Err(format!("ảnh {}×{} vượt cỡ tối đa {toi_da} của card", a.rong, a.cao));
        }
        Ok(())
    }

    /// Như `tai` nhưng các mức nhỏ `nho` (kết quả `cac_muc_nho(a)`) do người gọi tính sẵn, ở luồng khác.
    pub fn tai_san(&mut self, id: IdAnh, a: &AnhRgba8, nho: &[AnhRgba8]) -> Result<(), String> {
        self.kiem_tai(id, a)?;
        let so_muc = nho.len() as u32 + 1;
        let kieu = if a.srgb { wgpu::TextureFormat::Rgba8UnormSrgb } else { wgpu::TextureFormat::Rgba8Unorm };
        let anh = self.may.create_texture(&wgpu::TextureDescriptor {
            label: Some("kho_anh"),
            size: wgpu::Extent3d { width: a.rong, height: a.cao, depth_or_array_layers: 1 },
            mip_level_count: so_muc,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: kieu,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        for (muc, m) in std::iter::once(a).chain(nho).enumerate() {
            ghi_muc(&self.hang, &anh, muc as u32, m);
            self.byte_tong += m.dl.len() as u64;
        }
        let nhin = anh.create_view(&wgpu::TextureViewDescriptor::default());
        self.anh.insert(id, AnhGpu { anh, nhin, rong: a.rong, cao: a.cao, so_muc, srgb: a.srgb });
        self.the_he += 1;
        Ok(())
    }

    /// Bỏ ảnh `id`. Trả false nếu không có.
    pub fn bo(&mut self, id: IdAnh) -> bool {
        let co = self.anh.remove(&id).is_some();
        self.the_he += co as u64;
        co
    }

    /// Thế hệ kho (đổi khi có ảnh được tải/thay/bỏ). Không đổi giữa các khung ổn định.
    pub fn the_he(&self) -> u64 {
        self.the_he
    }

    pub fn lay(&self, id: IdAnh) -> Option<&AnhGpu> {
        self.anh.get(&id)
    }

    /// Số ảnh đang giữ.
    pub fn so_anh(&self) -> usize {
        self.anh.len()
    }

    /// Chỉ giữ các ảnh mà `giu(id)` trả true (dọn kho, xem `KhoLuoi::don_cu`).
    pub fn giu(&mut self, mut giu: impl FnMut(IdAnh) -> bool) {
        let truoc = self.anh.len();
        self.anh.retain(|id, _| giu(*id));
        self.the_he += (self.anh.len() != truoc) as u64;
    }
}
