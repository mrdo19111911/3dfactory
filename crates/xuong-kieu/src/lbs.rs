//! Gắn da tuyến tính (LBS) THAM CHIẾU — đơn giản, đúng, đơn luồng. Bản Rust của `dong_hoc.lbs` Python.
//! Đường nhanh (đa luồng/GPU) ở miền XEM/DA phải so với hàm này (≤ 1e-5 m).

use crate::chuyen_dong::TuThe;
use crate::da::Da;
use crate::dong_hoc;
use crate::luoi::NhanVat;
use glam::{Mat4, Vec3};
use std::cell::RefCell;

/// Bộ nhớ tạm của `lbs_vao` do NGƯỜI GỌI giữ (dùng lại giữa các khung để không cấp phát). Sau mỗi lần
/// gọi, các trường chứa kết quả trung gian của tư thế vừa tính (đọc được, ví dụ để vẽ xương).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoNhoLbs {
    /// Ma trận xương → thế giới (`dong_hoc::the_gioi`).
    pub the_gioi: Vec<Mat4>,
    /// Ma trận da (`dong_hoc::ma_tran_da`).
    pub ma_tran_da: Vec<Mat4>,
    /// Lưới nghỉ đã cộng nút gạt (`cong_hinh`).
    pub dinh: Vec<Vec3>,
}

thread_local! {
    static TAM: RefCell<BoNhoLbs> = RefCell::new(BoNhoLbs::default());
}

/// Lưới nghỉ cộng nút gạt: `ra = nv.dinh + Σ gia_tri[h] · nv.hinh[h]` (thưa). Nút gạt cộng TRƯỚC khi gắn da.
/// `gia_tri.len()` có thể ngắn hơn `nv.hinh.len()` (phần thiếu = 0).
pub fn cong_hinh(nv: &NhanVat, gia_tri: &[f32], ra: &mut Vec<Vec3>) {
    ra.clear();
    ra.extend_from_slice(&nv.dinh);
    for (h, &g) in nv.hinh.iter().zip(gia_tri) {
        if g == 0.0 {
            continue;
        }
        for (&i, &d) in h.chi_so.iter().zip(&h.delta) {
            ra[i as usize] += g * d;
        }
    }
}

/// LBS mức thấp: `ra[i] = Σ_j w_ij · (M[x_ij] · dinh[i])` theo `da` (CSR). Đỉnh có hàng da rỗng giữ nguyên.
/// `ma_tran_da` = kết quả `dong_hoc::ma_tran_da`. Không cấp phát ngoài `ra`.
pub fn lbs_dinh(dinh: &[Vec3], da: &Da, ma_tran_da: &[Mat4], ra: &mut Vec<Vec3>) {
    ra.clear();
    ra.extend(dinh.iter().enumerate().map(|(i, &x)| {
        let (xs, ws) = da.hang(i);
        if xs.is_empty() {
            return x;
        }
        let mut s = Vec3::ZERO;
        for (&b, &w) in xs.iter().zip(ws) {
            s += w * ma_tran_da[b as usize].transform_point3(x);
        }
        s
    }));
}

/// Lưới của nhân vật ở tư thế `tt`: cong_hinh(tt.hinh) → the_gioi → ma_tran_da → lbs_dinh.
/// `nv.da == None` → lưới chỉ cộng nút gạt. Bộ nhớ tạm giữ theo luồng (thread-local); muốn tự giữ bộ nhớ
/// (và đọc lại ma trận thế giới) thì dùng `lbs_vao`.
pub fn lbs(nv: &NhanVat, tt: &TuThe, ra: &mut Vec<Vec3>) {
    if nv.da.is_none() {
        cong_hinh(nv, &tt.hinh, ra);
        return;
    }
    TAM.with(|o| lbs_vao(nv, tt, &mut o.borrow_mut(), ra));
}

/// Như `lbs` nhưng dùng bộ nhớ tạm `tam` của người gọi (không thread-local, không cấp phát khi `tam`, `ra`
/// đã đủ dung lượng). Kết quả trùng tuyệt đối `lbs`. `nv.da == None` → `ra` = lưới cộng nút gạt, `tam`
/// giữ nguyên.
pub fn lbs_vao(nv: &NhanVat, tt: &TuThe, tam: &mut BoNhoLbs, ra: &mut Vec<Vec3>) {
    let Some(da) = &nv.da else {
        cong_hinh(nv, &tt.hinh, ra);
        return;
    };
    let BoNhoLbs { the_gioi, ma_tran_da, dinh } = tam;
    cong_hinh(nv, &tt.hinh, dinh);
    dong_hoc::the_gioi(&nv.khung, tt, the_gioi);
    dong_hoc::ma_tran_da(&nv.khung, the_gioi, ma_tran_da);
    lbs_dinh(dinh, da, ma_tran_da, ra);
}

/// Pháp tuyến đỉnh = chuẩn hoá Σ (tích có hướng cạnh) của các tam giác kề (trọng số theo diện tích).
/// Đỉnh không thuộc tam giác nào → (0, 1, 0).
pub fn phap_tuyen(dinh: &[Vec3], tam: &[[u32; 3]], ra: &mut Vec<Vec3>) {
    ra.clear();
    ra.resize(dinh.len(), Vec3::ZERO);
    for t in tam {
        let [a, b, c] = t.map(|i| i as usize);
        let n = (dinh[b] - dinh[a]).cross(dinh[c] - dinh[a]);
        ra[a] += n;
        ra[b] += n;
        ra[c] += n;
    }
    for n in ra.iter_mut() {
        *n = n.normalize_or(Vec3::Y);
    }
}

#[cfg(test)]
#[path = "lbs_thu.rs"]
mod thu;
