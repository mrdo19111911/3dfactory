//! Giữ thể tích khi uốn (vòng 2): hai hệ số bán kính k = (phía con, phía thân) ∈ [−1, 1]², mỗi cái chia đôi luân phiên
//! (3 vòng): k_con để V vùng của ô = V LBS (luật "không làm xấu" xét V ô), k_than để thể tích kín TOÀN THÂN = của
//! LBS (ngưỡng chung |V thân − 1|); nếu k_con chạm biên mà V vùng chưa khớp thì V vùng ưu tiên: chỉnh lại k_than. Thay đổi thể tích toàn thân tính đúng trên các tam giác thân chạm đỉnh dời
//! (định lý phân kỳ, gốc cố định ⇒ chỉ tam giác đổi mới góp). Không vượt bán kính nghỉ, không lõm thêm (xem `uon`).

use super::{uon, CauHinhNep, KhopNep};
use crate::kieu::{NhanVat, Vec3};

/// Tập tam giác đo: vùng V của ô, thân chính (bỏ mắt/răng), và phía của mỗi đỉnh (true = con).
pub struct Vung<'a> {
    pub tv: &'a [[u32; 3]],
    pub than: &'a [[u32; 3]],
    pub phia: &'a [bool],
    /// Đỉnh được uốn (liên thông với khớp).
    pub lien: &'a [bool],
}

/// Lõm sẵn có (m, ≥ 0) của LBS quanh khớp: max(r0 − |x − c1|) trên đỉnh cùng bên trong bán kính mỏm của thước.
fn lom_lbs(nv: &NhanVat, kh: &KhopNep, x: &[Vec3]) -> f32 {
    let s = xuong_do_da::cong::ban_kinh_vung::ti_le_co(&nv.dinh);
    let rm = xuong_do_da::cong::ban_kinh_vung::ban_kinh(&nv.khung, kh.xuong, s).1;
    let c1 = kh.m_cha.transform_point3(kh.c0);
    let b = if kh.c0.x.abs() > 1e-3 { kh.c0.x.signum() } else { 0.0 };
    nv.dinh.iter().zip(x).filter(|(p, _)| p.distance(kh.c0) < rm && (b == 0.0 || p.x * b > 0.0)).map(|(p, q)| p.distance(kh.c0) - q.distance(c1)).fold(0.0, f32::max)
}

/// 6 × thể tích có dấu (gốc 0) của các tam giác, f64.
fn the_tich6(y: &[Vec3], tam: &[[u32; 3]]) -> f64 {
    tam.iter().map(|t| {
        let [a, b, c] = t.map(|i| y[i as usize].as_dvec3());
        a.dot(b.cross(c))
    }).sum()
}

/// Chia đôi 14 lần trên [−1, 1] cho f tăng theo k; không với tới → đầu mút gần nhất.
fn chia_doi(mut f: impl FnMut(f32) -> f64) -> f32 {
    if f(-1.0) >= 0.0 {
        return -1.0;
    }
    if f(1.0) <= 0.0 {
        return 1.0;
    }
    let (mut a, mut b) = (-1.0f32, 1.0f32);
    for _ in 0..14 {
        let m = 0.5 * (a + b);
        if f(m) < 0.0 { a = m } else { b = m }
    }
    0.5 * (a + b)
}

/// Chọn k = (k_con, k_than) và trả (k, các đỉnh dời (đỉnh, vị trí, λ)). `nen` = `x` + độ dời các khớp KHÁC của tư
/// thế (V vùng đo trên nền đó, đích vẫn là V vùng của `x`; V thân: khớp này không đổi so với nền).
pub fn chon_k(nv: &NhanVat, kh: &KhopNep, rm: (f32, f32), ch: &CauHinhNep, (x, nen): (&[Vec3], &[Vec3]), vg: &Vung) -> ((f32, f32), Vec<(u32, Vec3, f32)>) {
    let lom = lom_lbs(nv, kh, x);
    let d0 = uon(nv, kh, rm, ch, x, ((0.0, 0.0), lom), vg.phia, Some(vg.lien));
    let mut doi = vec![false; x.len()];
    d0.iter().for_each(|&(v, _, _)| doi[v as usize] = true);
    let cham: Vec<[u32; 3]> = vg.than.iter().filter(|t| t.iter().any(|&v| doi[v as usize])).copied().collect();
    let (seg_x, than_x) = (xuong_do_da::the_tich::the_tich_kin(x, vg.tv), the_tich6(nen, &cham));
    let mut y = nen.to_vec();
    // (lệch V vùng, lệch 6·V thân) khi uốn với k
    let mut lech = |k: (f32, f32)| {
        let d = uon(nv, kh, rm, ch, x, (k, lom), vg.phia, Some(vg.lien));
        d.iter().for_each(|&(v, p, _)| y[v as usize] = p);
        let f = (xuong_do_da::the_tich::the_tich_kin(&y, vg.tv) - seg_x, the_tich6(&y, &cham) - than_x);
        d.iter().for_each(|&(v, _, _)| y[v as usize] = nen[v as usize]);
        f
    };
    // dấu thể tích kín (lưới hướng ra ngoài → dương); lưới ngược chiều thì đảo để f tăng theo k
    let dau = if the_tich6(x, vg.than) >= 0.0 { 1.0 } else { -1.0 };
    let mut k = (0.0f32, 0.0f32);
    for _ in 0..3 {
        k.1 = chia_doi(|kb| dau * lech((k.0, kb)).1);
        if !vg.tv.is_empty() {
            k.0 = chia_doi(|kc| lech((kc, k.1)).0);
        }
    }
    // V vùng của ô được ƯU TIÊN (luật "không làm xấu" xét chặt V ô): k_con chạm biên mà V vùng chưa khớp → chỉnh
    // tiếp k_than (đỉnh thân trong vùng cũng góp V vùng), chấp nhận V thân lệch khỏi LBS.
    if !vg.tv.is_empty() && k.0.abs() >= 1.0 && lech(k).0 * (k.0 as f64) < 0.0 {
        k.1 = chia_doi(|kb| lech((k.0, kb)).0);
    }
    (k, uon(nv, kh, rm, ch, x, (k, lom), vg.phia, Some(vg.lien)))
}
