//! Tính xương sửa khớp theo tư thế — bản Rust của `bo_xuong/_phu_nuong.py` (nuong_sua, luy_thua, tra_bang, _he_so;
//! HINH_DAY, PHI_BANG, SO_PSI, K_CU): vòng có phần f xoay D^f; múi dời dọc chính nó
//! d_k · r · K(φ, ψ) · (β + α·c⁺ + γ·c⁻). Dùng chung cho khớp cầu (`chi_lac = true`) và đo bảng (`can.rs`).
//! Tính ở f64 (như Python), ép f32 khi ghi vào `TuThe`/`ChuyenDong`.

use glam::{DMat3, DMat4, DQuat, DVec3};
use xuong_kieu::kieu::{BoKhung, ChuyenDong, Quat, Trs, TuThe};

use crate::khop_cau_tinh::lac64;
use crate::kieu::{BangK, GhiPhu, LoiPhu};

/// (α mỏm, β phồng đều, γ phía nếp) theo loại khớp ("ban_le", "cau" — hiện như nhau).
pub const HINH_DAY: [f64; 3] = [0.0, 1.0, 0.0];
/// Lưới φ của bảng K (độ): 0°, 30°, …, 180°.
pub const PHI_BANG_DO: [f32; 7] = [0.0, 30.0, 60.0, 90.0, 120.0, 150.0, 180.0];
/// Lưới ψ: 0°, 45°, …, 315°.
pub const SO_PSI: usize = 8;
/// Luật không có bảng (tệp cũ): đẩy ngoài, hệ số cũ.
pub const K_CU: f64 = 1.09;

/// Nguồn hệ số dời (`he_so` của Python `_he_so`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HeSo {
    /// Bảng K(φ, ψ) đo trên da (`bang_k`); không có bảng → luật cũ (K_CU, 0, 0).
    Bang,
    /// Ép K cho mọi khung (đo bảng; 0 = tắt phần dời).
    EpK(f64),
    /// Luật dời cũ (K ngoài, K trong): r·2sin²(φ/4)·(K ngoài·c⁺ + K trong·c⁻).
    Cu(f64, f64),
}

/// q^f: cùng trục, góc nhân f (slerp từ đơn vị tới q, đoạn ngắn).
pub fn luy_thua(q: Quat, f: f32) -> Quat {
    luy_thua64(q.as_dquat(), f as f64).as_quat()
}

/// `luy_thua` ở f64.
pub fn luy_thua64(q: DQuat, f: f64) -> DQuat {
    let q = if q.w < 0.0 { -q } else { q };
    let v = q.xyz().length();
    let goc = 2.0 * v.atan2(q.w);
    let truc = q.xyz() / if v > 1e-12 { v } else { 1.0 };
    let (s, c) = (f * goc / 2.0).sin_cos();
    DQuat::from_xyzw(truc.x * s, truc.y * s, truc.z * s, c)
}

/// K nội suy song tuyến trên `bang`: tuyến tính theo φ (lưới đều 0..π, `so_phi` nút, kẹp), vòng theo ψ (rad).
pub fn tra_bang(bang: &BangK, phi: f64, psi: f64) -> f64 {
    let n = bang.so_phi;
    let i = (phi / std::f64::consts::PI * (n - 1) as f64).clamp(0.0, (n - 1) as f64);
    let i0 = (i.floor() as usize).min(n - 2);
    let ti = i - i0 as f64;
    let tau = 2.0 * std::f64::consts::PI;
    let j = psi.rem_euclid(tau) / tau * bang.so_psi as f64;
    let j0 = (j.floor() as usize) % bang.so_psi;
    let (tj, j1) = (j - j.floor(), (j0 + 1) % bang.so_psi);
    let hang = |a: usize| bang.o(a, j0) * (1.0 - tj) + bang.o(a, j1) * tj;
    hang(i0) * (1.0 - ti) + hang(i0 + 1) * ti
}

