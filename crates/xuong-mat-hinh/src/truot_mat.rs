//! Trượt trên mặt cong (MAT-2.3): đỉnh đi quãng `w · bien_do` theo hướng `huong` chiếu lên mặt tiếp xúc,
//! từng bước nhỏ (¼ cạnh trung bình), sau mỗi bước chiếu về lưới gốc — nên đỉnh luôn nằm trên mặt da và
//! quãng đi (đo dọc mặt) đúng bằng biên độ. Khác `truot::truot` (chỉ dời trong mặt phẳng tiếp xúc, rời mặt).

use crate::be_mat::{BeMat, DiemMat};
use crate::kieu::{MatNa, Vec3};

/// Bước trượt so với cạnh trung bình.
const TY_LE_BUOC: f32 = 0.25;
/// Số bước tối đa cho một đỉnh (chặn vòng lặp khi chạm biên lưới).
const SO_BUOC_TOI_DA: usize = 4096;

/// `out[i] += (vị trí sau trượt − be.dinh[i])` cho đỉnh trong mặt nạ; ngoài mặt nạ không đụng.
/// `bien_do` mét (âm = ngược hướng). Đỉnh lẻ hoặc chỉ số ngoài phạm vi bị bỏ qua. `huong` không hữu hạn:
/// không làm gì; quãng `w · bien_do` NaN/∞ hoặc delta ra không hữu hạn (đỉnh lưới NaN): bỏ qua đỉnh đó.
pub fn truot_tren_mat(be: &BeMat, mat_na: &MatNa, huong: Vec3, bien_do: f32, out: &mut [Vec3]) {
    if !huong.is_finite() {
        return;
    }
    let (huong, bien_do) = if bien_do < 0.0 { (-huong, -bien_do) } else { (huong, bien_do) };
    for (&i, &w) in mat_na.chi_so.iter().zip(&mat_na.trong_so) {
        let i = i as usize;
        let s = w * bien_do;
        if i >= be.dinh.len() || i >= out.len() || !s.is_finite() || s <= 0.0 {
            continue;
        }
        if let Some(q) = be.diem_dinh(i) {
            let d = truot_diem(be, q, huong, s).p - be.dinh[i];
            if d.is_finite() {
                out[i] += d;
            }
        }
    }
}

/// Trượt một điểm trên mặt quãng `s` (đo dọc các bước chiếu); dừng sớm nếu chạm biên lưới.
pub fn truot_diem(be: &BeMat, mut q: DiemMat, huong: Vec3, s: f32) -> DiemMat {
    let buoc = (be.canh_tb * TY_LE_BUOC).max(1e-7);
    let mut con = s;
    for _ in 0..SO_BUOC_TOI_DA {
        if con <= s * 1e-5 {
            break;
        }
        let n = be.phap_tai(&q);
        let Some(t) = (huong - n * huong.dot(n)).try_normalize() else { break };
        let h = con.min(buoc);
        let Some(moi) = be.chieu(q.p + t * h, q.tam) else { break };
        let di = moi.p.distance(q.p);
        if di < h * 1e-3 {
            break;
        }
        con -= di;
        q = moi;
    }
    q
}

#[cfg(test)]
#[path = "truot_mat_thu.rs"]
mod thu;
