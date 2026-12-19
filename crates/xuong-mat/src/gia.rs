//! Đầu GIẢ để mọi module miền MẶT chạy và thử độc lập. Hệ glTF: mét, y lên, mặt +z, Left = +x.
//! Cầu da r = 9 cm (1 982 đỉnh) có khe miệng rộng ~50 mm, 2 cầu mắt r = 12 mm (86 đỉnh mỗi mắt),
//! 3 hình L3 giả (UprLidDnLeft/Right, SmileLeft) đặt đối xứng, 12 xương giả (head, ham, mat.L/R, 8 môi).

use crate::kieu::{KhopRigify, Muc, NhomTrongSo, VaoVung, XuongMat, KHONG_CHA};
use xuong_kieu::kieu::{Hinh, KhopDinh, LoaiBe, NhanVat, NhomLuoi, Vec3};

/// Tâm đầu, bán kính đầu, tâm hai mắt, bán kính mắt, độ cao khe miệng (so với tâm đầu), nửa bề rộng khe.
pub const TAM_DAU: Vec3 = Vec3::new(0.0, 1.6, 0.0);
pub const R_DAU: f32 = 0.09;
pub const TAM_MAT_L: Vec3 = Vec3::new(0.032, 1.62, 0.072);
pub const TAM_MAT_R: Vec3 = Vec3::new(-0.032, 1.62, 0.072);
pub const R_MAT: f32 = 0.012;
pub const NUA_KHE: f32 = 0.025;
/// Số vòng (không kể cực) × số đoạn của cầu đầu; khe miệng nằm giữa vòng `VONG_MIENG` và vòng kế.
const VONG: usize = 33;
const DOAN: usize = 60;
const VONG_MIENG: usize = 21;

/// Đầu giả đủ dữ liệu cho `VaoVung`.
#[derive(Clone, Debug)]
pub struct DauGia {
    /// Lưới: đỉnh đầu trước, rồi mắt trái, mắt phải; `nhom` = [Da, Mat, Mat].
    pub nv: NhanVat,
    pub l3: Vec<Hinh>,
    pub xuong: Vec<XuongMat>,
    pub nhom: NhomTrongSo,
    pub khop: KhopRigify,
    /// Khoảng đỉnh của đầu, mắt trái, mắt phải.
    pub khoang: [std::ops::Range<u32>; 3],
}

impl DauGia {
    /// Đầu vào vùng trên lưới gốc của đầu giả.
    pub fn vao(&self, muc: Muc) -> VaoVung<'_> {
        VaoVung { luoi: &self.nv, nen_goc: &self.nv.dinh, l3: &self.l3, nhom: &self.nhom, khop: &self.khop, muc }
    }
}

/// Cầu UV: `vong` vòng × `doan` đoạn + 2 cực; φ = 0 nhìn +z, đối xứng gương qua x = 0. `bo_qua(i, j)` = bỏ ô.
pub fn cau(tam: Vec3, r: f32, vong: usize, doan: usize, bo_qua: impl Fn(usize, usize) -> bool) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut d = vec![tam + Vec3::Y * r];
    for i in 1..=vong {
        let th = std::f32::consts::PI * i as f32 / (vong + 1) as f32;
        for j in 0..doan {
            let ph = std::f32::consts::TAU * j as f32 / doan as f32;
            d.push(tam + r * Vec3::new(th.sin() * ph.sin(), th.cos(), th.sin() * ph.cos()));
        }
    }
    d.push(tam - Vec3::Y * r);
    let v = |i: usize, j: usize| (1 + (i - 1) * doan + j % doan) as u32;
    let (cuoi, mut t) = ((d.len() - 1) as u32, Vec::new());
    for j in 0..doan {
        t.push([0, v(1, j), v(1, j + 1)]);
        t.push([cuoi, v(vong, j + 1), v(vong, j)]);
        for i in 1..vong {
            if !bo_qua(i, j) {
                t.push([v(i, j), v(i + 1, j), v(i + 1, j + 1)]);
                t.push([v(i, j), v(i + 1, j + 1), v(i, j + 1)]);
            }
        }
    }
    (d, t)
}