/// Biến đổi nghỉ so với cha (f64): (tịnh tiến, xoay) như `dong_hoc.nghi_cuc_bo`.
pub fn nghi_cuc_bo64(k: &BoKhung, b: usize) -> (DVec3, DQuat) {
    let m = k.xuong[b].nghi.as_dmat4();
    let l: DMat4 = match k.xuong[b].cha {
        Some(c) => k.xuong[c].nghi.as_dmat4().inverse() * m,
        None => m,
    };
    (l.w_axis.truncate(), DQuat::from_mat3(&DMat3::from_mat4(l)).normalize())
}

/// Dữ liệu nghỉ của một ghi sửa khớp, tính một lần: xương `duoi`, xoay nghỉ của nó, các múi (chỉ số trong khung
/// có phụ, phần f, tịnh tiến + xoay nghỉ so với `tren`), hình, bán kính, bảng.
pub struct NghiSua {
    pub idu: usize,
    pub q0: DQuat,
    pub mui: Vec<(usize, f64, DVec3, DQuat)>,
    hinh: [f64; 3],
    ban_kinh: f64,
    bang: Option<BangK>,
}

impl NghiSua {
    /// `kg`: khung chứa `duoi` (chỉ số theo chuyển động vào); `kp`: khung có các múi.
    pub fn moi(ghi: &GhiPhu, kg: &BoKhung, kp: &BoKhung) -> Result<Self, LoiPhu> {
        let duoi = ghi.duoi.as_deref().ok_or_else(|| LoiPhu::GhiHong(format!("ghi sửa '{}' thiếu duoi", ghi.tren)))?;
        let idu = kg.vi_tri(duoi).ok_or_else(|| LoiPhu::KhongCoXuong(duoi.into()))?;
        if !ghi.he_so.is_empty() && ghi.he_so.len() != ghi.ten.len() {
            return Err(LoiPhu::GhiHong(format!("{duoi}: he_so {} số, ten {} xương", ghi.he_so.len(), ghi.ten.len())));
        }
        if let Some(b) = &ghi.bang_k {
            b.kiem()?;
        }
        let mut mui = Vec::with_capacity(ghi.ten.len());
        for (n, t) in ghi.ten.iter().enumerate() {
            let j = kp.vi_tri(t).ok_or_else(|| LoiPhu::KhongCoXuong(t.clone()))?;
            let (t0, q) = nghi_cuc_bo64(kp, j);
            mui.push((j, ghi.he_so.get(n).map_or(0.5, |&f| f as f64), t0, q)); // tệp cũ không có phần: ½
        }
        Ok(NghiSua { idu, q0: nghi_cuc_bo64(kg, idu).1, mui, hinh: ghi.hinh.unwrap_or(HINH_DAY),
                     ban_kinh: ghi.ban_kinh as f64, bang: ghi.bang_k.clone() })
    }

    /// Một khung: `q`, `t` = độ lệch (xoay, tịnh tiến) của `duoi` so với nghỉ. Ghi (múi, xoay lệch, tịnh tiến lệch)
    /// vào `ra` (xoá trước).
    pub fn khung(&self, q: DQuat, t: DVec3, he: HeSo, chi_lac: bool, ra: &mut Vec<(usize, DQuat, DVec3)>) {
        ra.clear();
        let qd = if chi_lac { lac64(q) } else { q };
        let d_q = self.q0 * qd * self.q0.conjugate(); // xoay của `duoi` so với nghỉ, trong hệ `tren`
        let a = self.q0.normalize() * DVec3::Y;
        let lech = a - d_q.normalize() * a; // a − a′, dài 2·sin(φ/2)
        let dai = lech.length();
        let phi = 2.0 * (dai / 2.0).clamp(0.0, 1.0).asin();
        let ngoai = lech / if dai > 1e-12 { dai } else { 1.0 };
        let s = lac64(q); // hướng trục gập ψ, trong hệ của `duoi`
        let dau = if s.w < 0.0 { -1.0 } else { 1.0 };
        let psi = (s.z * dau).atan2(s.x * dau).rem_euclid(2.0 * std::f64::consts::PI);
        let cu = 2.0 * (phi / 4.0).sin().powi(2);
        let ([al, be, ga], k) = match (he, &self.bang) {
            (HeSo::Cu(kn, kt), _) => ([kn, 0.0, kt], cu),
            (HeSo::EpK(k), _) => (self.hinh, k),
            (HeSo::Bang, None) => ([K_CU, 0.0, 0.0], cu),
            (HeSo::Bang, Some(b)) => (self.hinh, tra_bang(b, phi, psi)),
        };
        let biendo = self.ban_kinh * k;
        let mut p_cu: Option<(f64, DQuat)> = None;
        for &(j, f, _, qk) in &self.mui {
            let p = match p_cu {
                Some((g, p)) if g == f => p,
                _ => luy_thua64(d_q, f),
            };
            p_cu = Some((f, p));
            let xoay = qk.conjugate() * p * qk; // cục bộ = D^f ∘ nghỉ
            let d = p.normalize() * (qk.normalize() * DVec3::Y); // hướng múi sau khi xoay (hệ `tren`)
            let c = d.dot(ngoai);
            let doi = d * (biendo * (be + al * c.max(0.0) - ga * c.min(0.0)));
            ra.push((j, xoay, doi + t));
        }
    }
}

