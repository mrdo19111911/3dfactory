//! Cặp khép tự tìm từ chính hình đích ở mặt gốc (MAT-6.2). Hai đỉnh được chọn (da) "khép vào nhau" trong hình đích
//! khi khoảng cách sau hình < `ty_le_gan` × khoảng cách lúc nghỉ (lại gần nhau nhiều lần — láng giềng đi cùng nhau
//! không bao giờ đạt) và ≤ `ty_le_gan` × |delta| lớn nhất của hình (bán kính tìm, tỉ lệ theo chính hình). Đỉnh đi
//! NHIỀU hơn là bờ "trên" (mí trên khi chớp); mỗi đỉnh trên lấy một bạn gần nhất. Mí L3 của Antonia khép "chồng"
//! (bờ trên che trước bờ dưới, cách nhau 0,1–1,2 mm) chứ không chạm đỉnh–đỉnh, nên cặp ghi độ lệch trong hình đích
//! thay vì một khe chung. Luật chỉ dựa hình học của hình đích — không tên, không chỉ số: hình không khép gì
//! (eyeWide, brow…) cho tập cặp rỗng. Tìm láng giềng bằng lưới băm trên vị trí sau hình: O(n) trung bình.

use crate::kieu::{CapLech, Hinh, KhungDinh, LoiMat, Vec3};
use std::collections::HashMap;

/// Hai đỉnh phải lại gần nhau ≥ 1/0,15 ≈ 6,7 lần (so với lúc nghỉ) mới coi là khép vào nhau.
pub const TY_LE_GAN: f32 = 0.15;
/// Chỉ xét bờ "trên" trong vùng đích: |delta| ≥ tỉ lệ này × |delta| lớn nhất (như MAT-6.1).
const TY_LE_DICH: f32 = 0.02;

type O = (i64, i64, i64);

fn o(p: Vec3, c: f32) -> O {
    ((p.x / c).floor() as i64, (p.y / c).floor() as i64, (p.z / c).floor() as i64)
}

/// Cặp khép của hình `dich` (thưa, trên `nen`, khung đỉnh `khung` của `nen`) giữa các đỉnh `chon`.
/// Thứ tự cặp: tăng theo chỉ số đỉnh trên (tất định). Lỗi: độ dài lệch, chỉ số ngoài lưới, `ty_le_gan` ∉ (0, 1).
pub fn cap_khep_tu_hinh(nen: &[Vec3], dich: &Hinh, chon: &[bool], khung: &[KhungDinh], ty_le_gan: f32) -> Result<CapLech, LoiMat> {
    let n = nen.len();
    if chon.len() != n || khung.len() != n || dich.delta.len() != dich.chi_so.len() {
        return Err(LoiMat::KichThuoc { vat: "chon / khung / dich.delta".into(), can: n, co: chon.len().min(khung.len()) });
    }
    if !(ty_le_gan > 0.0 && ty_le_gan < 1.0) {
        return Err(LoiMat::Khac(format!("ty_le_gan phải trong (0, 1), có {ty_le_gan}")));
    }
    let mut d = vec![Vec3::ZERO; n];
    for (&i, v) in dich.chi_so.iter().zip(&dich.delta) {
        *d.get_mut(i as usize).ok_or(LoiMat::KichThuoc { vat: "dich.chi_so".into(), can: n, co: i as usize + 1 })? = *v;
    }
    let lon = d.iter().zip(chon).filter(|(_, &c)| c).map(|(v, _)| v.length()).fold(0.0f32, f32::max);
    let r = ty_le_gan * lon;
    let mut cap = CapLech::default();
    if !(r > 0.0 && r.is_finite()) {
        return Ok(cap);
    }
    let q: Vec<Vec3> = nen.iter().zip(&d).map(|(p, v)| *p + *v).collect();
    let mut luoi: HashMap<O, Vec<u32>> = HashMap::new();
    for i in (0..n).filter(|&i| chon[i]) {
        luoi.entry(o(q[i], r)).or_default().push(i as u32);
    }
    for i in (0..n).filter(|&i| chon[i] && d[i].length() >= TY_LE_DICH * lon) {
        let (oi, li) = (o(q[i], r), d[i].length());
        let mut tot: Option<(f32, u32)> = None;
        for (dx, dy, dz) in (-1..=1).flat_map(|x| (-1..=1).flat_map(move |y| (-1..=1).map(move |z| (x, y, z)))) {
            for &j in luoi.get(&(oi.0 + dx, oi.1 + dy, oi.2 + dz)).into_iter().flatten() {
                let ju = j as usize;
                let lj = d[ju].length();
                if ju == i || lj > li || (lj == li && ju < i) {
                    continue;
                }
                let kc = q[i].distance(q[ju]);
                if kc <= r && kc < ty_le_gan * nen[i].distance(nen[ju]) && tot.is_none_or(|t| (kc, j) < t) {
                    tot = Some((kc, j));
                }
            }
        }
        if let Some((_, j)) = tot {
            cap.tren.push(i as u32);
            cap.duoi.push(j);
            cap.lech_khung.push(khung[j as usize].ra_khung(q[i] - q[j as usize]));
        }
    }
    Ok(cap)
}

