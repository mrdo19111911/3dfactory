//! Tư thế cho phép thử thật: bộ 6 tư thế DA-3.13 (`bo_6_toc`), nội suy mượt từ nghỉ, thân LBS và ma trận da.
//! `nv` = thân A thật (`chung_vua::nap_than_a`).

use xuong_do_da::tu_the_chuan::bo_6_toc;
use xuong_kieu::dong_hoc::{ma_tran_da, nghi_cuc_bo, the_gioi};
use xuong_kieu::kieu::{Mat4, NhanVat, TuThe};
use xuong_kieu::lbs::lbs;
use xuong_kieu::trs::Trs;
use xuong_vai::kieu::Vec3;

/// Tư thế nghỉ của `nv`.
pub fn nghi(nv: &NhanVat) -> TuThe {
    TuThe { cuc_bo: nghi_cuc_bo(&nv.khung), hinh: vec![0.0; nv.hinh.len()] }
}

/// 6 tư thế (tên, tư thế). Lỗi dựng → panic kèm lý do.
pub fn sau_tu_the(nv: &NhanVat) -> Vec<(String, TuThe)> {
    let v = bo_6_toc(nv).expect("bộ 6 tư thế");
    let nghi = nghi(nv);
    v.into_iter()
        .map(|t| {
            let mut tt = t.tu_the;
            if tt.hinh.len() != nghi.hinh.len() {
                tt.hinh = nghi.hinh.clone();
            }
            (t.ten, tt)
        })
        .collect()
}

/// Nội suy (slerp xoay, lerp dời/tỉ lệ) a → b theo `s` ∈ [0, 1].
pub fn noi(a: &TuThe, b: &TuThe, s: f32) -> TuThe {
    let cuc_bo = a.cuc_bo.iter().zip(&b.cuc_bo).map(|(x, y)| Trs { t: x.t.lerp(y.t, s), r: x.r.slerp(y.r, s), s: x.s.lerp(y.s, s) }).collect();
    TuThe { cuc_bo, hinh: b.hinh.clone() }
}

/// Tư thế ở khung f/n của chuyển mượt (smoothstep) từ `a` tới `b`.
pub fn khung_chuyen(a: &TuThe, b: &TuThe, f: usize, n: usize) -> TuThe {
    let s = (f as f32 / n.max(1) as f32).clamp(0.0, 1.0);
    noi(a, b, s * s * (3.0 - 2.0 * s))
}

/// Thân LBS và ma trận da ở tư thế `tt`.
pub fn than_va_ma_tran(nv: &NhanVat, tt: &TuThe, than: &mut Vec<Vec3>, mt: &mut Vec<Mat4>) {
    lbs(nv, tt, than);
    let mut tg = Vec::new();
    the_gioi(&nv.khung, tt, &mut tg);
    ma_tran_da(&nv.khung, &tg, mt);
}
