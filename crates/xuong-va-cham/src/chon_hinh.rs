//! Chọn hình cho một xương (TOC-1.5): ứng viên viên nang/cầu nối các bóng đại diện, bán kính bị CHẶN bởi
//! độ sâu trong thân + `loi_toi_da` (nên mặt hình không lồi ra ngoài da quá `loi_toi_da`), rồi phủ tham lam
//! các đỉnh của xương (đỉnh "được bao" khi kc tới mặt hình ≤ `dung_sai_bao`), cuối cùng co bán kính mỗi hình
//! về vừa đủ các đỉnh nó phụ trách.
//!
//! Chứng minh chặn lồi: với x trên đoạn trục, sâu(x) ≥ m − h/2 (m = min cận dưới độ sâu tại các mẫu cách
//! nhau ≤ h, cận dưới 1-Lipschitz). Điểm mặt p = x + R·u có kc(p) ≤ kc(x) + R ≤ −(m − h/2) + R. Lấy
//! R ≤ m − h/2 + loi_toi_da ⇒ kc(p) ≤ loi_toi_da.

use crate::bong_trong::{sau_duoi, Bong};
use crate::kieu::Vec3;

/// Một hình ứng viên (hệ thế giới): đoạn trục a–b (a = b → cầu), bán kính r.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct UngVien {
    pub a: Vec3,
    pub b: Vec3,
    pub r: f32,
}

/// Tham số chọn (lấy từ `ThamSoLuoi`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ThamSoChon {
    pub loi_toi_da: f32,
    pub dung_sai_bao: f32,
    pub muc_bao: f32,
    pub so_hinh_toi_da: usize,
    pub buoc_mau: f32,
}

