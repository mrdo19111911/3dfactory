//! Hình sửa NHẮM × NHÌN LÊN/XUỐNG của vùng mí (MAT-5.2). Hai luật, đều chỉ bật khi CẢ nhắm lẫn nhìn (kích = blink ×
//! nhìn^k), nên dáng mở mắt khi liếc và dáng nhắm nhìn thẳng không đổi:
//! 1. `sua_len` — mép nhắm quay như MỘT KHỐI: theo nhìn lên mí trên quay `theo[1]`, mí dưới `theo[3]` góc nhãn cầu
//!    (mở mắt: mí dưới gần như đứng yên khi liếc lên); đã nhắm thì hai mép chạm nhau, quay khác nhau là tách mép (đo:
//!    khe nhắm + nhìn lên 1 tới 1,7 mm). Mí dưới quay thêm (theo[1] − theo[3]) × góc nhìn lên; delta lấy ĐÚNG từ xương
//!    (thêm dòng quay cho dải mí dưới).
//! 2. `mang` — hình sửa NHẮM (chỉ kích bằng blink: khép khoé, gỡ tiếp xúc) dựng ở dáng nhìn thẳng là delta cộng SAU
//!    xương, nên khi mí quay theo nhìn lên/xuống nó không quay theo (lệch |δ| × góc ≈ 0,3 mm → mép mí cắt nhau, rồi gỡ
//!    cắt lại kéo hở khe). Mang delta theo phép quay của chính đỉnh đó: thêm R(f · k · góc nhìn) δ − δ.
//! Phép quay không tuyến tính theo góc: lấy ở mức nhìn 0,5 và 1, ghép đa thức u, u² (đúng ở hai mức, = 0 ở u = 0).

use crate::kieu::{NutArkit, RaVung, TrongNut, Trs, Vec3};
use crate::mi::ThamSoMi;
use crate::mi_sua::dang_xuong;
use crate::mi_truong::TruongMi;
use crate::nhan_cau::truc_nhin;
use crate::vung_chung::hinh_sua;
use xuong_kieu::kieu::q_tu_truc_goc;
use xuong_mat::kieu::HinhSua;
use NutArkit::*;

/// Mức nhìn của hai mốc ghép.
pub const MUC: [f32; 2] = [0.5, 1.0];
const BLINK: [NutArkit; 2] = [EyeBlinkLeft, EyeBlinkRight];

/// Hệ số ghép p(u) = a·u^h + b·u^(2h) qua hai mốc: [a, b] = he · [d(x0), d(x1)].
pub fn he_ghep(h: i32) -> [[f32; 2]; 2] {
    let (x0, x1) = (MUC[0], MUC[1]);
    let det = x0.powi(h) * x1.powi(2 * h) - x0.powi(2 * h) * x1.powi(h);
    [[x1.powi(2 * h) / det, -x0.powi(2 * h) / det], [-x1.powi(h) / det, x0.powi(h) / det]]
}

/// Hình (bậc h, 2h theo các núm nhìn `ks` — chỉ số trong `truc_nhin`, cùng mức) × blink từ delta ở hai mốc, tách theo
/// bên (x ≥ 0 trái). Bên không dời thì bỏ.
pub fn ghep(ten: &str, d: &[Vec<Vec3>; 2], nen: &[Vec3], ks: &[usize]) -> Vec<HinhSua> {
    let mut v = Vec::new();
    for (bac, h) in he_ghep(ks.len() as i32).iter().enumerate() {
        let p: Vec<Vec3> = d[0].iter().zip(&d[1]).map(|(a, b)| *a * h[0] + *b * h[1]).collect();
        for ben in 0..2 {
            let mot: Vec<Vec3> = p.iter().zip(nen).map(|(v, q)| if (q.x >= 0.0) == (ben == 0) { *v } else { Vec3::ZERO }).collect();
            if mot.iter().all(|x| x.length_squared() <= 1e-18) {
                continue;
            }
            let mut s = hinh_sua(format!("mi.{ten}.bac{}.{}", bac + 1, ["L", "R"][ben]), BLINK[ben], &mot);
            let nhin = ks.iter().map(|&k| (truc_nhin(ben)[k].0, 1.0));
            s.kich.extend((0..=bac).flat_map(|_| nhin.clone()));
            v.push(s);
        }
    }
    v
}
/// Trọng số nhắm 1 (hai bên) + các núm nhìn `ks` (chỉ số trong `truc_nhin`) mức u.
pub fn w_nham(ks: &[usize], u: f32) -> TrongNut {
    let mut w = [0.0f32; 52];
    for ben in 0..2 {
        w[BLINK[ben].chi_so()] = 1.0;
        ks.iter().for_each(|&k| w[truc_nhin(ben)[k].0.chi_so()] = u);
    }
    w
}

