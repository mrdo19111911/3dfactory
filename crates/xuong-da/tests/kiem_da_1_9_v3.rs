//! Kiem doc lap DA-1.9 vong 3: luoi nua cuc bo nua ngau nhien, so luong 1/2/3/8/24, so tung bit voi 1 luong.
mod chung_lbs;

use xuong_da::kieu::*;
use xuong_da::phap::{luoi_cuc_bo, ke_tam, phap_tuyen_gather};
use xuong_da::song_song::{lbs_chia, lbs_song_song, phap_chia, phap_song_song};

fn bit(v: &[Vec3]) -> Vec<[u32; 3]> {
    v.iter().map(|p| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]).collect()
}

#[test]
fn v3_nua_cuc_bo_nua_ngau_nhien() {
    let (dinh, tam, da, ma) = chung_lbs::luoi_gia(300, 4);
    let n = dinh.len();
    let mut g = chung_lbs::Ngau(12345);
    // nua dau cuc bo, nua sau ngau nhien toan luoi (xuyen lat), vai tam giac suy bien
    let m = tam.len() / 2;
    let mut t: Vec<[u32; 3]> = tam.iter().enumerate().map(|(i, a)| if i < m { *a } else { [0; 3].map(|_| g.n(n) as u32) }).collect();
    t[5] = [7, 7, 9];
    t[m + 3] = [n as u32 - 1; 3];
    let ke = ke_tam(n, &t);
    let _ = luoi_cuc_bo(&ke);
    let (mut d1, mut p1) = (vec![Vec3::ZERO; n], vec![Vec3::ZERO; n]);
    xuong_da::lbs::lbs_csr(&da, &ma, &dinh, &mut d1);
    phap_tuyen_gather(&d1, &t, &ke, &mut p1);
    for k in [1usize, 2, 3, 8, 24] {
        let (mut d, mut p, mut mat) = (vec![Vec3::NAN; n], vec![Vec3::NAN; n], Vec::new());
        lbs_chia(&da, &ma, &dinh, &mut d, k);
        phap_chia(&d, &t, &ke, &mut mat, &mut p, k);
        assert!(bit(&d) == bit(&d1), "dinh {k} khoi");
        assert!(bit(&p) == bit(&p1), "phap {k} khoi");
        let (mut d, mut p) = (vec![Vec3::NAN; n], vec![Vec3::NAN; n]);
        lbs_song_song(&da, &ma, &dinh, &mut d, k);
        phap_song_song(&d, &t, &ke, &mut mat, &mut p, k);
        assert!(bit(&d) == bit(&d1) && bit(&p) == bit(&p1), "cong khai {k} luong");
    }
}
