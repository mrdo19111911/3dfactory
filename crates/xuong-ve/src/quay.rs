//! Quay dãy ảnh `anh_00001.png…` với dt cố định (XEM-7.2).
//!
//! - Không cửa sổ: `quay(u, thu_muc, fps, giay, co)` — MỘT `NgoaiMan` (thiết bị GPU chung + ống dẫn + ảnh đích)
//!   dùng lại cho mọi khung; máy quay sống qua các khung như trong cửa sổ (`ve_tu_dong`); mã hoá + ghi PNG đẩy
//!   sang luồng phụ (`quay_ghi::BoGhi`) để GPU vẽ khung sau trong lúc CPU nén khung trước.
//! - Trong vòng cửa sổ: `XUONG_XEM_QUAY=<thư mục>;<fps>;<giây>` (đọc ở `tat_dinh`, chạy ở `quay_cua_so`).
//!
//! Thời gian: ảnh thứ k (đếm từ 1) là cảnh sau đúng k bước, tại t_k = k/fps. dt bước k = t_k − t_(k−1) với
//! t_k làm tròn f32 — về số học là hằng 1/fps, nhưng cộng dồn ra ĐÚNG từng bit t_k (không trôi số thực), nên
//! ảnh k trùng ảnh chụp đơn một bước dt = k/fps của ứng dụng cộng dồn giờ.
//!
//! Thư mục đích: chưa có → tạo. Đã có file trùng tên bất kỳ trong `anh_00001..anh_n` → lỗi, KHÔNG ghi đè, không
//! xoá gì (mỗi file còn được mở bằng `create_new`, nên kể cả file mọc ra giữa chừng cũng không bị ghi đè).

use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::kieu::{MayQuay, UngDung};
use crate::ngoai_man::{gpu_chung, NgoaiMan};
use crate::quay_ghi::{so_luong_ghi_mac_dinh, BoGhi};

/// Số khung tối đa (tên file 5 chữ số).
pub const SO_KHUNG_TOI_DA: u32 = 99_999;

/// Cấu hình `XUONG_XEM_QUAY=<thư mục>;<fps>;<giây>`.
#[derive(Clone, Debug, PartialEq)]
pub struct CauHinhQuay {
    pub thu_muc: PathBuf,
    pub fps: f32,
    pub giay: f32,
}

/// Phân tích `<thư mục>;<fps>;<giây>` (thư mục được phép chứa `;`: tách từ phải).
pub fn phan_tich_quay(s: &str) -> Result<CauHinhQuay, String> {
    let loi = || format!("cần <thư mục>;<fps>;<giây>, ví dụ D:/quay;30;2, nhận '{s}'");
    let mut p = s.rsplitn(3, ';');
    let (giay, fps, thu_muc) = (p.next().ok_or_else(loi)?, p.next().ok_or_else(loi)?, p.next().ok_or_else(loi)?);
    let so = |x: &str| x.trim().parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0);
    let (fps, giay) = (so(fps).ok_or_else(loi)?, so(giay).ok_or_else(loi)?);
    let thu_muc = thu_muc.trim();
    if thu_muc.is_empty() {
        return Err(loi());
    }
    so_khung(fps, giay)?;
    Ok(CauHinhQuay { thu_muc: PathBuf::from(thu_muc), fps, giay })
}

/// Số khung = làm tròn(fps × giây), 1..=99 999.
pub fn so_khung(fps: f32, giay: f32) -> Result<u32, String> {
    let n = (fps as f64 * giay as f64).round();
    if !(fps.is_finite() && fps > 0.0 && giay.is_finite() && giay > 0.0) || !(1.0..=SO_KHUNG_TOI_DA as f64).contains(&n) {
        return Err(format!("quay: fps {fps} × {giay} s phải cho 1..={SO_KHUNG_TOI_DA} khung"));
    }
    Ok(n as u32)
}

/// Tên file của ảnh thứ k (đếm từ 1): `anh_00001.png`.
pub fn ten_anh(k: u32) -> String {
    format!("anh_{k:05}.png")
}

/// Thời điểm (giây) của ảnh thứ k: k/fps làm tròn f32.
pub fn moc_giay(k: u32, fps: f32) -> f32 {
    k as f32 / fps
}

