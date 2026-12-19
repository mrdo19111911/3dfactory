//! Bỏ NẮP BỊT (2026-12-16): tệp đồ tách từ nhân vật có lỗ cạp/gấu bị bịt bằng một quạt tam giác, mọi tam giác chụm về một
//! đỉnh ở giữa, tức nằm xuyên ngang thân người mặc. Vừa dáng đẩy đỉnh giữa đó ra tận da (tới 20 cm), các tam giác 10–30 cm
//! của quạt xiên qua da và lớp áo khác thành vệt mảnh. Luật: đỉnh có ≥ `BAC` tam giác và chìm trong thân sâu hơn `SAU` là
//! tâm nắp; bỏ các tam giác của nó, và bỏ luôn đỉnh nào vì thế không còn tam giác (proxy vải không nhận đỉnh mồ côi).

use crate::kieu::{LoaiManh, Manh, TruongKc};

/// Số tam giác tối thiểu quanh tâm nắp (vải thường khoảng 6).
const BAC: u32 = 12;
/// Độ sâu tối thiểu của tâm nắp trong thân (m): vải bị lún trước khi vừa dáng nông hơn mức này hoặc không chụm quạt.
const SAU: f32 = 0.03;

/// Bỏ nắp của mảnh đã đặt lên thân (chưa gắn da), trả số tam giác đã bỏ. `trung` = nhóm đỉnh trùng chỗ, được đánh lại chỉ số
/// theo các đỉnh còn lại. Mảnh Cứng (giày) giữ nguyên.
pub fn bo_nap(m: &mut Manh, trung: &mut Vec<Vec<u32>>, kc: &dyn TruongKc) -> usize {
    if m.loai == LoaiManh::Cung {
        return 0;
    }
    let mut dai: Vec<u32> = (0..m.dinh.len() as u32).collect();
    trung.iter().for_each(|g| g.iter().for_each(|&i| dai[i as usize] = g[0]));
    let mut bac = vec![0u32; m.dinh.len()];
    m.tam.iter().flatten().for_each(|&v| bac[dai[v as usize] as usize] += 1);
    let nap: Vec<bool> = bac.iter().zip(&m.dinh).map(|(&b, &p)| b >= BAC && kc.kc(p).0 < -SAU).collect();
    let (cu, truoc) = (m.tam.len(), co_tam(m));
    m.tam.retain(|t| !t.iter().any(|&v| nap[dai[v as usize] as usize]));
    let giu: Vec<bool> = co_tam(m).iter().zip(&truoc).map(|(sau, truoc)| *sau || !truoc).collect();
    if giu.contains(&false) {
        bo_dinh(m, trung, &giu);
    }
    cu - m.tam.len()
}

/// Đỉnh nào thuộc ít nhất một tam giác.
fn co_tam(m: &Manh) -> Vec<bool> {
    let mut co = vec![false; m.dinh.len()];
    m.tam.iter().flatten().for_each(|&v| co[v as usize] = true);
    co
}

/// Chỉ giữ các đỉnh `giu`, đánh lại chỉ số trong tam giác và nhóm đỉnh trùng.
fn bo_dinh(m: &mut Manh, trung: &mut Vec<Vec<u32>>, giu: &[bool]) {
    let mut dem = 0;
    let moi: Vec<u32> = giu.iter().map(|&g| { dem += g as u32; dem.wrapping_sub(1) }).collect();
    let (mut d, mut u) = (giu.iter(), giu.iter());
    m.dinh.retain(|_| *d.next().unwrap());
    m.uv.retain(|_| *u.next().unwrap());
    m.tam.iter_mut().flatten().for_each(|v| *v = moi[*v as usize]);
    for g in trung.iter_mut() {
        g.retain(|&v| giu[v as usize]);
        g.iter_mut().for_each(|v| *v = moi[*v as usize]);
    }
    trung.retain(|g| g.len() > 1);
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::kieu::Vec3;

    struct Cau;
    impl TruongKc for Cau {
        fn kc(&self, p: Vec3) -> (f32, Vec3) {
            (p.length() - 0.1, p.normalize_or_zero())
        }
    }

    /// Vòng 16 đỉnh quanh thân bịt bằng quạt: tâm ở giữa thân thì bỏ cả quạt, tâm nằm ngoài thân (chỏm mũ) thì giữ. Đỉnh chỉ
    /// thuộc quạt (tâm, vành riêng) đi theo quạt; vành dùng chung với vải và nhóm đỉnh trùng được đánh lại chỉ số.
    #[test]
    fn chi_bo_quat_trong_than() {
        let vong = |y: f32| (0..16).map(move |k| (k as f32 * std::f32::consts::TAU / 16.0).sin_cos()).map(move |(s, c)| Vec3::new(0.12 * c, y, 0.12 * s));
        // 0 = tâm quạt, 1..17 = vành dùng chung, 17..33 = vành dưới của dải vải; đỉnh 33 trùng chỗ đỉnh 17, chỉ quạt dùng.
        let quat = |cao: f32| {
            let mut dinh = vec![Vec3::new(0.0, cao, 0.0)];
            dinh.extend(vong(0.0).chain(vong(-0.1)));
            dinh.push(dinh[17]);
            let q = (0..16).map(|k| [1 + k, 1 + (k + 1) % 16, 0]).chain([[33, 1, 0]]);
            let vai = (0..16).flat_map(|k| [[1 + k, 1 + (k + 1) % 16, 17 + k], [1 + (k + 1) % 16, 17 + (k + 1) % 16, 17 + k]]);
            Manh { loai: LoaiManh::Om, uv: dinh.iter().map(|p| p.truncate()).collect(), tam: q.chain(vai).collect(), dinh, ..Default::default() }
        };
        let (mut trong, mut ngoai, goc) = (quat(0.0), quat(0.11), quat(0.0));
        let (mut a, mut b) = (vec![vec![1, 2], vec![17, 33]], vec![vec![17, 33]]);
        assert_eq!((bo_nap(&mut trong, &mut a, &Cau), bo_nap(&mut ngoai, &mut b, &Cau)), (17, 0));
        assert_eq!((ngoai.dinh.len(), b, a), (34, vec![vec![17, 33]], vec![vec![0, 1]]));
        assert_eq!((&trong.dinh[..], &trong.uv[..], trong.tam.len()), (&goc.dinh[1..33], &goc.uv[1..33], 32));
        assert!(trong.tam.iter().zip(&goc.tam[17..]).all(|(t, g)| t.map(|v| v + 1) == *g));
    }
}
