//! Chống lộ da (b) (VAI-2.7): đỉnh áo có kc có dấu tới thân < offset → đẩy ra đúng offset.
//!
//! Hai đường:
//! - `day_ao` / `day_ao_dem`: tổng quát qua `TruongKc` (mỗi đỉnh một truy vấn kc, lặp ≤ `LUOT_TOI_DA` lượt
//!   cho vùng lõm). Đúng nhưng mỗi khung tốn một truy vấn cây hộp bao/đỉnh.
//! - `DayAoNhanh` (`day_nhanh`): mỗi khung tính sẵn tam giác thân (`mat_tam`), khớp lại cây hộp bao thân
//!   (`o_than`) và đánh dấu tam giác nguy (`o_than_nguy`); mỗi đỉnh áo bắt đầu từ tam giác của khung trước rồi
//!   ĐI BỘ (`di_bo`, ở đây) qua cạnh kề tới tam giác có lăng trụ chứa điểm → kc = khoảng cách tới mặt phẳng;
//!   kẹt/biên → điểm gần nhất trên tam giác cuối. Đi bộ chỉ cho cực tiểu CỤC BỘ: ở nếp gập thân tự chồng (khớp
//!   gập sâu) hay hai phần thân chạm nhau, đỉnh đẩy ra khỏi tấm này có thể còn trong tấm kia. Vì vậy sau đi bộ,
//!   `OThan::an_toan` chứng nhận không có tam giác nguy gần đỉnh; không chứng nhận được → tìm chính xác và đẩy
//!   lặp (`nep_gap`), chỉ cho số ít đỉnh ở vùng gập.
//! Đỉnh đã đủ xa: không đổi bit. Đỉnh không hữu hạn: giữ nguyên, ĐẾM (không che).

use crate::kieu::{SoDoDay, TruongKc, Vec3};
use crate::mat_tam::MatTam;
use xuong_va_cham::kc_luoi::diem_gan_tam_giac;

/// Số lượt đẩy tối đa mỗi đỉnh của đường tổng quát.
pub const LUOT_TOI_DA: usize = 4;
/// Số bước đi bộ tối đa mỗi đỉnh mỗi khung của đường nhanh.
pub const BUOC_DI_TOI_DA: usize = 32;
/// Đường tổng quát: kc ≥ offset − `DUNG_SAI_KC` (m) coi là đủ (sai số làm tròn f32 sau một lượt đẩy).
pub const DUNG_SAI_KC: f32 = 1e-6;
/// Số tam giác vừa đi qua được nhớ để nhận ra vòng lặp (quạt quanh một đỉnh thường ≤ 8 tam giác).
const VONG_DA_QUA: usize = 8;
/// Dung sai toạ độ trọng tâm khi xét "trong lăng trụ".
const EPS_BARY: f32 = 1e-6;

/// Đẩy đỉnh áo ra ngoài thân ≥ `offset` (mét) qua trường kc tổng quát.
pub fn day_ao(dinh_ao: &mut [Vec3], than_kc: &dyn TruongKc, offset: f32) {
    day_ao_dem(dinh_ao, than_kc, offset);
}

/// Như `day_ao`, trả số đếm (`so_lui` = số đỉnh vẫn < offset − `DUNG_SAI_KC` sau `LUOT_TOI_DA` lượt).
pub fn day_ao_dem(dinh_ao: &mut [Vec3], than_kc: &dyn TruongKc, offset: f32) -> SoDoDay {
    let mut s = SoDoDay::default();
    for p in dinh_ao.iter_mut() {
        if !p.is_finite() {
            s.so_khong_huu_han += 1;
            continue;
        }
        let mut da_day = false;
        let mut xong = false;
        for _ in 0..LUOT_TOI_DA {
            let (d, n) = than_kc.kc(*p);
            if !d.is_finite() || !n.is_finite() {
                s.so_khong_huu_han += 1;
                xong = true;
                break;
            }
            if d >= offset - DUNG_SAI_KC {
                xong = true;
                break;
            }
            *p += (offset - d) * n;
            da_day = true;
        }
        s.so_day += da_day as u32;
        s.so_lui += (!xong && than_kc.kc(*p).0 < offset - DUNG_SAI_KC) as u32;
    }
    s
}


/// Một đỉnh: đi bộ từ tam giác `*t` tới tam giác có lăng trụ chứa p (toạ độ trọng tâm ≥ −ε), đẩy ra theo pháp
/// tuyến mặt. Trả (điểm mới, kc tới tam giác sau đẩy, có phải lùi về điểm gần nhất không). Cập nhật `*t`.
pub(crate) fn di_bo(p: Vec3, t: &mut u32, ke: &[[u32; 3]], mat: &[MatTam], dinh: &[Vec3], tam: &[[u32; 3]], offset: f32)
    -> (Vec3, f32, bool) {
    // Vòng tam giác vừa qua (kẹt ở vùng ngoài cạnh lồi = vòng 2, ngoài đỉnh lồi = đi quanh quạt đỉnh).
    let mut da_qua = [u32::MAX; VONG_DA_QUA];
    for buoc in 0..BUOC_DI_TOI_DA {
        let m = &mat[*t as usize];
        if m.n == Vec3::ZERO {
            break;
        }
        let e = p - m.a;
        let (v, w) = (e.dot(m.g1), e.dot(m.g2));
        let u = 1.0 - v - w;
        // Thành phần nhỏ nhất → cạnh đối diện: đỉnh 0 ↔ cạnh 1, đỉnh 1 ↔ cạnh 2, đỉnh 2 ↔ cạnh 0.
        let (k, nho) = if u <= v && u <= w { (0, u) } else if v <= w { (1, v) } else { (2, w) };
        if nho >= -EPS_BARY {
            let d = e.dot(m.n);
            return if d < offset { (p + (offset - d) * m.n, offset, false) } else { (p, d, false) };
        }
        let sau = ke[*t as usize][(k + 1) % 3];
        if sau == u32::MAX || da_qua.contains(&sau) {
            break;
        }
        da_qua[buoc % VONG_DA_QUA] = *t;
        *t = sau;
    }
    let [a, b, c] = tam[*t as usize].map(|i| dinh[i as usize]);
    let n = mat[*t as usize].n;
    let q = diem_gan_tam_giac(p, a, b, c).0;
    let v = p - q;
    let l = v.length();
    let ngoai = v.dot(n) > 0.0;
    let kc = if ngoai { l } else { -l };
    if kc >= offset || n == Vec3::ZERO {
        return (p, kc, true);
    }
    let huong = if ngoai && l > 1e-12 { v / l } else { n };
    (q + offset * huong, offset, true)
}