/// dt của bước thứ k (k ≥ 1) = t_k − t_(k−1) — xem doc đầu tệp.
pub fn dt_khung(k: u32, fps: f32) -> f32 {
    moc_giay(k, fps) - moc_giay(k.saturating_sub(1), fps)
}

/// Tạo thư mục (nếu chưa có) và kiểm không có file nào trùng tên `anh_00001..n`. Trả các đường dẫn sẽ ghi.
pub fn chuan_bi_thu_muc(thu_muc: &Path, n: u32) -> Result<Vec<PathBuf>, String> {
    std::fs::create_dir_all(thu_muc).map_err(|e| format!("quay: không tạo được thư mục {}: {e}", thu_muc.display()))?;
    let cac: Vec<PathBuf> = (1..=n).map(|k| thu_muc.join(ten_anh(k))).collect();
    let trung: Vec<&PathBuf> = cac.iter().filter(|p| p.exists()).collect();
    if let Some(dau) = trung.first() {
        return Err(format!(
            "quay: thư mục {} đã có {} ảnh trùng tên (đầu tiên: {}) — không ghi đè; hãy chọn thư mục khác hoặc tự dọn",
            thu_muc.display(),
            trung.len(),
            dau.display()
        ));
    }
    Ok(cac)
}

/// Kết quả một lần quay.
#[derive(Clone, Debug)]
pub struct KetQuaQuay {
    pub so_khung: u32,
    pub tep: Vec<PathBuf>,
    /// ms trung bình mỗi khung, tính cả chờ ghi xong file cuối.
    pub ms_moi_khung: f64,
    /// ms trung bình mỗi khung chỉ phần chạy ứng dụng + vẽ + đọc ảnh về CPU.
    pub ms_ve_moi_khung: f64,
}

/// Quay `fps × giay` khung cỡ `co` (rộng, cao) vào `thu_muc` — không cửa sổ. Máy quay bắt đầu từ
/// `MayQuay::default()` rồi tự vừa khung như cửa sổ. Ghi PNG bằng các luồng phụ (số luồng mặc định).
pub fn quay(u: &mut dyn UngDung, thu_muc: &Path, fps: f32, giay: f32, co: (u32, u32)) -> Result<KetQuaQuay, String> {
    quay_voi(u, thu_muc, fps, giay, co, so_luong_ghi_mac_dinh())
}

/// Như `quay` nhưng chọn số luồng ghi PNG (0 = mã hoá + ghi ngay trên luồng gọi, để đo so sánh).
pub fn quay_voi(u: &mut dyn UngDung, thu_muc: &Path, fps: f32, giay: f32, co: (u32, u32), so_luong_ghi: usize) -> Result<KetQuaQuay, String> {
    let n = so_khung(fps, giay)?;
    // kiểm cỡ ảnh (và có GPU) TRƯỚC khi tạo thư mục: tham số sai thì không để lại thư mục rỗng
    let gpu = gpu_chung()?;
    let toi_da = gpu.may.limits().max_texture_dimension_2d;
    if co.0 == 0 || co.1 == 0 || co.0 > toi_da || co.1 > toi_da {
        return Err(format!("quay: cỡ ảnh {}×{} không hợp lệ (1..={toi_da} mỗi cạnh)", co.0, co.1));
    }
    let tep = chuan_bi_thu_muc(thu_muc, n)?;
    let mut nm = NgoaiMan::moi(gpu);
    nm.tu_don(false); // MỘT ứng dụng sống suốt lần quay, tự `bo` lưới như trong cửa sổ
    let mut cam = MayQuay::default();
    let mut ghi = BoGhi::moi(so_luong_ghi);
    let t0 = Instant::now();
    let mut ms_ve = 0.0;
    for (i, duong) in tep.iter().enumerate() {
        let t = Instant::now();
        let a = nm.ve_tu_dong(u, co.0, co.1, &mut cam, dt_khung(i as u32 + 1, fps))?;
        ms_ve += t.elapsed().as_secs_f64() * 1e3;
        ghi.ghi(a, duong.clone())?;
    }
    ghi.xong()?;
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    Ok(KetQuaQuay { so_khung: n, tep, ms_moi_khung: ms / n as f64, ms_ve_moi_khung: ms_ve / n as f64 })
}