/// Luật 1: hình nhắm × nhìn lên cho mí dưới quay cùng mí trên.
pub fn sua_len(ra: &RaVung, nen: &[Vec3], ts: &ThamSoMi) -> Vec<HinhSua> {
    let them = ts.theo[1] - ts.theo[3];
    if them.abs() < 1e-6 || ts.so_dai == 0 {
        return Vec::new();
    }
    let mut alt = ra.clone();
    for ben in 0..2 {
        let (nut, g) = truc_nhin(ben)[0];
        let goc = 1 + (ben * 2 + 1) * ts.so_dai;
        for j in 1..=ts.so_dai {
            let phan = j as f32 / ts.so_dai as f32;
            alt.bang.dong.push((nut, (goc + j - 1) as u16, Trs { r: q_tu_truc_goc(g * them * phan), ..Trs::DON_VI }));
        }
    }
    let d = MUC.map(|u| {
        let w = w_nham(&[0], u);
        dang_xuong(&alt, nen, &w).iter().zip(dang_xuong(ra, nen, &w)).map(|(p, q)| *p - q).collect()
    });
    ghep("len", &d, nen, &[0])
}

/// Luật 2: mang các hình chỉ kích bằng blink theo phép quay nhìn lên/xuống của từng đỉnh mí. Gọi sau khi đã có đủ
/// hình nhắm (trước hình tiếp xúc nhắm × nhìn).
pub fn mang(ra: &RaVung, nen: &[Vec3], tr: &TruongMi, ts: &ThamSoMi) -> Vec<HinhSua> {
    let mut delta = vec![Vec3::ZERO; nen.len()];
    for s in ra.sua.iter().filter(|s| s.kich.iter().all(|(n, _)| BLINK.contains(n))) {
        s.hinh.chi_so.iter().zip(&s.hinh.delta_khung).for_each(|(&i, d)| delta[i as usize] += Vec3::from(*d));
    }
    let mut v = Vec::new();
    for (k, ten) in [(0usize, "mang_len"), (1, "mang_xuong")] {
        let d = MUC.map(|u| {
            (0..nen.len())
                .map(|i| {
                    let Some((mi, ben, f)) = tr.he_so.get(i).copied().flatten() else { return Vec3::ZERO };
                    if delta[i] == Vec3::ZERO {
                        return Vec3::ZERO;
                    }
                    // Lúc nhắm: nhìn lên hai mí cùng theo[1] (luật 1); nhìn xuống mí trên theo[0], mí dưới theo[2].
                    let he = if k == 0 { ts.theo[1] } else { ts.theo[2 * mi as usize] };
                    let g = truc_nhin(ben as usize)[k].1;
                    q_tu_truc_goc(g * he * f.clamp(0.0, 1.0) * u) * delta[i] - delta[i]
                })
                .collect()
        });
        v.extend(ghep(ten, &d, nen, &[k]));
    }
    v
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn he_so_qua_moc() {
        let he = he_ghep(1);
        let f = |u: f32| 3.0 * u + 5.0 * u * u;
        let (d0, d1) = (f(MUC[0]), f(MUC[1]));
        assert!((he[0][0] * d0 + he[0][1] * d1 - 3.0).abs() < 1e-4);
        assert!((he[1][0] * d0 + he[1][1] * d1 - 5.0).abs() < 1e-4);
    }
}
