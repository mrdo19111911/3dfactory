//! Đổi qua lại ChuyenDong (độ lệch so với nghỉ) ↔ HoatAnh (tuyệt đối kiểu glTF) và lấy mẫu theo giây.

use crate::chuyen_dong::{ChuyenDong, HoatAnh, KenhXuong, TuThe};
use crate::dong_hoc::nghi_cuc_bo;
use crate::luoi::NhanVat;
use crate::toan::slerp_ngan;
use crate::trs::Trs;
use std::collections::BTreeMap;

/// ChuyenDong → HoatAnh: mỗi xương một kênh đủ t, r (s = None vì nghỉ không co giãn); kênh hinh theo tên
/// khớp `nv.hinh` (tên không có trong nhân vật bị bỏ).
pub fn sang_hoat_anh(nv: &NhanVat, cd: &ChuyenDong) -> HoatAnh {
    let nghi = nghi_cuc_bo(&nv.khung);
    let b_max = nghi.len().min(cd.so_xuong);
    let kenh = (0..b_max)
        .map(|b| {
            let n = &nghi[b];
            let o = |f| cd.o(f, b);
            KenhXuong {
                xuong: b,
                t: Some((0..cd.so_khung).map(|f| n.t + cd.tinh_tien[o(f)]).collect()),
                r: Some((0..cd.so_khung).map(|f| (n.r * cd.xoay[o(f)]).normalize()).collect()),
                s: None,
            }
        })
        .collect();
    let hinh = cd.hinh.iter().filter_map(|(ten, v)| nv.vi_tri_hinh(ten).map(|i| (i, v.clone()))).collect();
    HoatAnh { ten: cd.ten.clone(), fps: cd.fps, so_khung: cd.so_khung, kenh, hinh }
}

/// HoatAnh → ChuyenDong: `xoay[f,b] = nghi[b].r⁻¹ ∘ r`, `tinh_tien = t − nghi[b].t` (kênh thiếu = nghỉ);
/// co giãn bị bỏ (ghi cảnh báo vào `meta["canh_bao"]` nếu khác 1). lap = true.
pub fn tu_hoat_anh(nv: &NhanVat, ha: &HoatAnh) -> ChuyenDong {
    let nghi = nghi_cuc_bo(&nv.khung);
    let mut cd = ChuyenDong::nghi(&nv.khung, ha.so_khung, ha.fps, &ha.ten);
    let mut co_gian = Vec::new();
    for k in ha.kenh.iter().filter(|k| k.xuong < nghi.len()) {
        let (b, n) = (k.xuong, &nghi[k.xuong]);
        for f in 0..ha.so_khung {
            let o = cd.o(f, b);
            if let Some(t) = k.t.as_ref().and_then(|v| v.get(f)) {
                cd.tinh_tien[o] = *t - n.t;
            }
            if let Some(r) = k.r.as_ref().and_then(|v| v.get(f)) {
                cd.xoay[o] = (n.r.inverse() * *r).normalize();
            }
        }
        let lech = k.s.iter().flatten().any(|s| (*s - glam::Vec3::ONE).abs().max_element() > 1e-6);
        if lech {
            co_gian.push(nv.khung.xuong[b].ten.clone());
        }
    }
    cd.hinh = ha.hinh.iter().filter(|(i, _)| *i < nv.hinh.len()).map(|(i, v)| (nv.hinh[*i].ten.clone(), v.clone())).collect();
    if !co_gian.is_empty() {
        // Giá trị meta là JSON: một chuỗi JSON (thoát `\` và `"`).
        let s = format!("co giãn khác 1 bị bỏ ở xương: {}", co_gian.join(", "));
        let s = s.replace('\\', "\\\\").replace('"', "\\\"");
        cd.meta = BTreeMap::from([("canh_bao".to_string(), format!("\"{s}\""))]);
    }
    cd.lap = true;
    cd
}

/// Tư thế ở thời điểm `giay` (lặp kín: giây được lấy modulo dai_giay; giữa khung F−1 và 0 nội suy về 0):
/// t, s nội suy tuyến tính, r slerp đường ngắn, hinh tuyến tính. Tại giay = k/fps trả đúng khung k.
/// Mỗi lần gọi tính lại `nghi_cuc_bo` (cấp phát); phát theo khung thì dùng `lay_mau_nghi`.
pub fn lay_mau(nv: &NhanVat, ha: &HoatAnh, giay: f32, ra: &mut TuThe) {
    lay_mau_nghi(&nghi_cuc_bo(&nv.khung), nv.hinh.len(), ha, giay, ra);
}

/// Như `lay_mau` nhưng nhận TRS nghỉ tính sẵn `nghi` (= `nghi_cuc_bo(&nv.khung)`, tính một lần) và số nút
/// gạt `so_hinh` (= `nv.hinh.len()`): không cấp phát khi `ra` đã đủ dung lượng. Kết quả trùng `lay_mau`.
pub fn lay_mau_nghi(nghi: &[Trs], so_hinh: usize, ha: &HoatAnh, giay: f32, ra: &mut TuThe) {
    ra.cuc_bo.clear();
    ra.cuc_bo.extend_from_slice(nghi);
    ra.hinh.clear();
    ra.hinh.resize(so_hinh, 0.0);
    let n = ha.so_khung;
    if n == 0 || ha.fps <= 0.0 || !giay.is_finite() {
        return;
    }
    let (k0, k1, a) = vi_tri_khung(giay, ha.fps, n);
    let (so_xuong, so_hinh) = (ra.cuc_bo.len(), ra.hinh.len());
    for k in ha.kenh.iter().filter(|k| k.xuong < so_xuong) {
        let o: &mut Trs = &mut ra.cuc_bo[k.xuong];
        if let Some(v) = &k.t {
            o.t = v[k0].lerp(v[k1], a);
        }
        if let Some(v) = &k.r {
            o.r = slerp_ngan(v[k0], v[k1], a);
        }
        if let Some(v) = &k.s {
            o.s = v[k0].lerp(v[k1], a);
        }
    }
    for (i, v) in ha.hinh.iter().filter(|(i, _)| *i < so_hinh) {
        ra.hinh[*i] = v[k0] + (v[k1] - v[k0]) * a;
    }
}

/// (khung trước, khung sau, tỉ lệ) của thời điểm `giay`, lặp kín. Sát một khung (≤ 1e-4 khung) thì
/// bắt đúng khung đó để `k/fps` cho lại khung k dù phép chia f32 lệch một chút.
fn vi_tri_khung(giay: f32, fps: f32, n: usize) -> (usize, usize, f32) {
    let u = (giay as f64 * fps as f64).rem_euclid(n as f64);
    let gan = u.round();
    if (u - gan).abs() <= 1e-4 {
        let k = gan as usize % n;
        return (k, k, 0.0);
    }
    let k0 = (u.floor() as usize).min(n - 1);
    (k0, (k0 + 1) % n, (u - k0 as f64) as f32)
}

#[cfg(test)]
#[path = "doi_hoat_thu.rs"]
mod thu;
