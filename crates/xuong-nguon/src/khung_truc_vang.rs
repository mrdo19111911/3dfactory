//! Golden NGUON-4.3: `vang/nguon/khung.npz` — nghi/dai ≤ 1e-9 (Antonia hạ tay 0°/45° từ dau_duoi của chính Rust
//! và 4 ca suy biến), luat/dau_z bằng tuyệt đối, x_gap ≤ 1e-9 (NaN ở luật 4 ↔ None). Đối xứng X trái = −G·X phải
//! (G = diag(−1,1,1)) ≤ 1e-6 chỉ ở hạ tay 0°; ở 45° Python cũng lệch ~1e-4 nên chỉ chặn ≤ 2e-4 và in ra.

use super::*;
use crate::khung_luat::vang::{cha_opt, dau_duoi_antonia, dvec3, nap_khung};
use xuong_vang::kieu::{BaoCao, Nguong, Vang};
use xuong_vang::{nguong, so};

/// So nghi/dai/luat/x_gap/dau_z của một ca với `ra.<ca>.*`.
fn so_ca(bc: &mut BaoCao, v: &Vang, ca: &str, kn: &KhungNghi, lt: &[LuatTruc]) {
    let n = Nguong::tuyet_doi(nguong::F64_CHAT);
    let r = |s: &str| format!("ra.{ca}.{s}");
    let nghi: Vec<f64> = kn.nghi.iter().flat_map(|m| m.transpose().to_cols_array()).collect();
    bc.them(so::so_so(&r("nghi"), &nghi, &v.f64(&r("nghi")).unwrap(), n));
    bc.them(so::so_so(&r("dai"), &kn.dai, &v.f64(&r("dai")).unwrap(), n));
    let luat: Vec<i64> = lt.iter().map(|l| l.luat as i64).collect();
    bc.them(so::so_nguyen(&r("luat"), &luat, &v.i64(&r("luat")).unwrap()));
    let dau_z: Vec<i64> = lt.iter().map(|l| l.dau_z as i64).collect();
    bc.them(so::so_nguyen(&r("dau_z"), &dau_z, &v.i64(&r("dau_z")).unwrap()));
    let xv = v.f64(&r("x_gap")).unwrap();
    assert_eq!(xv.len(), 3 * lt.len(), "{ca}: độ dài x_gap");
    let (mut thuc, mut vang) = (Vec::new(), Vec::new());
    for (l, g) in lt.iter().zip(xv.chunks(3)) {
        match l.x_gap {
            Some(x) => {
                thuc.extend(x.to_array());
                vang.extend_from_slice(g);
            }
            None => assert!(g.iter().all(|x| x.is_nan()), "{ca}: Rust không có X nhưng golden có {g:?}"),
        }
    }
    bc.them(so::so_so(&r("x_gap (bỏ NaN)"), &thuc, &vang, n));
}

#[test]
fn vang_antonia() {
    let Some(v) = nap_khung() else { return };
    let mut bc = BaoCao::moi("nguon/khung dung_nghi Antonia");
    for h in [0, 45] {
        let (cha, dd) = dau_duoi_antonia(&v, h);
        let (kn, lt) = dung_nghi_chi_tiet(&cha, &dd.dau, &dd.duoi).unwrap();
        so_ca(&mut bc, &v, &format!("antonia_h{h}"), &kn, &lt);
        let dem = |l: u8| lt.iter().filter(|x| x.luat == l).count();
        let dao = lt.iter().filter(|x| x.dau_z == -1).count();
        println!("h{h}: luật 1/2/3/4 = {}/{}/{}/{}, đảo Z {dao}", dem(1), dem(2), dem(3), dem(4));
        let lech = doi_xung(&v.chuoi(&format!("vao.antonia_h{h}.ten")).unwrap(), &kn);
        println!("h{h}: đối xứng X trái vs −G·X phải lệch {lech:.3e}");
        assert!(lech <= if h == 0 { 1e-6 } else { 2e-4 }, "đối xứng h{h} lệch {lech:.3e}");
    }
    bc.kiem();
}

/// max |X_trái − (−G·X_phải)| trên mọi cặp tên ".L"/".R" (G = diag(−1,1,1) ⇒ −G·X = (x, −y, −z)).
fn doi_xung(ten: &[String], kn: &KhungNghi) -> f64 {
    let mut lech: f64 = 0.0;
    for (i, t) in ten.iter().enumerate() {
        let Some(goc) = t.strip_suffix(".L") else { continue };
        let Some(j) = ten.iter().position(|u| *u == format!("{goc}.R")) else { continue };
        let (xl, xr) = (kn.nghi[i].x_axis.truncate(), kn.nghi[j].x_axis.truncate());
        lech = lech.max((xl - DVec3::new(xr.x, -xr.y, -xr.z)).abs().max_element());
    }
    lech
}

#[test]
fn vang_suy_bien() {
    let Some(v) = nap_khung() else { return };
    let mut bc = BaoCao::moi("nguon/khung dung_nghi suy biến");
    for ca in ["thang", "song_song", "khong_cha", "truc_trung"] {
        let k = |s: &str| format!("vao.suy_bien.{ca}.{s}");
        let (kn, lt) = dung_nghi_chi_tiet(&cha_opt(&v, &k("cha")), &dvec3(&v, &k("dau")), &dvec3(&v, &k("duoi"))).unwrap();
        so_ca(&mut bc, &v, &format!("suy_bien.{ca}"), &kn, &lt);
    }
    bc.kiem();
}

#[test]
fn thu_loi_va_truc_phu_trung() {
    let a = DVec3::ZERO;
    assert!(khung_tu_dau_duoi_d(a, a, TRUOC).is_err());
    // Xương dọc −y: trục phụ trùng → dùng X; ma trận trực chuẩn, Y đúng hướng.
    let m = khung_tu_dau_duoi_d(a, DVec3::new(0.0, -2.0, 0.0), TRUOC).unwrap();
    assert_eq!(m.y_axis.truncate(), DVec3::new(0.0, -1.0, 0.0));
    assert_eq!(m.z_axis.truncate(), DVec3::X);
    assert!((m.x_axis.truncate().cross(m.y_axis.truncate()) - m.z_axis.truncate()).length() < 1e-15);
    // Cha sau con, sai độ dài → lỗi, không panic.
    assert!(dung_nghi(&[Some(1), None], &[a, a], &[DVec3::Z, DVec3::Z]).is_err());
    assert!(dung_nghi(&[None], &[a, a], &[DVec3::Z]).is_err());
}
