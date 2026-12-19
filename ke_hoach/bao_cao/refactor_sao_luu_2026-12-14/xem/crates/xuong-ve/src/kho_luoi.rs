//! Kho bộ đệm GPU theo `IdLuoi` — cài `BoVe` thật: tải lưới, ghi CHỈ đoạn đỉnh đổi, đếm byte ghi lên GPU.
//! Lưới `dong` giữ thêm bản đỉnh đã ghi trên CPU: `ghi_dinh` so với bản đó (`doan_doi`) và chỉ ghi các đoạn
//! thật sự đổi (XEM-8.4) — ứng dụng gửi cả lưới mà chỉ vùng đầu đổi thì chỉ vùng đầu lên GPU. Lưới tĩnh thì
//! ghi nguyên đoạn được gửi.
//! Không dính cửa sổ (chỉ cần `Device` + `Queue`) → dùng chung cho cửa sổ và ngoài màn hình.
//! Ảnh: chuyển cho `KhoAnh` (XEM-2.3); lưới và ảnh dùng chung bộ đếm id.

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use crate::doan_doi::{doan_doi, GOP};
// hàm lưới thuần, để ở `luoi_phu.rs`; đưa ra đây cho người gọi cũ
pub use crate::luoi_phu::{canh_tu_tam, tam_hop_le};

use crate::kho_anh::KhoAnh;
use crate::kieu::{AnhRgba8, BoVe, IdAnh, IdLuoi, LuoiVe, Vec3};

/// Byte ghi lên GPU trong khung gần nhất đã xong (mọi kho cộng lại) — đọc từ ngoài cho XEM-8.1/8.4.
static BYTE_KHUNG_CUOI: AtomicU64 = AtomicU64::new(0);

/// Số byte mà các kho đã ghi lên GPU trong khung gần nhất (tải lưới + ghi đỉnh + cạnh khung dây).
pub fn byte_ghi_khung_cuoi() -> u64 {
    BYTE_KHUNG_CUOI.load(Ordering::Relaxed)
}

