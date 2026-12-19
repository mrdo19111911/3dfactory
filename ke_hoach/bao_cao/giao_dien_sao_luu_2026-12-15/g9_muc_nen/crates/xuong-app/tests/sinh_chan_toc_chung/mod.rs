//! Phần chung của `sinh_chan_toc.rs`: đo mép tóc so với lông mày, đo méo lưới (ý từ `do_chan_toc_long_may.rs`, `chan_toc_dau_mau.rs`).
#![allow(dead_code)]
use xuong_app::ghep::mat_mi;
use xuong_kieu::kieu::{phap_tuyen, NhanVat, Vec3};
use xuong_nguon::kieu_ncm::NcmNhanVat;
use xuong_toc::kieu::TruongKc;
use xuong_toc::nang_chan::{nang_va_day, DauNang};
use xuong_va_cham::kc_hop::KcHop;

pub fn sap(mut v: Vec<f32>) -> Vec<f32> {
    v.sort_by(f32::total_cmp);
    v
}

pub fn pv(s: &[f32], p: f32) -> f32 {
    if s.is_empty() { f32::NAN } else { s[((s.len() - 1) as f32 * p).round() as usize] }
}

/// Đầu + da + mép trên lông mày (phân vị 99 y sợi, m) của MỘT thân.
pub struct Boi {
    pub may: f32,
    pub dau: DauNang,
    pub kc: KcHop,
}

pub fn boi(goc: &std::path::Path, ncm: &NcmNhanVat, nv: &NhanVat) -> Boi {
    let mat = xuong_nguon::doc_mat::nap(&xuong_nguon::kieu::NguonMat::mac_dinh(goc), ncm).expect("dữ liệu mặt");
    let pm = mat_mi::nap(goc, ncm, &mat.khop).expect("chia mặt");
    let mut phap = Vec::new();
    phap_tuyen(&nv.dinh, &nv.tam, &mut phap);
    let may = pv(&sap(pm.long_may.vi_tri(&nv.dinh, &phap).iter().map(|p| p.y).collect()), 0.99);
    let (dau, kc) = DauNang::tu_nhan_vat(nv).expect("đầu");
    Boi { may, dau, kc }
}

impl Boi {
    /// (mep, sat) mm so với lông mày: phân vị 2 % y của đỉnh dải ≤15°, trên cằm; sat chỉ đỉnh cách da ≤ 6 mm.
    pub fn mep(&self, d: &[Vec3]) -> (f32, f32) {
        let lay = |sat: bool| {
            let y = sap(d.iter().filter(|p| self.dau.moc.phuong_vi(**p) <= 15.0 && p.y > self.dau.moc.cam && (!sat || self.kc.kc(**p).0 <= 0.006)).map(|p| p.y).collect());
            (pv(&y, 0.02) - self.may) * 1e3
        };
        (lay(false), lay(true))
    }

    /// Lưới sau `nang_va_day(m mm)` (đúng đường app, không kẹp).
    pub fn nang(&self, goc: &[Vec3], m_mm: f32) -> Vec<Vec3> {
        let mut s = goc.to_vec();
        nang_va_day(&mut s, &self.dau, &self.kc, m_mm / 1000.0);
        s
    }
}

/// (tam giác lật, tỉ lệ cạnh lớn nhất) của `sau` so `goc`, trong vùng có đỉnh bị dời (cách đếm như `do_nang_chan_luoi.rs`).
pub fn meo(tam: &[[u32; 3]], goc: &[Vec3], sau: &[Vec3]) -> (usize, f32) {
    let (mut lat, mut gian) = (0, 1.0f32);
    for t in tam {
        let i = t.map(|x| x as usize);
        if !i.iter().any(|&k| goc[k] != sau[k]) {
            continue;
        }
        let n = |d: &[Vec3]| (d[i[1]] - d[i[0]]).cross(d[i[2]] - d[i[0]]);
        let n0 = n(goc);
        if n0.length() > 1e-12 && n0.dot(n(sau)) <= 0.0 {
            lat += 1;
        }
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let l0 = (goc[i[a]] - goc[i[b]]).length();
            if l0 > 1e-6 {
                gian = gian.max((sau[i[a]] - sau[i[b]]).length() / l0);
            }
        }
    }
    (lat, gian)
}

impl Boi {
    /// Chỉ số đỉnh "chân tóc mọc từ da" ở mức 0 (dải ≤15°, trên cằm, cách da ≤ 6 mm): theo dõi đúng các đỉnh này khi nâng.
    pub fn ids_sat(&self, d: &[Vec3]) -> Vec<usize> {
        (0..d.len()).filter(|&i| self.dau.moc.phuong_vi(d[i]) <= 15.0 && d[i].y > self.dau.moc.cam && self.kc.kc(d[i]).0 <= 0.006).collect()
    }

    /// Chỉ số mọi đỉnh dải ≤15° trước trán, trên cằm, ở mức 0 (theo dõi mép tóc cho luật 5).
    pub fn ids_dai(&self, d: &[Vec3]) -> Vec<usize> {
        (0..d.len()).filter(|&i| self.dau.moc.phuong_vi(d[i]) <= 15.0 && d[i].y > self.dau.moc.cam).collect()
    }

    /// Mép (phân vị 2 % y, mm so lông mày) của đúng các đỉnh `ids` trong lưới `d`.
    pub fn sat_theo(&self, d: &[Vec3], ids: &[usize]) -> f32 {
        (pv(&sap(ids.iter().map(|&i| d[i].y).collect()), 0.02) - self.may) * 1e3
    }
}

/// Lặp đo–chỉnh tối đa 6 vòng (secant): m sao cho mép của CHÍNH các đỉnh `ids` (chỉ số ở mức 0) sau nâng = `dich` ± 0,5.
/// (Đo lại "đỉnh cách da ≤ 6 mm" sau nâng không dùng được: lớp tóc xa da bị ép về da khi nâng nên bắt nhầm lớp dưới.)
/// Trả (m, mép theo dõi sau nâng, hội tụ?).
pub fn giai(b: &Boi, goc: &[Vec3], ids: &[usize], dich: f32) -> (f32, f32, bool) {
    let s0 = b.sat_theo(goc, ids);
    let (mut m, mut s, mut truoc) = (dich - s0, f32::NAN, (0.0f32, s0));
    for _ in 0..6 {
        s = b.sat_theo(&b.nang(goc, m), ids);
        if s.is_nan() {
            break;
        }
        if (s - dich).abs() <= 0.5 {
            return (m, s, true);
        }
        let dao = (s - truoc.1) / (m - truoc.0);
        let moi = if dao.is_finite() && dao > 0.1 { m + (dich - s) / dao } else { m + dich - s };
        truoc = (m, s);
        m = moi.clamp(-60.0, 80.0);
    }
    (m, s, false)
}
