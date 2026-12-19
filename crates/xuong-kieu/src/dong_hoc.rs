//! Động học thuận (FK). Bản Rust của `bo_xuong/dong_hoc.py` (nghi_cuc_bo, cuc_bo, the_gioi, ma_tran_da).
//! Mọi hàm có tham số `ra` ghi vào bộ nhớ có sẵn (xoá rồi ghi, giữ dung lượng), không cấp phát mỗi khung.

use crate::chuyen_dong::{ChuyenDong, TuThe};
use crate::khung::BoKhung;
use crate::luoi::NhanVat;
use crate::toan::ma_tran_thanh_q;
use crate::trs::Trs;
use glam::{DMat4, Mat3, Mat4, Vec3};

/// Tư thế nghỉ của mỗi xương so với cha: `nghi_cha⁻¹ · nghi` (gốc: `nghi`), tách thành TRS (s = 1 khi
/// nghỉ không co giãn). Xoay lấy bằng `toan::ma_tran_thanh_q` (w ≥ 0).
pub fn nghi_cuc_bo(k: &BoKhung) -> Vec<Trs> {
    (0..k.so_xuong()).map(|b| nghi_mot(k, b)).collect()
}

/// TRS nghỉ so với cha của một xương. Nghịch đảo và nhân làm ở f64 rồi mới ép f32.
fn nghi_mot(k: &BoKhung, b: usize) -> Trs {
    let x = &k.xuong[b];
    let nghi = x.nghi.as_dmat4();
    let l: DMat4 = match x.cha {
        Some(c) => k.xuong[c].nghi.as_dmat4().inverse() * nghi,
        None => nghi,
    };
    let l = l.as_mat4();
    Trs { t: l.w_axis.truncate(), r: ma_tran_thanh_q(Mat3::from_mat4(l)), s: Vec3::ONE }
}

/// Ghép nghỉ với độ lệch của ChuyenDong (q nhân BÊN PHẢI, hệ xương; chuẩn hoá như `q_thanh_ma_tran` Python).
fn ghep(n: &Trs, q: glam::Quat, t: Vec3) -> Trs {
    Trs { t: n.t + t, r: (n.r * q).normalize(), s: n.s }
}

/// TRS cục bộ TUYỆT ĐỐI của khung `f` (không nút gạt): `r = nghi[b].r ∘ cd.xoay[f,b]`,
/// `t = nghi[b].t + cd.tinh_tien[f,b]`, `s = nghi[b].s`. `nghi` = kết quả `nghi_cuc_bo(k)` tính sẵn.
pub fn cuc_bo_khung(nghi: &[Trs], cd: &ChuyenDong, f: usize, ra: &mut Vec<Trs>) {
    ra.clear();
    let goc = cd.o(f, 0);
    let xoay = &cd.xoay[goc..goc + cd.so_xuong];
    let tt = &cd.tinh_tien[goc..goc + cd.so_xuong];
    ra.extend(nghi.iter().zip(xoay).zip(tt).map(|((n, q), t)| ghep(n, *q, *t)));
}

/// Tư thế của nhân vật ở khung `f`: `cuc_bo_khung` + giá trị nút gạt (kênh `cd.hinh` khớp tên với
/// `nv.hinh`; nút gạt không có kênh = 0, kênh không có nút gạt bị bỏ qua).
pub fn tu_the_khung(nv: &NhanVat, cd: &ChuyenDong, f: usize, ra: &mut TuThe) {
    // Tính nghỉ từng xương tại chỗ (không cấp phát Vec nghỉ tạm mỗi khung).
    ra.cuc_bo.clear();
    for b in 0..nv.khung.so_xuong().min(cd.so_xuong) {
        let o = cd.o(f, b);
        ra.cuc_bo.push(ghep(&nghi_mot(&nv.khung, b), cd.xoay[o], cd.tinh_tien[o]));
    }
    ra.hinh.clear();
    ra.hinh.resize(nv.hinh.len(), 0.0);
    for (ten, gt) in &cd.hinh {
        if let (Some(i), Some(g)) = (nv.vi_tri_hinh(ten), gt.get(f)) {
            ra.hinh[i] = *g;
        }
    }
}

/// Ma trận xương → thế giới của một tư thế: `W[b] = W[cha] · ma_tran(tt.cuc_bo[b])` (gốc: ma_tran cục bộ).
/// Cần `tt.cuc_bo.len() == k.so_xuong()`.
pub fn the_gioi(k: &BoKhung, tt: &TuThe, ra: &mut Vec<Mat4>) {
    ra.clear();
    for (x, c) in k.xuong.iter().zip(&tt.cuc_bo) {
        let l = c.ma_tran();
        let w = match x.cha {
            Some(p) => ra[p] * l,
            None => l,
        };
        ra.push(w);
    }
}

/// Ma trận da: `M[b] = tg[b] · k.nghich_gan_cua(b)` (đưa điểm ở tư thế nghỉ tới tư thế mới).
pub fn ma_tran_da(k: &BoKhung, tg: &[Mat4], ra: &mut Vec<Mat4>) {
    ra.clear();
    match &k.nghich_gan {
        Some(ng) => ra.extend(tg.iter().zip(ng).map(|(w, n)| *w * *n)),
        // Nghịch đảo nghỉ tính ở f64 (chính xác hơn `Mat4::inverse` f32), nhân ở f32.
        None => ra.extend(tg.iter().zip(&k.xuong).map(|(w, x)| *w * x.nghi.as_dmat4().inverse().as_mat4())),
    }
}

/// FK cho cả chuyển động: `ra` = F·B ma trận xương → thế giới, hàng theo khung (ô `cd.o(f, b)`).
/// Bản Rust của `the_gioi(khung, cd)` Python.
pub fn the_gioi_chuyen_dong(k: &BoKhung, cd: &ChuyenDong, ra: &mut Vec<Mat4>) {
    ra.clear();
    let nghi = nghi_cuc_bo(k);
    let mut tt = TuThe::default();
    let mut w = Vec::with_capacity(k.so_xuong());
    for f in 0..cd.so_khung {
        cuc_bo_khung(&nghi, cd, f, &mut tt.cuc_bo);
        the_gioi(k, &tt, &mut w);
        ra.extend_from_slice(&w);
    }
}

#[cfg(test)]
#[path = "dong_hoc_thu.rs"]
mod thu;