/// Ô (i, j) thuộc khe miệng: vòng `VONG_MIENG`, phía trước, |x giữa ô| < NUA_KHE.
fn la_khe(i: usize, j: usize) -> bool {
    let th = std::f32::consts::PI * (i as f32 + 0.5) / (VONG + 1) as f32;
    let ph = std::f32::consts::TAU * (j as f32 + 0.5) / DOAN as f32;
    i == VONG_MIENG && ph.cos() > 0.0 && (R_DAU * th.sin() * ph.sin()).abs() < NUA_KHE
}

/// Đỉnh gần điểm `p` nhất (chỉ xét khoảng `k`) → khớp đỉnh cộng lệch để đúng vị trí `p`.
fn khop_gan(d: &[Vec3], k: std::ops::Range<u32>, p: Vec3) -> KhopDinh {
    let i = k.min_by(|&a, &b| d[a as usize].distance(p).total_cmp(&d[b as usize].distance(p))).unwrap();
    KhopDinh { chi_so: vec![i], trong_so: vec![1.0], lech: p - d[i as usize] }
}

/// Hình Gauss thưa quanh `tam` (σ mét) trên khoảng đỉnh đầu: delta = g · `huong`.
fn hinh_gauss(ten: &str, d: &[Vec3], n: u32, tam: Vec3, sigma: f32, huong: Vec3) -> Hinh {
    let mut h = Hinh { ten: ten.into(), ..Default::default() };
    for i in 0..n {
        let g = (-d[i as usize].distance_squared(tam) / (2.0 * sigma * sigma)).exp();
        if g > 0.01 {
            h.chi_so.push(i);
            h.delta.push(huong * g);
        }
    }
    h
}

/// Dựng đầu giả (tất định, không ngẫu nhiên).
pub fn dau_gia() -> DauGia {
    let (mut d, mut t) = cau(TAM_DAU, R_DAU, VONG, DOAN, la_khe);
    let n_dau = d.len() as u32;
    let mut nhom = vec![NhomLuoi { tam: 0..t.len() as u32, vat_lieu: 0, loai: LoaiBe::Da }];
    let mut khoang = [0..n_dau, 0..0, 0..0];
    for (k, tam) in [TAM_MAT_L, TAM_MAT_R].into_iter().enumerate() {
        let (dm, tm) = cau(tam, R_MAT, 7, 12, |_, _| false);
        let (o, ot) = (d.len() as u32, t.len() as u32);
        t.extend(tm.iter().map(|x| x.map(|i| i + o)));
        d.extend(dm);
        khoang[k + 1] = o..d.len() as u32;
        nhom.push(NhomLuoi { tam: ot..t.len() as u32, vat_lieu: 1, loai: LoaiBe::Mat });
    }
    let y_mieng = TAM_DAU.y - 0.036;
    let y_mi = TAM_MAT_L.y + 0.01;
    let smile = Vec3::new(0.3, 0.5, -0.2).normalize() * 0.006;
    let l3 = vec![
        hinh_gauss("UprLidDnLeft", &d, n_dau, Vec3::new(0.032, y_mi, 0.082), 0.008, Vec3::new(0.0, -0.004, 0.0)),
        hinh_gauss("UprLidDnRight", &d, n_dau, Vec3::new(-0.032, y_mi, 0.082), 0.008, Vec3::new(0.0, -0.004, 0.0)),
        hinh_gauss("SmileLeft", &d, n_dau, Vec3::new(NUA_KHE, y_mieng, 0.081), 0.010, smile),
    ];
    let xuong = xuong_gia(&d, &khoang, y_mieng);
    let mut ns = NhomTrongSo::rong();
    let ham: Vec<u32> = (0..n_dau).filter(|&i| d[i as usize].y < y_mieng && d[i as usize].z > 0.03).collect();
    ns.them("DEF-jaw", &ham, &vec![1.0; ham.len()]);
    for (ten, k) in [("DEF-eye.L", &khoang[1]), ("DEF-eye.R", &khoang[2])] {
        let v: Vec<u32> = k.clone().collect();
        ns.them(ten, &v, &vec![1.0; v.len()]);
    }
    let mut khop = KhopRigify::default();
    for x in &xuong {
        khop.them(&format!("joint_{}_head", x.ten), x.dau.clone());
        khop.them(&format!("joint_{}_tail", x.ten), x.duoi.clone());
    }
    let nv = NhanVat { ten: "dau_gia".into(), dinh: d, tam: t, nhom, ..Default::default() };
    DauGia { nv, l3, xuong, nhom: ns, khop, khoang }
}