fn bo_dem(may: &wgpu::Device, nhan: &str, byte: u64, dung: wgpu::BufferUsages) -> wgpu::Buffer {
    may.create_buffer(&wgpu::BufferDescriptor { label: Some(nhan), size: byte.max(4), usage: dung | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
}

/// Bộ đệm GPU của một lưới.
pub struct LuoiGpu {
    pub vi_tri: wgpu::Buffer,
    pub phap: wgpu::Buffer,
    /// Toạ độ ảnh (2 × f32 mỗi đỉnh; lưới không có `uv` → toàn 0) — cho ống vật liệu kiểu mới (XEM-4.1).
    pub uv: wgpu::Buffer,
    pub chi_so: Option<wgpu::Buffer>,
    pub so_dinh: u32,
    pub so_chi_so: u32,
    /// Cạnh khung dây: dựng lần đầu cần (từ `tam` giữ lại trên CPU), rồi bỏ `tam`.
    pub canh: Option<(wgpu::Buffer, u32)>,
    tam: Vec<[u32; 3]>,
    /// Bản (vị trí, pháp) đang nằm trên GPU — chỉ lưới `dong`.
    ban: Option<(Vec<Vec3>, Vec<Vec3>)>,
    /// Bộ đệm đỉnh của bên ngoài (`tai_luoi_gpu`): không ghi vào được.
    ngoai: bool,
}

/// Cài `BoVe` trên GPU. Lời gọi sai (id lạ, tràn, lệch độ dài) bị bỏ qua, in một dòng cảnh báo — không panic.
pub struct KhoLuoi {
    may: wgpu::Device,
    hang: wgpu::Queue,
    luoi: BTreeMap<IdLuoi, LuoiGpu>,
    anh: KhoAnh,
    id_cuoi: u32,
    /// Byte ghi trong khung đang chạy: (đỉnh qua `ghi_dinh`, mọi thứ khác: tải lưới, cạnh).
    byte_dinh: u64,
    byte_khac: u64,
    /// Tổng byte từ lúc mở.
    pub byte_tong: u64,
    /// Thời gian ghi bộ đệm trong khung đang chạy (ns, cho XEM-8.1).
    ns_ghi: u64,
    /// Chỗ chứa đoạn đổi dùng lại mỗi lần (không cấp phát mỗi khung).
    nhap_doan: Vec<Range<usize>>,
}

impl KhoLuoi {
    pub fn moi(may: &wgpu::Device, hang: &wgpu::Queue) -> Self {
        KhoLuoi { may: may.clone(), hang: hang.clone(), luoi: BTreeMap::new(), anh: KhoAnh::moi(may, hang), id_cuoi: 0, byte_dinh: 0, byte_khac: 0, byte_tong: 0, ns_ghi: 0, nhap_doan: Vec::new() }
    }

    pub fn lay(&self, id: IdLuoi) -> Option<&LuoiGpu> {
        self.luoi.get(&id)
    }

    /// Số lưới đang giữ.
    pub fn so_luoi(&self) -> usize {
        self.luoi.len()
    }

    /// Kho ảnh (texture + mipmap theo `IdAnh`) — cho shader vật liệu.
    pub fn anh(&self) -> &KhoAnh {
        &self.anh
    }

    /// (byte đỉnh qua `ghi_dinh`, byte khác) đã ghi từ lần `het_khung` trước.
    pub fn byte_khung(&self) -> (u64, u64) {
        (self.byte_dinh, self.byte_khac)
    }

    /// Mili giây CPU đã dùng để ghi bộ đệm lưới từ lần `het_khung` trước.
    pub fn ms_ghi_khung(&self) -> f64 {
        self.ns_ghi as f64 / 1e6
    }

    /// Chốt số byte của khung (đưa vào `byte_ghi_khung_cuoi`) và đặt lại bộ đếm. Trả tổng byte của khung.
    pub fn het_khung(&mut self) -> u64 {
        let n = self.byte_dinh + self.byte_khac;
        BYTE_KHUNG_CUOI.store(n, Ordering::Relaxed);
        (self.byte_dinh, self.byte_khac, self.ns_ghi) = (0, 0, 0);
        n
    }

    /// Id lớn nhất đã cấp (lưới và ảnh) — mốc để biết lưới nào được tải sau đó.
    pub fn moc_id(&self) -> u32 {
        self.id_cuoi
    }

    /// Nâng mốc id lên ít nhất `moc`: id cấp sau đó > `moc` (nhiều kho dùng chung một bộ vẽ không trùng id).
    pub fn nang_moc_id(&mut self, moc: u32) {
        self.id_cuoi = self.id_cuoi.max(moc);
    }

    /// Có lưới nào được tải sau mốc `moc` không.
    pub fn co_luoi_sau(&self, moc: u32) -> bool {
        self.luoi.range(moc.saturating_add(1)..).next().is_some()
    }

    /// Bỏ mọi lưới/ảnh có id ≤ `moc` mà `dung(id)` trả false (dọn kho ngoài màn hình, xem `ngoai_man`).
    /// Id của mọi lưới/ảnh bị bỏ được thêm vào `da_bo` (để báo lỗi rõ khi cảnh dùng lại, `ngoai_man`).
    pub fn don_cu(&mut self, moc: u32, dung: impl Fn(u32) -> bool, da_bo: &mut std::collections::BTreeSet<u32>) {
        let mut giu = |id: u32| {
            let g = id > moc || dung(id);
            if !g {
                da_bo.insert(id);
            }
            g
        };
        self.luoi.retain(|&id, _| giu(id));
        self.anh.giu(giu);
    }

    fn ghi(&mut self, b: &wgpu::Buffer, dau: u64, du_lieu: &[u8], la_dinh: bool) {
        let t = Instant::now();
        self.hang.write_buffer(b, dau, du_lieu);
        self.ns_ghi += t.elapsed().as_nanos() as u64;
        let n = du_lieu.len() as u64;
        *if la_dinh { &mut self.byte_dinh } else { &mut self.byte_khac } += n;
        self.byte_tong += n;
    }

    /// Bảo đảm lưới `id` có bộ đệm cạnh khung dây (dựng một lần).
    pub fn dam_bao_canh(&mut self, id: IdLuoi) {
        let Some(l) = self.luoi.get_mut(&id) else { return };
        if l.canh.is_some() {
            return;
        }
        let canh = canh_tu_tam(&std::mem::take(&mut l.tam));
        let b = bo_dem(&self.may, "chi_so_canh", canh.len() as u64 * 4, wgpu::BufferUsages::INDEX);
        l.canh = Some((b.clone(), canh.len() as u32));
        if !canh.is_empty() {
            self.ghi(&b, 0, bytemuck::cast_slice(&canh), false);
        }
    }

    fn cap_id(&mut self) -> u32 {
        self.id_cuoi += 1;
        self.id_cuoi
    }
}

impl BoVe for KhoLuoi {
    fn tai_luoi(&mut self, l: &LuoiVe) -> IdLuoi {
        let n = l.vi_tri.len();
        let tam = tam_hop_le(&l.tam, n).into_owned();
        let vi_tri = bo_dem(&self.may, "dinh_vi_tri", n as u64 * 12, wgpu::BufferUsages::VERTEX);
        // bộ đệm mới toàn 0: pháp tuyến thiếu → shader tự tính pháp tuyến phẳng (như crate cũ)
        let phap = bo_dem(&self.may, "dinh_phap", n as u64 * 12, wgpu::BufferUsages::VERTEX);
        let uv = bo_dem(&self.may, "dinh_uv", n as u64 * 8, wgpu::BufferUsages::VERTEX);
        let chi_so = (!tam.is_empty()).then(|| bo_dem(&self.may, "chi_so_tam", tam.len() as u64 * 12, wgpu::BufferUsages::INDEX));
        if n > 0 {
            self.ghi(&vi_tri, 0, bytemuck::cast_slice(&l.vi_tri), false);
            self.ghi(&phap, 0, bytemuck::cast_slice(&l.phap[..l.phap.len().min(n)]), false);
            if let Some(t) = l.uv.as_deref().filter(|t| !t.is_empty()) {
                self.ghi(&uv, 0, bytemuck::cast_slice(&t[..t.len().min(n)]), false);
            }
        }
        if let Some(b) = &chi_so {
            self.ghi(b, 0, bytemuck::cast_slice(&tam), false);
        }
        let id = self.cap_id();
        let ban = l.dong.then(|| {
            let mut p = l.phap[..l.phap.len().min(n)].to_vec();
            p.resize(n, Vec3::ZERO); // khớp bộ đệm GPU: phần thiếu là 0
            (l.vi_tri.clone(), p)
        });
        let lg = LuoiGpu { vi_tri, phap, uv, chi_so, so_dinh: n as u32, so_chi_so: tam.len() as u32 * 3, canh: None, tam, ban, ngoai: false };
        self.luoi.insert(id, lg);
        id
    }

    fn ghi_dinh(&mut self, id: IdLuoi, dau: u32, vi_tri: &[Vec3], phap: &[Vec3]) {
        let Some(l) = self.luoi.get(&id) else {
            return eprintln!("xuong-ve: CẢNH BÁO ghi_dinh: lưới {id} không có — bỏ qua");
        };
        if l.ngoai {
            return eprintln!("xuong-ve: CẢNH BÁO ghi_dinh: lưới {id} do bên ngoài giữ bộ đệm (gắn da GPU) — bỏ qua");
        }
        if vi_tri.len() != phap.len() || dau as usize + vi_tri.len() > l.so_dinh as usize {
            return eprintln!("xuong-ve: CẢNH BÁO ghi_dinh: lưới {id} ({} đỉnh), đầu {dau}, {} vị trí, {} pháp — bỏ qua", l.so_dinh, vi_tri.len(), phap.len());
        }
        if vi_tri.is_empty() {
            return;
        }
        let (v, p, d) = (l.vi_tri.clone(), l.phap.clone(), dau as usize);
        let mut doan = std::mem::take(&mut self.nhap_doan);
        doan.clear();
        match self.luoi.get_mut(&id).and_then(|l| l.ban.as_mut()) {
            Some((bv, bp)) => {
                let (bv, bp) = (&mut bv[d..d + vi_tri.len()], &mut bp[d..d + vi_tri.len()]);
                doan_doi((bv, bp), (vi_tri, phap), GOP, |r| doan.push(r));
                for r in &doan {
                    bv[r.clone()].copy_from_slice(&vi_tri[r.clone()]);
                    bp[r.clone()].copy_from_slice(&phap[r.clone()]);
                }
            }
            None => doan.push(0..vi_tri.len()),
        }
        for r in &doan {
            let o = (d + r.start) as u64 * 12;
            self.ghi(&v, o, bytemuck::cast_slice(&vi_tri[r.clone()]), true);
            self.ghi(&p, o, bytemuck::cast_slice(&phap[r.clone()]), true);
        }
        self.nhap_doan = doan;
    }

    fn tai_anh(&mut self, a: &AnhRgba8) -> IdAnh {
        let id = self.cap_id();
        match self.anh.tai(id, a) {
            Ok(()) => id,
            Err(e) => {
                eprintln!("xuong-ve: CẢNH BÁO tai_anh: {e} — bỏ qua, trả id 0");
                0
            }
        }
    }

    fn tai_luoi_gpu(&mut self, l: &LuoiGpuNgoai) -> Option<IdLuoi> {
        KhoLuoi::tai_luoi_gpu(self, l)
    }

    fn bo(&mut self, id: IdLuoi) {
        if self.luoi.remove(&id).is_none() {
            eprintln!("xuong-ve: CẢNH BÁO bo: lưới {id} không có");
        }
    }

    fn bo_anh(&mut self, id: IdAnh) {
        if !self.anh.bo(id) {
            eprintln!("xuong-ve: CẢNH BÁO bo_anh: ảnh {id} không có");
        }
    }
}

#[path = "kho_luoi_ngoai.rs"]
mod ngoai;
pub use ngoai::LuoiGpuNgoai;

#[cfg(test)]
#[path = "kho_luoi_thu.rs"]
mod thu;
