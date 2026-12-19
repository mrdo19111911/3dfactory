//! 17 tư thế chuẩn của cổng da (02_da.md bảng A) + bộ 6 tư thế thử cho TOC/VAI (KIEN_TRUC §5 #16).
//! Chuyển từ Python: `xuong/vang_py/_sinh_da_phu_tu_the.py` (định nghĩa đã sinh golden `lbs_antonia.npz`).
//! Luật chung theo `TenVrm` (không theo tên xương của một model). Mỗi phép xoay = xoay quanh một trục THẾ GIỚI
//! lúc nghỉ qua đầu xương: q cục bộ = trục-góc(R0ᵀ·trục, góc), R0 = phần xoay của `nghi` (như Python).
//! Khuỷu/gối: góc TUYỆT ĐỐI quanh trục bản lề tự nhiên `xuong_kieu::khop_tn` (θ = `goc_quay_toi`).
//! Vai: `CachVai::KhongChiaDon` = như Python/golden; `ChiaDon` = xương đòn nhận 1/3 phần góc thêm.
//! Nắm tay (đợt 13): `nam_tay` = 4 ngón dài như cũ + ngón cái MỚI (`nam_tay_cai.rs`, góc theo trục bảng giới hạn,
//! không tự xuyên xương); `nam_tay_cu` = tư thế cũ (= golden Python `nam_tay` đã sinh). Golden Python cũ so với `nam_tay_cu`.
//! Vai 150° (đợt 13 lượt 2): `vai_150` = nhịp vai–đòn theo `xuong_don.rs` (`vai_150.rs`); `vai_150_cu` = chỉ cánh tay (cũ).
//! Tái lập golden cũ: `voi_tu_the_cu(f)` (= `voi_nam_tay_cu` + `voi_vai_150_cu`).

use crate::kieu::VungKhop;
use std::fmt;
use xuong_kieu::kieu::*;

/// Tên 17 tư thế chuẩn, đúng thứ tự bảng A (và `vao.tu_the.ten` của golden).
pub const TEN_17: [&str; 17] = [
    "khuyu_45", "khuyu_70", "khuyu_90", "khuyu_120", "khuyu_140", "goi_120", "hang_90", "vai_90", "vai_150",
    "co_cui_40", "co_ngua_40", "co_xoay_40", "co_nghieng_40", "ngoi_xom", "van_than_45", "van_cang_tay_90", "nam_tay",
];

/// Tên 6 tư thế thử TOC/VAI.
pub const TEN_6_TOC: [&str; 6] = ["A", "T", "gio_tay_160", "squat", "ngoi", "cui_40_quay_70"];

/// Biến thể: vặn thân −45° (về phải), vai chia 1/3 góc cho xương đòn (không golden); `nam_tay_cu` = nắm tay CŨ của cổng
/// (tới đợt 12; = golden Python `nam_tay` trong `lbs_antonia`, `phu*_antonia_f32`, nền v4/v5).
/// `vai_150_cu` = vai 150° CŨ của cổng (chỉ cánh tay xoay; = golden Python `vai_150`).
pub const TEN_BIEN_THE: [&str; 5] = ["van_than_am_45", "vai_90_chia_don", "vai_150_chia_don", "nam_tay_cu", "vai_150_cu"];

/// Phần góc thêm của vai giao cho xương đòn ở `CachVai::ChiaDon`.
pub const PHAN_DON: f64 = 1.0 / 3.0;

/// Cách dạng tay ở vai_90/vai_150.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CachVai {
    /// Chỉ cánh tay xoay (như Python, trùng golden).
    #[default]
    KhongChiaDon,
    /// Xương đòn nhận `PHAN_DON` phần góc thêm, cánh tay phần còn lại.
    ChiaDon,
}

/// Lỗi dựng tư thế (không panic).
#[derive(Clone, Debug, PartialEq)]
pub enum LoiTuThe {
    TenLa(String),
    /// Khung không gán xương VRM cần cho tư thế.
    ThieuXuong { tu_the: String, xuong: &'static str },
    /// Xương cần có cha (khớp bản lề) nhưng là gốc.
    KhongCoCha { tu_the: String, xuong: &'static str },
}

impl fmt::Display for LoiTuThe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoiTuThe::TenLa(t) => write!(f, "tư thế chuẩn lạ: '{t}'"),
            LoiTuThe::ThieuXuong { tu_the: t, xuong: x } => write!(f, "tư thế '{t}': khung thiếu xương VRM '{x}'"),
            LoiTuThe::KhongCoCha { tu_the: t, xuong: x } => write!(f, "tư thế '{t}': xương '{x}' không có cha"),
        }
    }
}

impl std::error::Error for LoiTuThe {}

/// Một phép xoay đã đặt: xương, trục thế giới lúc nghỉ (đơn vị), góc (rad) — so với cha.
#[derive(Clone, Debug, PartialEq)]
pub struct GhiXoay { pub xuong: usize, pub truc: Vec3, pub goc: f32 }

