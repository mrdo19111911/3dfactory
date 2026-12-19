//! Đường thô trên bề mặt: chuỗi đỉnh liền cạnh lùi theo trường khoảng cách trắc địa (MAT-2.1, Dijkstra + nới
//! qua mặt), nối lần lượt qua các mốc. Làm mượt và đặt điểm trên da: `duong_muot`; bảng đường: `bang_duong`.

use crate::kieu::{DuongBeMat, DuongMat, Ke, LoiMat, Vec3};
use xuong_mat_hinh::trac_dia::khoang_cach;

/// Giới hạn lan đầu = HE_SO_LAN × dây cung + DU_LAN (dừng sớm); không tới đích thì lan lại toàn lưới.
const HE_SO_LAN: f32 = 4.0;
const DU_LAN: f32 = 0.005;

fn kiem_dinh(ten: &str, n: usize, ds: &[u32]) -> Result<(), LoiMat> {
    match ds.iter().find(|&&d| d as usize >= n) {
        Some(&d) => Err(LoiMat::KichThuoc { vat: format!("{ten}: đỉnh {d}"), can: d as usize + 1, co: n }),
        None => Ok(()),
    }
}

/// Đường ngắn nhất từ `tu` tới `den` (cả hai đầu): lùi từ `den` qua láng giềng có khoảng cách trắc địa nhỏ nhất.
/// Không nối được (khác thành phần liên thông) hoặc trường không giảm → `LoiMat::Khac`.
pub fn duong_ngan_nhat(ten: &str, dinh: &[Vec3], ke: &Ke, tu: u32, den: u32) -> Result<DuongMat, LoiMat> {
    let n = dinh.len().min(ke.so_dinh());
    kiem_dinh(ten, n, &[tu, den])?;
    let gh = HE_SO_LAN * dinh[tu as usize].distance(dinh[den as usize]) + DU_LAN;
    let mut kc = khoang_cach(dinh, ke, &[tu], gh);
    if !kc[den as usize].is_finite() {
        kc = khoang_cach(dinh, ke, &[tu], f32::INFINITY);
    }
    if !kc[den as usize].is_finite() {
        return Err(LoiMat::Khac(format!("{ten}: không nối được đỉnh {tu} → {den}")));
    }
    let (mut ds, mut cur) = (vec![den], den);
    while cur != tu {
        let truoc = ke.hang(cur as usize).iter().copied().min_by(|&a, &b| kc[a as usize].total_cmp(&kc[b as usize]));
        match truoc {
            Some(t) if kc[t as usize] < kc[cur as usize] => cur = t,
            _ => return Err(LoiMat::Khac(format!("{ten}: trường trắc địa không giảm tại đỉnh {cur}"))),
        }
        ds.push(cur);
    }
    ds.reverse();
    Ok(DuongMat { ten: ten.into(), dinh: ds, kin: false })
}

/// Nối các đoạn ngắn nhất qua `moc` theo thứ tự (khép về mốc đầu nếu `kin`). Trả đường + chỉ số trong chuỗi
/// đỉnh của từng mốc (cùng thứ tự `moc`). Cần ≥ 2 mốc (≥ 3 nếu `kin`).
pub fn noi_moc(ten: &str, dinh: &[Vec3], ke: &Ke, moc: &[u32], kin: bool) -> Result<(DuongMat, Vec<usize>), LoiMat> {
    let can = if kin { 3 } else { 2 };
    if moc.len() < can {
        return Err(LoiMat::KichThuoc { vat: format!("{ten}: số mốc"), can, co: moc.len() });
    }
    let mut ds = vec![moc[0]];
    let mut ghim = vec![0];
    let mut cap: Vec<(u32, u32)> = moc.windows(2).map(|w| (w[0], w[1])).collect();
    if kin {
        cap.push((moc[moc.len() - 1], moc[0]));
    }
    for (k, &(a, b)) in cap.iter().enumerate() {
        let p = duong_ngan_nhat(ten, dinh, ke, a, b)?;
        ds.extend_from_slice(&p.dinh[1..]);
        if k + 1 < moc.len() {
            ghim.push(ds.len() - 1);
        }
    }
    if kin {
        ds.pop();
    }
    Ok((DuongMat { ten: ten.into(), dinh: ds, kin }, ghim))
}

