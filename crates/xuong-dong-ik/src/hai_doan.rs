//! IK giải tích hai đoạn (đùi–ống chân, cánh tay–cẳng tay). Port `ik_hai_doan` của `_dong_xoay.py`
//! + báo khoảng thiếu (m) khi đích ngoài tầm.
//!
//! Hằng hướng dự phòng của Python đã đổi sang hệ glTF bằng `C` (`vang_py/chung.py`):
//! `−LEN` (đích trùng gốc) = (0, −1, 0); trục phụ `TRAI` = (1, 0, 0), `LEN` = (0, 1, 0). Phép chọn trục phụ
//! xét |e.x| — trục x giống nhau ở hai hệ nên nhánh rẽ trùng Python.

use crate::kieu::V3;

/// Tỉ lệ co lại khi kẹp khoảng cách về [|dai1 − dai2|, dai1 + dai2] (như `du` Python).
pub const DU: f64 = 1e-6;

/// Ngưỡng độ dài coi là vectơ 0 (như `don_vi` Python).
const GAN_KHONG: f64 = 1e-9;

/// Chuẩn hoá như `don_vi(v)` Python không dự phòng: chia cho max(‖v‖, 1e-300).
#[inline]
fn chia_do_dai(v: V3) -> V3 {
    v / v.length().max(1e-300)
}

/// Chuẩn hoá như `don_vi(v, du_phong)` Python: ‖v‖ ≤ 1e-9 thì trả `du_phong`.
#[inline]
fn don_vi_hoac(v: V3, du_phong: V3) -> V3 {
    let n = v.length();
    if n > GAN_KHONG {
        v / n.max(1e-300)
    } else {
        du_phong
    }
}

/// Từ khớp gốc `goc`, đích đầu mút `dich`, độ dài hai đoạn và phía khớp giữa chìa ra `huong_gap`:
/// trả (d1, d2, thiếu):
/// - `d1`, `d2`: hướng ĐƠN VỊ của đoạn 1 và đoạn 2 (khoá golden `ra.d1`, `ra.d2`);
///   khớp giữa = goc + dai1·d1 (khoá `ra.giua`); đầu mút = giữa + dai2·d2 (khoá `ra.mut`);
/// - thiếu = ‖đầu mút − đích‖ (m) (khoá `ra.cach_dich`): ≈ 0 (sai số làm tròn) khi trong tầm; khi đích quá
///   xa/quá gần thì khoảng cách gốc–đích bị kẹp về [|dai1 − dai2| + DU·(dai1 + dai2), (dai1 + dai2)·(1 − DU)]
///   (hướng giữ nguyên, đầu mút nằm trên tia gốc→đích) nên thiếu = |‖đích − gốc‖ − khoảng đã kẹp|.
///
/// Nhánh suy biến (y Python): đích trùng gốc (‖đích − gốc‖ ≤ 1e-9) → trục gốc–đích = (0, −1, 0);
/// `huong_gap` song song trục hoặc bằng 0 → mặt gập dựng từ trục phụ (1,0,0) (nếu |e.x| < 0,9) hoặc (0,1,0).
pub fn ik_hai_doan(goc: V3, dich: V3, dai1: f64, dai2: f64, huong_gap: V3) -> (V3, V3, f64) {
    let v = dich - goc;
    let e = don_vi_hoac(v, V3::NEG_Y);
    // np.clip(kc, thấp, cao) = min(max(kc, thấp), cao).
    let thap = (dai1 - dai2).abs() + DU * (dai1 + dai2);
    let cao = (dai1 + dai2) * (1.0 - DU);
    let kc = v.length().max(thap).min(cao);
    // Phía gập: thành phần của huong_gap vuông góc trục; suy biến thì lấy trục phụ.
    let p = huong_gap - huong_gap.dot(e) * e;
    let khac = if e.x.abs() < 0.9 { V3::X } else { V3::Y };
    let p = don_vi_hoac(p, chia_do_dai(khac - khac.dot(e) * e));
    // Tam giác gốc–giữa–mút: a = hình chiếu khớp giữa lên trục, h = độ cao khỏi trục.
    let a = (dai1 * dai1 - dai2 * dai2 + kc * kc) / (2.0 * kc);
    let h = (dai1 * dai1 - a * a).max(0.0).sqrt();
    let giua = e * a + p * h;
    let d1 = chia_do_dai(giua);
    let d2 = chia_do_dai(e * kc - giua);
    let dau_mut = goc + dai1 * d1 + dai2 * d2;
    (d1, d2, (dau_mut - dich).length())
}