/// Một tư thế chuẩn: tư thế đủ xương + các vùng khớp cần đo.
#[derive(Clone, Debug, PartialEq)]
pub struct TuTheChuan {
    pub ten: String,
    /// TRS cục bộ tuyệt đối (`hinh` = 0 theo số nút gạt của nhân vật; rỗng khi dựng từ khung).
    pub tu_the: TuThe,
    /// Độ lệch so nghỉ mỗi xương (như `ChuyenDong.xoay`, `vao.xoay.<tt>` của golden).
    pub xoay: Vec<Quat>,
    pub ghi: Vec<GhiXoay>,
    pub vung: Vec<VungKhop>,
    /// Tư thế đối xứng trái/phải (đo lệch T/P).
    pub doi_xung: bool,
}

mod dat;
mod dung;
/// Ngón cái của nắm tay cổng theo trục bảng giới hạn (đợt 13).
pub mod nam_tay_cai;
/// Vai 150° của cổng có nhịp vai–đòn theo `xuong_don.rs` (đợt 13 lượt 2).
pub mod vai_150;
/// Ứng viên đợt 13 (cổng chưa gọi): vai có nhịp vai–cánh tay 2:1.
pub mod vai_nhip;

use dung::{moi, xong};

/// Dựng tư thế `ten` (17 chuẩn, 6 TOC hoặc biến thể) cho khung bất kỳ có tên VRM. `cach` chỉ áp cho
/// vai_90/vai_150. `tu_the.hinh` rỗng (gọi qua `bo_*` để có đủ nút gạt).
pub fn tu_the(k: &BoKhung, ten: &str, cach: CachVai) -> Result<TuTheChuan, LoiTuThe> {
    let mut d = moi(k, ten.to_string());
    let dung = match ten {
        "nam_tay" if NAM_TAY_CU.with(|c| c.get()) => "nam_tay_cu",
        "vai_150" if VAI_150_CU.with(|c| c.get()) && cach == CachVai::KhongChiaDon => "vai_150_cu",
        _ => ten,
    };
    let doi_xung = d.dat(dung, cach)?;
    Ok(xong(d, doi_xung))
}

thread_local! {
    static NAM_TAY_CU: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static VAI_150_CU: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Như `voi_nam_tay_cu` cho `vai_150` (tư thế CŨ: chỉ cánh tay xoay, = golden Python; tên ô vẫn `vai_150`).
pub fn voi_vai_150_cu<R>(f: impl FnOnce() -> R) -> R {
    let cu = VAI_150_CU.with(|c| c.replace(true));
    let ra = f();
    VAI_150_CU.with(|c| c.set(cu));
    ra
}

/// Cả hai tư thế CŨ (`nam_tay`, `vai_150`) — để tái lập golden Python / nền v4–v5 đo trên bộ 17 tư thế cũ.
pub fn voi_tu_the_cu<R>(f: impl FnOnce() -> R) -> R {
    voi_nam_tay_cu(|| voi_vai_150_cu(f))
}

/// Chạy `f` với tư thế tên `nam_tay` dựng theo tư thế CŨ (`nam_tay_cu`, tên ô vẫn `nam_tay`) trong luồng hiện tại —
/// CHỈ để tái lập số/golden đo trên tư thế cũ (golden Python `lbs_antonia`, nền N v4/v5). Cổng mặc định dùng tư thế mới.
pub fn voi_nam_tay_cu<R>(f: impl FnOnce() -> R) -> R {
    let cu = NAM_TAY_CU.with(|c| c.replace(true));
    let ra = f();
    NAM_TAY_CU.with(|c| c.set(cu));
    ra
}

/// Một khớp bản lề (khuỷu, gối, đốt ngón) của xương VRM `t` tới góc tuyệt đối `goc_do` — cho khung chỉ có một
/// bên (vd khung giả của lõi).
pub fn gap_ban_le(k: &BoKhung, t: TenVrm, goc_do: f32) -> Result<TuTheChuan, LoiTuThe> {
    let mut d = moi(k, format!("ban_le_{}_{goc_do}", t.ten()));
    d.ban_le(t, goc_do as f64)?;
    Ok(xong(d, false))
}

/// Dựng một danh sách tư thế cho nhân vật (nút gạt = 0); lỗi đầu tiên → dừng.
pub fn bo_ten(nv: &NhanVat, ten: &[&str], cach: CachVai) -> Result<Vec<TuTheChuan>, LoiTuThe> {
    let hinh = |mut x: TuTheChuan| (x.tu_the.hinh = vec![0.0; nv.hinh.len()], x).1;
    ten.iter().map(|t| tu_the(&nv.khung, t, cach).map(hinh)).collect()
}

/// 17 tư thế chuẩn, vai như Python (không chia đòn). Khung thiếu xương VRM cần → lỗi.
pub fn bo_17(nv: &NhanVat) -> Result<Vec<TuTheChuan>, LoiTuThe> {
    bo_ten(nv, &TEN_17, CachVai::KhongChiaDon)
}

/// Bộ 6 tư thế thử TOC/VAI (A 45°, T 90°, giơ tay 160° chia đòn, squat = ngồi xổm, ngồi háng 90° + gối 90°,
/// cúi 40° rồi quay đầu 70° quanh trục đứng, chia đều cổ/đầu).
pub fn bo_6_toc(nv: &NhanVat) -> Result<Vec<TuTheChuan>, LoiTuThe> {
    bo_ten(nv, &TEN_6_TOC, CachVai::KhongChiaDon)
}
