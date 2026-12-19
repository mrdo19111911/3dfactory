//! Vẽ ngoài màn hình: không cửa sổ, ảnh đích cỡ tuỳ ý (XEM-2.1). Cùng mã vẽ với cửa sổ (`canh_ve::BoVeGpu`),
//! chỉ khác: không egui, ảnh đích `KIEU_NGOAI_MAN`, đọc ảnh về CPU.
//!
//! Tái dùng để nhanh:
//! - Thiết bị GPU mở MỘT lần cho cả tiến trình (`gpu_chung`), mọi luồng dùng chung.
//! - `ve_ngoai` giữ MỘT `NgoaiMan` chung (ống dẫn đã dịch, ảnh đích theo cỡ gần nhất) nhưng kho lưới/ảnh
//!   RIÊNG cho từng ứng dụng gọi (khoá = địa chỉ ứng dụng): ứng dụng A, B gọi xen kẽ không dọn lưới của nhau.
//!   Kho được lắp vào bộ vẽ khi tới lượt ứng dụng đó (đổi chỗ, không chép). Giữ tối đa `SO_KHO_VE_NGOAI_TOI_DA`
//!   kho; quá thì thu hồi kho ÍT DÙNG NHẤT (ít lượt nhất, hoà thì lâu không dùng nhất; in cảnh báo) — nhiều ứng
//!   dụng gọi vòng tròn thì các kho dùng nhiều vẫn sống, chỉ kho mới/ít dùng bị thu hồi (không tráo hết như LRU).
//!   Ứng dụng bị thu hồi kho gọi lại mà cảnh dùng lưới cũ thì nhận Err rõ ràng (không vẽ ảnh sai im lặng).
//!   Id lưới/ảnh không trùng giữa các kho (`nang_moc_id`).
//! Dọn kho trong MỘT kho (không dựa vào địa chỉ): ứng dụng tạm không bao giờ gọi `bo` và ứng dụng tạm kế tiếp
//! thường trùng địa chỉ, nên sau mỗi khung, nếu khung đó TẢI lưới mới mà cảnh KHÔNG dùng lưới cũ nào → coi là
//! ứng dụng mới (hoặc thay cả cảnh): mọi lưới/ảnh cũ mà cảnh không dùng bị giải phóng. Ứng dụng sống lâu tự quản
//! lưới (ví dụ giữ lưới dự phòng ngoài cảnh) thì dùng `NgoaiMan::moi` + `tu_don(false)` (như cửa sổ: chỉ `bo`).
//! Cảnh dùng lại lưới/ảnh đã bị tự dọn → Err rõ ràng (không ra ảnh trống im lặng).

use std::cell::Cell;
use std::collections::BTreeSet;
use std::sync::OnceLock;

use crate::canh_ve::{the_he, BoVeGpu};
use crate::chup::AnhChup;
use crate::kho_luoi::KhoLuoi;
use crate::kieu::{AnhRgba8, Canh, MayQuay, UngDung};
use crate::thiet_bi::{DichVe, Gpu, KIEU_NGOAI_MAN};

/// Thiết bị GPU không cửa sổ dùng chung cả tiến trình (mở lần đầu cần; lỗi mở cũng được nhớ).
pub fn gpu_chung() -> Result<&'static Gpu, String> {
    static GPU: OnceLock<Result<Gpu, String>> = OnceLock::new();
    GPU.get_or_init(Gpu::ngoai_man).as_ref().map_err(Clone::clone)
}

/// Bộ vẽ ngoài màn hình giữ được giữa các lần vẽ.
pub struct NgoaiMan {
    may: wgpu::Device,
    hang: wgpu::Queue,
    bv: BoVeGpu,
    /// Ảnh MSAA + ảnh đích theo cỡ gần nhất.
    dich: Option<(DichVe, AnhChup)>,
    /// Tự dọn kho sau mỗi khung (`don_kho`, mặc định bật).
    tu_don: bool,
    /// Kho vừa được tạo cho lượt này: cảnh dùng id lưới không có trong kho → Err (kho của ứng dụng đã bị bỏ).
    kho_moi: bool,
    /// Id lưới/ảnh đã bị `don_kho` tự dọn — cảnh dùng lại → Err (id không bao giờ cấp lại nên không nhầm).
    da_don: BTreeSet<u32>,
}

