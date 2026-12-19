//! Thiết diện ngang của thân cho mốc `eo`/`hong` (con của `moc_than.rs`), hệ Python f64 (z lên).
//!
//! Bề rộng tại mức z đo bằng cách CẮT CẠNH TAM GIÁC với mặt phẳng z (không đếm đỉnh trong lát), nên không phụ
//! thuộc khoảng cách giữa các vòng cạnh của lưới: giữa hai vòng, bề rộng nội suy tuyến tính trên mặt lưới.
//! Chỉ dùng tam giác có cả 3 đỉnh qua bộ lọc (thân + đùi), nên tay/bàn tay buông cạnh thân không lọt vào.

use crate::kieu::LoiNguon;
use glam::DVec3;

/// Bước lấy mẫu hồ sơ bề rộng, theo chiều cao thân.
pub(super) const BUOC: f64 = 0.002;
/// Nửa cửa sổ làm trơn (trung bình trượt), theo chiều cao thân — chỉ khử nhiễu vài mm của bề mặt.
pub(super) const TRON: f64 = 0.005;
/// Số giao điểm tối thiểu để một mẫu được tính (thiết diện là vòng kín, không phải mép lẻ).
pub(super) const GIAO_TOI_THIEU: usize = 6;

/// Một mẫu hồ sơ: mức z, nửa bề rộng theo x (đã làm trơn), số giao điểm cạnh–mặt phẳng.
#[derive(Clone, Copy, Debug)]
pub(super) struct Mau {
    pub(super) z: f64,
    pub(super) rong: f64,
    pub(super) so: usize,
}

/// Các tam giác thân (toạ độ đỉnh) dùng để cắt.
pub(super) struct ThietDien {
    tg: Vec<[DVec3; 3]>,
}

impl ThietDien {
    /// Giữ tam giác có cả 3 đỉnh qua `loc`; chỉ số ngoài lưới thì bỏ.
    pub(super) fn moi(p: &[DVec3], tam: &[[u32; 3]], loc: impl Fn(usize) -> bool) -> Self {
        let tg = tam
            .iter()
            .filter_map(|t| {
                let [a, b, c] = t.map(|i| i as usize);
                let ok = [a, b, c].iter().all(|&i| i < p.len() && loc(i));
                ok.then(|| [p[a], p[b], p[c]])
            })
            .collect();
        ThietDien { tg }
    }

    /// Nửa bề rộng theo x ((max x − min x)/2) của giao tuyến với mặt z, và số giao điểm.
    pub(super) fn cat(&self, z: f64) -> (f64, usize) {
        let (mut lo, mut hi, mut so) = (f64::INFINITY, f64::NEG_INFINITY, 0usize);
        for t in &self.tg {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                // Nửa khoảng [min, max) để đỉnh nằm đúng mặt phẳng chỉ được đếm một lần mỗi cạnh.
                if (a.z <= z) == (b.z <= z) {
                    continue;
                }
                let x = a.x + (b.x - a.x) * (z - a.z) / (b.z - a.z);
                lo = lo.min(x);
                hi = hi.max(x);
                so += 1;
            }
        }
        if so == 0 { (0.0, 0) } else { (0.5 * (hi - lo), so) }
    }

    /// Hồ sơ bề rộng trên [z0, z1] bước `buoc`, làm trơn trung bình trượt nửa cửa sổ `tron` (m).
    pub(super) fn ho_so(&self, z0: f64, z1: f64, buoc: f64, tron: f64) -> Vec<Mau> {
        let so = if z1 > z0 && buoc > 0.0 { ((z1 - z0) / buoc).floor() as usize + 1 } else { 0 };
        let tho: Vec<Mau> = (0..so)
            .map(|k| {
                let z = z0 + k as f64 * buoc;
                let (rong, so) = self.cat(z);
                Mau { z, rong, so }
            })
            .collect();
        let r = (tron / buoc).round() as usize;
        (0..tho.len())
            .map(|k| {
                let ke = &tho[k.saturating_sub(r)..(k + r + 1).min(tho.len())];
                let tot: Vec<f64> = ke.iter().filter(|m| m.so >= GIAO_TOI_THIEU).map(|m| m.rong).collect();
                let rong = if tot.is_empty() { 0.0 } else { tot.iter().sum::<f64>() / tot.len() as f64 };
                Mau { rong, ..tho[k] }
            })
            .collect()
    }
}

/// Mẫu có bề rộng cực trị (nhỏ nhất nếu `nho`, lớn nhất nếu không) trong [z0, z1], chỉ xét mẫu đủ giao điểm.
fn cuc_tri_lat(ho: &[Mau], z0: f64, z1: f64, nho: bool, moc: &str) -> Result<Mau, LoiNguon> {
    let k = |m: &&Mau| if nho { -m.rong } else { m.rong };
    ho.iter()
        .filter(|m| m.z >= z0 && m.z <= z1 && m.so >= GIAO_TOI_THIEU)
        .max_by(|a, b| k(a).total_cmp(&k(b)))
        .copied()
        .ok_or_else(|| LoiNguon::KhongHoTro(format!("mốc '{moc}': không có thiết diện thân trong [{z0:.3}, {z1:.3}]")))
}

/// Chọn (eo, hong) trên hồ sơ: eo = hẹp nhất trong [z_hang, z_nguc]; hong = rộng nhất trong [z_duoi, eo).
/// `cao` = chiều cao thân (m), dùng cho bước và làm trơn.
pub(super) fn chon_eo_hong(td: &ThietDien, cao: f64, z_duoi: f64, z_hang: f64, z_nguc: f64) -> Result<(Mau, Mau), LoiNguon> {
    if !(z_duoi < z_hang && z_hang < z_nguc && cao > 0.0) {
        return Err(LoiNguon::KhongHoTro(format!("mốc 'eo'/'hong': mức xương sai thứ tự ({z_duoi:.3}, {z_hang:.3}, {z_nguc:.3})")));
    }
    let ho = td.ho_so(z_duoi, z_nguc, BUOC * cao, TRON * cao);
    let eo = cuc_tri_lat(&ho, z_hang, z_nguc, true, "eo")?;
    let hong = cuc_tri_lat(&ho, z_duoi, eo.z - BUOC * cao, false, "hong")?;
    Ok((eo, hong))
}