/// 12 xương giả: head, ham, mat.L, mat.R, lip.T, lip.B, lip.T.L, lip.T.R, lip.B.L, lip.B.R, lips.L, lips.R.
fn xuong_gia(d: &[Vec3], khoang: &[std::ops::Range<u32>; 3], y_mieng: f32) -> Vec<XuongMat> {
    let co = KhopDinh::co_dinh;
    let tb = |k: &std::ops::Range<u32>, lech: Vec3| {
        let n = k.len() as f32;
        KhopDinh { chi_so: k.clone().collect(), trong_so: vec![1.0 / n; k.len()], lech }
    };
    let da = khoang[0].clone();
    let tren_da = |x: f32, y: f32| {
        let z = (R_DAU * R_DAU - x * x - (y - TAM_DAU.y).powi(2)).max(0.0).sqrt();
        Vec3::new(x, y, z)
    };
    let mut ds = vec![
        ("head", KHONG_CHA, co(TAM_DAU), co(TAM_DAU + Vec3::Y * 0.1)),
        ("ham", 0, co(TAM_DAU + Vec3::new(0.0, -0.03, -0.01)), khop_gan(d, da.clone(), tren_da(0.0, TAM_DAU.y - 0.07))),
        ("mat.L", 0, tb(&khoang[1], Vec3::ZERO), tb(&khoang[1], Vec3::Z * R_MAT)),
        ("mat.R", 0, tb(&khoang[2], Vec3::ZERO), tb(&khoang[2], Vec3::Z * R_MAT)),
    ];
    let moi: [(&str, u16, f32, f32); 8] = [
        ("lip.T", 0, 0.0, 0.004), ("lip.B", 1, 0.0, -0.004), ("lip.T.L", 0, 0.013, 0.003), ("lip.T.R", 0, -0.013, 0.003),
        ("lip.B.L", 1, 0.013, -0.003), ("lip.B.R", 1, -0.013, -0.003), ("lips.L", 0, NUA_KHE, 0.0), ("lips.R", 0, -NUA_KHE, 0.0),
    ];
    for (ten, cha, x, dy) in moi {
        let p = tren_da(x, y_mieng + dy);
        let mut duoi = khop_gan(d, da.clone(), p);
        duoi.lech += Vec3::Z * 0.005;
        ds.push((ten, cha, khop_gan(d, da.clone(), p), duoi));
    }
    ds.into_iter().map(|(ten, cha, dau, duoi)| XuongMat { ten: ten.into(), cha, dau, duoi }).collect()
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn dau_gia_dung_co() {
        let g = dau_gia();
        let n = g.nv.dinh.len();
        assert!((1900..2300).contains(&n), "{n} đỉnh");
        assert_eq!(g.xuong.len(), 12);
        assert_eq!(g.l3.len(), 3);
        assert!(g.nv.tam.iter().flatten().all(|&i| (i as usize) < n));
        // Khe miệng: số tam giác đầu ít hơn cầu kín.
        assert!(g.nv.nhom[0].tam.len() < 2 * DOAN * VONG);
        for x in &g.xuong {
            assert!(x.dau.kiem(n).is_ok() && x.duoi.kiem(n).is_ok(), "{}", x.ten);
        }
    }

    #[test]
    fn l3_doi_xung() {
        let g = dau_gia();
        let (a, b) = (&g.l3[0], &g.l3[1]);
        assert_eq!(a.chi_so.len(), b.chi_so.len());
        assert!(!a.chi_so.is_empty() && !g.l3[2].chi_so.is_empty());
        let tong = |h: &Hinh| h.delta.iter().map(|v| v.y).sum::<f32>();
        assert!((tong(a) - tong(b)).abs() < 1e-5);
        let mat_l = g.xuong[2].dau.vi_tri(&g.nv.dinh);
        assert!(mat_l.distance(TAM_MAT_L) < 1e-4);
    }
}