/// Độ dài đường đỉnh (mét), tính cả đoạn khép nếu `kin`.
pub fn do_dai(d: &DuongMat, dinh: &[Vec3]) -> f32 {
    let mut s: f32 = d.dinh.windows(2).map(|w| dinh[w[0] as usize].distance(dinh[w[1] as usize])).sum();
    if let (true, Some(&a), Some(&b)) = (d.kin && d.dinh.len() > 2, d.dinh.first(), d.dinh.last()) {
        s += dinh[a as usize].distance(dinh[b as usize]);
    }
    s
}

/// Vị trí các điểm của đường trên da theo lưới `dinh` (lưới gốc hoặc đã đổi dáng, cùng topology). Lưới ngắn
/// hơn chỉ số khớp → `LoiMat::Kieu` (không panic).
pub fn vi_tri_be_mat(d: &DuongBeMat, dinh: &[Vec3]) -> Result<Vec<Vec3>, LoiMat> {
    d.diem.iter().map(|k| k.kiem(dinh.len()).map(|_| k.vi_tri(dinh)).map_err(LoiMat::Kieu)).collect()
}

/// Độ dài đường trên da (mét) theo lưới `dinh`, tính cả đoạn khép nếu `kin`.
pub fn do_dai_be_mat(d: &DuongBeMat, dinh: &[Vec3]) -> Result<f32, LoiMat> {
    let p = vi_tri_be_mat(d, dinh)?;
    let mut s: f32 = p.windows(2).map(|w| w[0].distance(w[1])).sum();
    if let (true, Some(a), Some(b)) = (d.kin && p.len() > 2, p.first(), p.last()) {
        s += a.distance(*b);
    }
    Ok(s)
}

#[cfg(test)]
mod thu {
    use super::*;
    use xuong_mat_hinh::gia::mang_phang;

    #[test]
    fn duong_tren_mang() {
        let (d, t) = mang_phang(6, 0.01);
        let ke = Ke::tu_tam(&t, d.len());
        let p = duong_ngan_nhat("x", &d, &ke, 0, 35).unwrap();
        assert_eq!((p.dinh[0], *p.dinh.last().unwrap()), (0, 35));
        assert!((do_dai(&p, &d) - 0.05 * 2f32.sqrt()).abs() < 1e-5);
        assert!(duong_ngan_nhat("x", &d, &ke, 0, 99).is_err());
    }

    #[test]
    fn noi_qua_moc_va_khep() {
        let (d, t) = mang_phang(6, 0.01);
        let ke = Ke::tu_tam(&t, d.len());
        let (p, g) = noi_moc("v", &d, &ke, &[0, 5, 35, 30], true).unwrap();
        assert_eq!(g.len(), 4);
        for (&i, m) in g.iter().zip([0u32, 5, 35, 30]) {
            assert_eq!(p.dinh[i], m);
        }
        assert!((do_dai(&p, &d) - 0.2).abs() < 1e-5, "{}", do_dai(&p, &d));
        assert!(noi_moc("v", &d, &ke, &[0], false).is_err());
        // Hai mảng rời: không nối được.
        let mut t2 = t.clone();
        t2.extend(t.iter().map(|tg| tg.map(|x| x + 36)));
        let mut d2 = d.clone();
        d2.extend(d.iter().map(|p| *p + Vec3::Z));
        let ke2 = Ke::tu_tam(&t2, d2.len());
        assert!(noi_moc("r", &d2, &ke2, &[0, 40], false).is_err());
    }
}