/// Ghi xoay/dời các múi của `ghi` vào `tt` (1 khung). `chi_lac`: chỉ theo phần lắc (khớp cầu có xương xoắn).
/// Lỗi: thiếu xương, `bang_k` sai kích thước (`BangK::kiem`), `he_so` khác độ dài `ten` (rỗng = ½ như tệp cũ).
pub fn tinh_sua(ghi: &GhiPhu, khung: &BoKhung, tt: &mut TuThe, chi_lac: bool) -> Result<(), LoiPhu> {
    if tt.cuc_bo.len() < khung.so_xuong() {
        return Err(LoiPhu::Khac(format!("tư thế có {} xương, khung có {}", tt.cuc_bo.len(), khung.so_xuong())));
    }
    let ng = NghiSua::moi(ghi, khung, khung)?;
    let (t0, _) = nghi_cuc_bo64(khung, ng.idu);
    let c = tt.cuc_bo[ng.idu];
    let q = ng.q0.conjugate() * c.r.as_dquat().normalize();
    let mut ra = Vec::with_capacity(ng.mui.len());
    ng.khung(q, c.t.as_dvec3() - t0, HeSo::Bang, chi_lac, &mut ra);
    for (&(j, xoay, t), &(_, _, t0j, qk)) in ra.iter().zip(&ng.mui) {
        tt.cuc_bo[j] = Trs { t: (t0j + t).as_vec3(), r: (qk * xoay).normalize().as_quat(), s: glam::Vec3::ONE };
    }
    Ok(())
}

/// Nướng các múi của `ghi` vào `ra` từ `cd_goc` (`nuong_sua`). `he_so`: None = bảng K đo trên da; Some((K ngoài,
/// K trong)) = luật cũ. Ghi hỏng (thiếu xương…) thì bỏ qua ghi này.
pub fn nuong_sua(ghi: &GhiPhu, kg: &BoKhung, kp: &BoKhung, cd_goc: &ChuyenDong, ra: &mut ChuyenDong,
                 he_so: Option<[f32; 2]>, chi_lac: bool) {
    let he = he_so.map_or(HeSo::Bang, |[a, b]| HeSo::Cu(a as f64, b as f64));
    let _ = nuong_sua_voi(ghi, kg, kp, cd_goc, ra, he, chi_lac);
}

/// Như `nuong_sua` nhưng nhận `HeSo` đủ loại và báo lỗi.
pub fn nuong_sua_voi(ghi: &GhiPhu, kg: &BoKhung, kp: &BoKhung, cd_goc: &ChuyenDong, ra: &mut ChuyenDong, he: HeSo,
                     chi_lac: bool) -> Result<(), LoiPhu> {
    let ng = NghiSua::moi(ghi, kg, kp)?;
    let mut buf = Vec::with_capacity(ng.mui.len());
    for f in 0..cd_goc.so_khung.min(ra.so_khung) {
        let o = cd_goc.o(f, ng.idu);
        ng.khung(cd_goc.xoay[o].as_dquat(), cd_goc.tinh_tien[o].as_dvec3(), he, chi_lac, &mut buf);
        for &(j, xoay, t) in &buf {
            let oj = ra.o(f, j);
            ra.xoay[oj] = xoay.as_quat();
            ra.tinh_tien[oj] = t.as_vec3();
        }
    }
    Ok(())
}