/// Dọn kho sau một khung (luật ở doc đầu tệp). `moc` = id lớn nhất trước khi gọi `khung`. Id bị dọn → `da_don`.
fn don_kho(kho: &mut KhoLuoi, moc: u32, canh: &Canh, da_don: &mut BTreeSet<u32>) {
    let dung_cu = |id: u32| id <= moc && canh.vat.iter().any(|v| v.luoi == id);
    if !kho.co_luoi_sau(moc) || canh.vat.iter().any(|v| dung_cu(v.luoi)) {
        return;
    }
    kho.don_cu(moc, |id| canh.vat.iter().any(|v| v.luoi == id || v.vat_lieu.cac_anh().contains(&Some(id))), da_don);
}

/// Err nếu cảnh dùng lưới/ảnh đã bị tự dọn (ứng dụng giữ id ngoài cảnh rồi thay cả cảnh, xem doc đầu tệp).
fn kiem_da_don(kho: &KhoLuoi, canh: &Canh, da_don: &BTreeSet<u32>) -> Result<(), String> {
    if da_don.is_empty() {
        return Ok(());
    }
    for v in canh.vat {
        let anh = v.vat_lieu.cac_anh().into_iter().flatten().filter(|&a| kho.anh().lay(a).is_none());
        let mat = (kho.lay(v.luoi).is_none()).then_some(v.luoi).into_iter().chain(anh).find(|id| da_don.contains(id));
        if let Some(id) = mat {
            return Err(format!("ve_ngoai: cảnh dùng lưới/ảnh {id} đã bị TỰ DỌN (một khung trước tải lưới mới mà cảnh không dùng lưới cũ nào → coi như ứng dụng mới) — giữ lưới ngoài cảnh thì dùng NgoaiMan::moi + tu_don(false), hoặc tải lại"));
        }
    }
    Ok(())
}

