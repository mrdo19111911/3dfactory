//! Vẽ một `Canh` vào một ảnh đích — KHÔNG dính cửa sổ/winit (XEM-2.1 dùng lại nguyên cho vẽ ngoài màn hình).
//! Cách dùng mỗi khung:
//!   `let canh = ung_dung.khung(dt, &mut bv);` (hoặc `&mut bv.kho`) → `bv.cap_nhat(&canh, &may_quay);` →
//!   `bv.ve_vao(&mut lenh, &dich, &anh_dich, vung)` → nộp lệnh → `bv.kho.het_khung()`.
//! Thứ tự vẽ: nền dải (nếu có) → sàn → mặt các vật → cạnh khung dây → đoạn (xuyên da).
//! Hai kiểu tô vật (XEM-4.1, xem `den.rs`): `Canh.den` rỗng → KIỂU CŨ nguyên văn (màu đặc, 2 đèn + trời gắn theo máy
//! quay như crate cũ, gamma 2,2); có đèn → KIỂU MỚI `ve_vl::BoVatLieu` (ống theo vật liệu, nhiều đèn, ACES + sRGB):
//! trước lượt cảnh có lượt bản đồ bóng (`bong`, chỉ khi có đèn bóng) + ảnh độ che sàn (`tiep_xuc`, chỉ khi có sàn);
//! nền + sàn kiểu mới do `nen::BoNen` vẽ (thay ống NEN/SAN cũ).
//! Chưa dùng: `Canh.gizmo` (XEM-6.2).

use crate::duong::{luoi_san, tu_doan, BoDuong, DinhDuong};
use crate::kho_luoi::KhoLuoi;
use crate::kieu::{Canh, IdLuoi, MayQuay, Vec3};
use crate::mau_vat::{mau_vat_lieu, nen_ve, NenVe, MAU_CANH};
use crate::nen::BoNen;
use crate::ong_dan::tao_bo_ong;
use crate::tong_mau::PHOI_SANG_MAC_DINH;
use crate::ve_vl::BoVatLieu;

/// 40 số thực của `Chung` trong shader: ma trận, mắt, đèn chính, đèn phụ, màu cạnh, nền trên, nền dưới.
fn hang_chung(m: &MayQuay, nen: &NenVe) -> [f32; 40] {
    let (phai, len, lui) = m.truc();
    let den_chinh = (phai * 0.5 + len * 0.8 + lui * 0.6).normalize();
    let den_phu = (-phai * 0.8 + len * 0.15 + lui * 0.35).normalize();
    let mut ra = [0.0f32; 40];
    ra[..16].copy_from_slice(&m.nhin_chieu().to_cols_array());
    ra[16..19].copy_from_slice(&m.mat().to_array());
    ra[20..23].copy_from_slice(&den_chinh.to_array());
    ra[24..27].copy_from_slice(&den_phu.to_array());
    ra[28..32].copy_from_slice(&MAU_CANH);
    if let Some((tren, duoi)) = nen.dai {
        ra[32..35].copy_from_slice(&tren);
        ra[36..39].copy_from_slice(&duoi);
    }
    ra
}

/// "Thế hệ" của tập lưới trong cảnh (đổi khi ứng dụng tải/bỏ lưới) — để máy quay tự vừa khung như crate cũ.
pub fn the_he(canh: &Canh) -> u64 {
    canh.vat.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, v| (h ^ v.luoi as u64).wrapping_mul(0x100_0000_01b3))
}

/// Bộ vẽ cảnh trên GPU: kho lưới (`BoVe`) + các ống dẫn + bộ đệm phụ.
pub struct BoVeGpu {
    /// Kho lưới. `UngDung::khung` nhận `&mut bv` (`canh_ve_bove`: lưới/ảnh chuyển cho kho + nạp nóng shader).
    pub kho: KhoLuoi,
    may: wgpu::Device,
    hang: wgpu::Queue,
    chung: wgpu::Buffer,
    nhom: wgpu::BindGroup,
    ong: [wgpu::RenderPipeline; 5],
    mau: Option<(wgpu::Buffer, usize)>,
    /// Vật sẽ vẽ (đã lọc `hien` và id có thật), theo thứ tự cảnh; vật thứ i dùng màu thể hiện i.
    ds: Vec<IdLuoi>,
    san: BoDuong,
    doan: BoDuong,
    hop_san: Option<(Vec3, Vec3)>,
    co_san: bool,
    khung_day: bool,
    nen: NenVe,
    nhap: Vec<DinhDuong>,
    /// Kiểu mới (cảnh có đèn) cho khung này.
    kieu_moi: bool,
    vl: BoVatLieu,
    /// Nền + sàn + bóng tiếp xúc của kiểu mới (XEM-4.3).
    bo_nen: BoNen,
    phoi_sang: f32,
}