#[cfg(test)]
mod thu {
    use super::*;
    use xuong_mat_hinh::gia_dang::{chop_gia, dau_gia_dang, DangThu};
    use xuong_mat_hinh::khung_dinh::khung_dinh;
    use xuong_mat_hinh::kieu::Ke;

    fn ca() -> (Vec<Vec3>, Vec<KhungDinh>, Vec<xuong_mat_hinh::gia_mi::MotMi>) {
        let (goc, tam, mi) = dau_gia_dang(DangThu::Goc);
        let k = khung_dinh(&goc, &tam, &Ke::tu_tam(&tam, goc.len()));
        (goc, k, mi)
    }

    #[test]
    fn tim_lai_cap_bo_mi_gia() {
        let (goc, k, mi) = ca();
        let l3 = chop_gia(&goc, &mi, 0.00005, 0.8);
        let cap = cap_khep_tu_hinh(&goc, &l3, &vec![true; goc.len()], &k, TY_LE_GAN).unwrap();
        let mut dung: Vec<(u32, u32)> = mi.iter().flat_map(|m| m.cap.tren.iter().copied().zip(m.cap.duoi.iter().copied())).collect();
        dung.sort_unstable();
        let tim: Vec<(u32, u32)> = cap.tren.iter().copied().zip(cap.duoi.iter().copied()).collect();
        assert_eq!(tim, dung, "phải tìm đúng các cặp bờ mí giả");
        for (c, (&a, &b)) in cap.lech_khung.iter().zip(cap.tren.iter().zip(&cap.duoi)) {
            let mut p = goc.clone();
            l3.chi_so.iter().zip(&l3.delta).for_each(|(&i, v)| p[i as usize] += *v);
            assert!(k[b as usize].vao_the_gioi(*c).distance(p[a as usize] - p[b as usize]) < 1e-7);
        }
    }

    #[test]
    fn hinh_khong_khep_khong_co_cap_va_bao_loi() {
        let (goc, k, mi) = ca();
        let mo = Hinh { ten: "wide".into(), chi_so: mi[0].tren.clone(), delta: vec![Vec3::new(0.0, 0.002, 0.0); mi[0].tren.len()] };
        let chon = vec![true; goc.len()];
        assert!(cap_khep_tu_hinh(&goc, &mo, &chon, &k, TY_LE_GAN).unwrap().tren.is_empty());
        assert!(cap_khep_tu_hinh(&goc, &mo, &chon[1..], &k, TY_LE_GAN).is_err());
        assert!(cap_khep_tu_hinh(&goc, &mo, &chon, &k, 0.0).is_err());
        let sai = Hinh { ten: "x".into(), chi_so: vec![goc.len() as u32], delta: vec![Vec3::ZERO] };
        assert!(cap_khep_tu_hinh(&goc, &sai, &chon, &k, TY_LE_GAN).is_err());
        let rong = Hinh { ten: "0".into(), chi_so: vec![], delta: vec![] };
        assert!(cap_khep_tu_hinh(&goc, &rong, &chon, &k, TY_LE_GAN).unwrap().tren.is_empty());
        // Không chọn bờ dưới → không có bạn → không cặp.
        let l3 = chop_gia(&goc, &mi, 0.00005, 0.8);
        let mut chon2 = chon.clone();
        mi.iter().flat_map(|m| &m.duoi).for_each(|&v| chon2[v as usize] = false);
        assert!(cap_khep_tu_hinh(&goc, &l3, &chon2, &k, TY_LE_GAN).unwrap().tren.is_empty());
    }
}