/// Đặt cờ "đang vẽ" của luồng, trả lại khi ra khỏi tầm (kể cả khi `khung` của ứng dụng panic).
struct CoDangVe(&'static std::thread::LocalKey<Cell<bool>>);

impl Drop for CoDangVe {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

impl NgoaiMan {
    pub fn moi(gpu: &Gpu) -> Self {
        NgoaiMan { may: gpu.may.clone(), hang: gpu.hang.clone(), bv: BoVeGpu::moi(&gpu.may, &gpu.hang, KIEU_NGOAI_MAN), dich: None, tu_don: true, kho_moi: false, da_don: BTreeSet::new() }
    }

    /// Bật/tắt tự dọn kho sau mỗi khung (mặc định bật, xem doc đầu tệp). Tắt khi MỘT ứng dụng sống lâu dùng bộ vẽ
    /// này và tự `bo` lưới của mình (như trong cửa sổ) — lưới giữ ngoài cảnh không bị dọn.
    pub fn tu_don(&mut self, bat: bool) {
        self.tu_don = bat;
    }

    /// Kho lưới/ảnh hiện tại (để đo, kiểm).
    pub fn kho(&self) -> &KhoLuoi {
        &self.bv.kho
    }

    /// Phơi sáng của kiểu mới (cảnh có đèn, XEM-4.1) cho các lần vẽ sau.
    pub fn dat_phoi_sang(&mut self, k: f32) {
        self.bv.dat_phoi_sang(k);
    }

    /// Ảnh đích cỡ `rong × cao` (dựng lại chỉ khi đổi cỡ).
    fn dam_bao_dich(&mut self, rong: u32, cao: u32) {
        if self.dich.as_ref().is_none_or(|(_, a)| (a.rong, a.cao) != (rong, cao)) {
            self.dich = Some((DichVe::moi(&self.may, rong, cao, KIEU_NGOAI_MAN), AnhChup::moi(&self.may, rong, cao, KIEU_NGOAI_MAN)));
        }
    }

    /// Chạy MỘT khung của `u` (tiến `dt` giây) rồi vẽ ra ảnh `rong × cao` RGBA8 sRGB (alpha 255).
    /// Máy quay: bản sao của `may` với tỉ lệ khung = rong/cao; nếu cảnh phát `lenh_cam` (ví dụ khung đầu đòi
    /// vừa khung) thì lệnh được áp lên bản sao đó cho RIÊNG khung này. `may` của người gọi không đổi.
    pub fn ve(&mut self, u: &mut dyn UngDung, rong: u32, cao: u32, may: &MayQuay, dt: f32) -> Result<AnhRgba8, String> {
        self.ve_voi_may(u, rong, cao, &mut may.clone(), false, dt)
    }

    /// Như `ve` nhưng máy quay sống qua các khung y như trong cửa sổ: tự vừa khung khi có lưới mới
    /// (`MayQuay::tu_dong`) và áp `lenh_cam` lên CHÍNH `may`. Gọi n lần = n khung của cửa sổ (cùng dt).
    pub fn ve_tu_dong(&mut self, u: &mut dyn UngDung, rong: u32, cao: u32, may: &mut MayQuay, dt: f32) -> Result<AnhRgba8, String> {
        self.ve_voi_may(u, rong, cao, may, true, dt)
    }

    fn ve_voi_may(&mut self, u: &mut dyn UngDung, rong: u32, cao: u32, cam: &mut MayQuay, tu_dong: bool, dt: f32) -> Result<AnhRgba8, String> {
        let toi_da = self.may.limits().max_texture_dimension_2d;
        if rong == 0 || cao == 0 || rong > toi_da || cao > toi_da {
            return Err(format!("ve_ngoai: cỡ {rong}×{cao} không hợp lệ (1..={toi_da} mỗi cạnh)"));
        }
        cam.ti_le = rong as f32 / cao as f32;
        {
            let moc = self.bv.kho.moc_id();
            let canh = u.khung(dt, &mut self.bv.kho);
            kiem_da_don(&self.bv.kho, &canh, &self.da_don)?;
            if self.tu_don {
                don_kho(&mut self.bv.kho, moc, &canh, &mut self.da_don);
            }
            if std::mem::take(&mut self.kho_moi) {
                if let Some(v) = canh.vat.iter().find(|v| (1..=moc).contains(&v.luoi) && self.bv.kho.lay(v.luoi).is_none()) {
                    return Err(format!("ve_ngoai: cảnh dùng lưới {} không còn trong kho (kho của ứng dụng này đã bị bỏ vì quá {SO_KHO_VE_NGOAI_TOI_DA} ứng dụng gọi xen kẽ) — tải lại lưới hoặc dùng NgoaiMan riêng", v.luoi));
                }
            }
            cam.dat_co(canh.co());
            if tu_dong {
                cam.tu_dong(!canh.vat.is_empty(), the_he(&canh), canh.hop);
            }
            if let Some(l) = canh.lenh_cam {
                cam.lenh(l, canh.hop);
            }
            self.bv.cap_nhat(&canh, cam);
        }
        self.dam_bao_dich(rong, cao);
        let (dich, anh) = self.dich.as_ref().expect("vừa dựng");
        let mut lenh = self.may.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ve_ngoai") });
        self.bv.ve_vao(&mut lenh, dich, &anh.nhin, [0, 0, rong, cao]);
        self.hang.submit([lenh.finish()]);
        self.bv.kho.het_khung();
        let rgb = anh.doc_rgb(&self.may, &self.hang)?;
        let dl = rgb.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect();
        Ok(AnhRgba8 { rong, cao, dl, srgb: true })
    }
}

#[path = "ngoai_man_chung.rs"]
mod chung;
pub use chung::{thong_ke_ve_ngoai, ve_ngoai, SO_KHO_VE_NGOAI_TOI_DA};