impl BoVeGpu {
    /// `kieu` = kiểu ảnh đích (mặt vẽ cửa sổ, hoặc `KIEU_NGOAI_MAN`).
    pub fn moi(may: &wgpu::Device, hang: &wgpu::Queue, kieu: wgpu::TextureFormat) -> Self {
        let (chung, nhom, ong) = tao_bo_ong(may, kieu);
        let vl = BoVatLieu::moi(may, hang, kieu, &chung);
        let bo_nen = BoNen::moi(may, hang, kieu, vl.nhom0().0);
        BoVeGpu {
            kho: KhoLuoi::moi(may, hang),
            may: may.clone(),
            hang: hang.clone(),
            chung,
            nhom,
            ong,
            mau: None,
            ds: Vec::new(),
            san: BoDuong::default(),
            doan: BoDuong::default(),
            hop_san: None,
            co_san: false,
            khung_day: false,
            nen: nen_ve(&Default::default()),
            nhap: Vec::new(),
            kieu_moi: false,
            vl,
            bo_nen,
            phoi_sang: PHOI_SANG_MAC_DINH,
        }
    }

    /// Dựng sẵn các ống vật liệu ở luồng nền (`BoVatLieu::dung_san`) — cửa sổ gọi một lần lúc mở.
    pub fn dung_san(&mut self) {
        self.vl.dung_san();
    }

    /// Đặt phơi sáng của kiểu mới (mặc định `PHOI_SANG_MAC_DINH`); áp từ lần `cap_nhat` sau.
    pub fn dat_phoi_sang(&mut self, k: f32) {
        self.phoi_sang = k;
    }

    /// Đưa dữ liệu khung này lên GPU (hằng, màu vật, sàn, đoạn, cạnh khung dây). Không giữ mượn `canh`.
    pub fn cap_nhat(&mut self, canh: &Canh, may_quay: &MayQuay) {
        self.nen = nen_ve(&canh.nen);
        self.dat_may(may_quay);
        self.ds.clear();
        self.kieu_moi = crate::den::kieu_moi(canh);
        if self.kieu_moi {
            self.vl.cap_nhat(canh, &self.kho, self.phoi_sang);
            self.bo_nen.cap_nhat(canh, !self.vl.bong.vat().is_empty());
            self.ds.extend(canh.vat.iter().filter(|v| v.hien && self.kho.lay(v.luoi).is_some()).map(|v| v.luoi));
        } else {
            self.cap_nhat_mau(canh);
        }
        self.cap_nhat_phu(canh);
    }

    /// Kiểu cũ: màu đặc từng vật (bộ đệm thể hiện).
    fn cap_nhat_mau(&mut self, canh: &Canh) {
        let mut mau: Vec<[f32; 4]> = Vec::with_capacity(canh.vat.len());
        for v in canh.vat.iter().filter(|v| v.hien && self.kho.lay(v.luoi).is_some()) {
            self.ds.push(v.luoi);
            let [r, g, b] = mau_vat_lieu(&v.vat_lieu);
            mau.push([r, g, b, 1.0]);
        }
        if !mau.is_empty() {
            if self.mau.as_ref().is_none_or(|(_, cap)| *cap < mau.len()) {
                let cap = mau.len().max(16).next_power_of_two();
                let b = self.may.create_buffer(&wgpu::BufferDescriptor { label: Some("mau_vat"), size: cap as u64 * 16, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
                self.mau = Some((b, cap));
            }
            if let Some((b, _)) = &self.mau {
                self.hang.write_buffer(b, 0, bytemuck::cast_slice(&mau));
            }
        }
    }

    /// Phần chung hai kiểu: cạnh khung dây, sàn, đoạn.
    fn cap_nhat_phu(&mut self, canh: &Canh) {
        self.khung_day = canh.khung_day;
        if self.khung_day {
            for &id in &self.ds {
                self.kho.dam_bao_canh(id);
            }
        }
        self.co_san = canh.san;
        if canh.san && self.hop_san != Some(canh.hop) {
            self.san.ghi(&self.may, &self.hang, &luoi_san(canh.hop));
            self.hop_san = Some(canh.hop);
        }
        tu_doan(canh.doan, &mut self.nhap);
        self.doan.ghi(&self.may, &self.hang, &self.nhap);
    }

    /// Chỉ đổi máy quay (hằng chung) cho lần vẽ kế tiếp — chụp lớn dùng tỉ lệ khung riêng (XEM-7.1).
    pub fn dat_may(&self, may_quay: &MayQuay) {
        self.hang.write_buffer(&self.chung, 0, bytemuck::cast_slice(&hang_chung(may_quay, &self.nen)));
    }
}

#[path = "canh_ve_ve.rs"]
mod ve_con;

#[path = "canh_ve_bove.rs"]
mod bove;