/// Khoảng cách từ `p` tới đoạn a–b.
#[inline]
pub(crate) fn kc_doan(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ab = b - a;
    let l2 = ab.length_squared();
    let t = if l2 > 0.0 { ((p - a).dot(ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
    (p - (a + ab * t)).length()
}

/// Bán kính lớn nhất cho phép của đoạn a–b: min cận dưới độ sâu tại các mẫu − h/2 + `loi_toi_da`.
/// Chỉ dùng bóng có thể chạm đoạn (kc tâm → đoạn < r); dừng sớm khi đã dưới `r_min` (trả None).
fn ban_kinh_doan(a: Vec3, b: Vec3, bong: &[Bong], ts: &ThamSoChon, r_min: f32) -> Option<f32> {
    let gan: Vec<Bong> = bong.iter().copied().filter(|q| kc_doan(q.tam, a, b) < q.r).collect();
    let l = (b - a).length();
    let so = (l / ts.buoc_mau).ceil().max(0.0) as usize;
    let h = if so > 0 { l / so as f32 } else { 0.0 };
    let mut m = f32::INFINITY;
    for i in 0..=so {
        let t = if so > 0 { i as f32 / so as f32 } else { 0.0 };
        m = m.min(sau_duoi(&gan, a.lerp(b, t)));
        if !(m - 0.5 * h + ts.loi_toi_da >= r_min) {
            return None;
        }
    }
    Some(m - 0.5 * h + ts.loi_toi_da)
}

/// Mọi ứng viên: cầu tại mỗi đại diện và viên nang nối từng cặp đại diện (thứ tự cố định j ≤ k).
pub(crate) fn ung_vien(dd: &[Bong], bong: &[Bong], ts: &ThamSoChon) -> Vec<UngVien> {
    let mut ra = Vec::with_capacity(dd.len() * (dd.len() + 1) / 2);
    for j in 0..dd.len() {
        for k in j..dd.len() {
            let (a, b) = (dd[j].tam, dd[k].tam);
            // Viên nang mảnh hơn nửa bóng nhỏ của hai đầu thì không đáng giữ.
            let r_min = (0.5 * dd[j].r.min(dd[k].r)).max(0.004);
            if let Some(r) = ban_kinh_doan(a, b, bong, ts, r_min) {
                ra.push(UngVien { a, b, r });
            }
        }
    }
    ra
}

/// Tập bit các đỉnh `diem` mà ứng viên bao.
fn bit_bao(u: &UngVien, diem: &[Vec3], dung_sai: f32) -> Vec<u64> {
    let mut bit = vec![0u64; diem.len().div_ceil(64)];
    for (i, &p) in diem.iter().enumerate() {
        if kc_doan(p, u.a, u.b) - u.r <= dung_sai {
            bit[i / 64] |= 1 << (i % 64);
        }
    }
    bit
}

/// Phủ tham lam rồi co bán kính. `kiem(u)` = hình đạt kiểm hậu nghiệm (lồi thật ≤ trần); ứng viên trượt bị
/// loại và chọn lại. Trả các hình đã chọn theo thứ tự chọn (rỗng khi không ứng viên nào bao/đạt).
pub(crate) fn chon(uv: &[UngVien], diem: &[Vec3], ts: &ThamSoChon, kiem: &mut dyn FnMut(&UngVien) -> bool) -> Vec<UngVien> {
    let mut bits: Vec<Vec<u64>> = uv.iter().map(|u| bit_bao(u, diem, ts.dung_sai_bao)).collect();
    let mut phu = vec![0u64; diem.len().div_ceil(64)];
    let (mut da_phu, mut chon) = (0usize, Vec::<usize>::new());
    let can = (ts.muc_bao * diem.len() as f32).ceil() as usize;
    let loi_it_nhat = ((diem.len() as f32 * 0.003).ceil() as usize).max(1);
    while chon.len() < ts.so_hinh_toi_da && da_phu < can {
        let them = |b: &Vec<u64>| b.iter().zip(&phu).map(|(x, p)| (x & !p).count_ones() as usize).sum::<usize>();
        // Lợi lớn nhất; hoà → ứng viên đứng trước (xác định).
        let tot = bits.iter().enumerate().map(|(i, b)| (them(b), i)).fold((0, usize::MAX), |t, x| if x.0 > t.0 { x } else { t });
        if tot.0 < loi_it_nhat {
            break;
        }
        if !kiem(&uv[tot.1]) {
            bits[tot.1].clear();
            continue;
        }
        for (p, x) in phu.iter_mut().zip(&bits[tot.1]) {
            *p |= x;
        }
        da_phu += tot.0;
        chon.push(tot.1);
    }
    let goc: Vec<UngVien> = chon.iter().map(|&i| uv[i]).collect();
    let r_moi = ban_kinh_vua(&goc, diem, ts.dung_sai_bao);
    goc.into_iter()
        .zip(r_moi)
        .filter_map(|(u, r)| {
            let co = UngVien { r: r?, ..u };
            Some(if co.r < u.r && !kiem(&co) { u } else { co })
        })
        .collect()
}

/// Mỗi đỉnh được bao giao cho hình có (kc − r) nhỏ nhất; bán kính vừa của hình = min(r, kc lớn nhất của đỉnh
/// nó phụ trách) — mọi đỉnh vẫn được bao, hình gọn hơn. Hình không phụ trách đỉnh nào → None (bị bỏ).
fn ban_kinh_vua(hinh: &[UngVien], diem: &[Vec3], dung_sai: f32) -> Vec<Option<f32>> {
    let mut xa = vec![f32::NEG_INFINITY; hinh.len()];
    for &p in diem {
        let mut tot: Option<(f32, usize, f32)> = None;
        for (k, h) in hinh.iter().enumerate() {
            let d = kc_doan(p, h.a, h.b);
            if d - h.r <= dung_sai && tot.is_none_or(|t| d - h.r < t.0) {
                tot = Some((d - h.r, k, d));
            }
        }
        if let Some((_, k, d)) = tot {
            xa[k] = xa[k].max(d);
        }
    }
    hinh.iter().zip(xa).map(|(h, x)| x.is_finite().then(|| h.r.min(x))).collect()
}