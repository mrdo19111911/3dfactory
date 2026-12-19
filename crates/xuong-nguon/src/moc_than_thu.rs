//! Test NGUON-7.2 trên Antonia (golden `luoi_nghi` cho đường dẫn): đủ 13; trái/phải đối xứng ≤ 1 mm, mốc giữa
//! |x| ≤ 1 mm; cách đỉnh da gần nhất ≤ 5 mm; thứ tự độ cao hợp lý; kéo mọi thanh tối đa thì mốc đi theo lưới.

use super::*;
use crate::doi_truc;
use crate::gia::{ncm_gia, ncm_gia_rigify};
use crate::kieu::MayHinh;
use crate::thanh::vang::{antonia, nap_vang};
use glam::Vec3;

fn gan_nhat(p: Vec3, luoi: &[Vec3]) -> f32 {
    luoi.iter().map(|q| q.distance(p)).fold(f32::INFINITY, f32::min)
}

#[test]
fn loi_ro_khi_thieu_xuong() {
    assert!(matches!(moc_than(&ncm_gia()), Err(LoiNguon::TenLa { loai: "xương", .. })));
    assert!(matches!(moc_than(&ncm_gia_rigify()), Err(LoiNguon::TenLa { loai: "xương", .. })));
    let mut k = ncm_gia();
    k.xuong = None;
    assert!(matches!(moc_than(&k), Err(LoiNguon::KhongCoXuong(_))));
}

#[test]
fn antonia_13_moc() {
    let Some(v) = nap_vang("luoi_nghi") else { return };
    let nv = antonia(&v);
    let moc = moc_than(&nv).unwrap();
    assert_eq!(moc.len(), 13);
    let mut luoi = Vec::new();
    let p: Vec<glam::DVec3> = nv.nen[nv.kieu_mac_dinh].iter().map(|q| glam::DVec3::from_array(q.map(f64::from))).collect();
    doi_truc::nhieu_diem(&p, &mut luoi);
    let vt: Vec<Vec3> = moc
        .iter()
        .map(|m| {
            m.khop.kiem(luoi.len()).unwrap();
            m.khop.vi_tri(&luoi)
        })
        .collect();
    for ((m, ten), q) in moc.iter().zip(TEN_MOC_THAN).zip(&vt) {
        assert_eq!(m.ten, ten);
        let d = gan_nhat(*q, &luoi);
        println!("{ten:>9}: glTF ({:+.4}, {:.4}, {:+.4})  đỉnh {:?}  cách da {:.2} mm", q.x, q.y, q.z, m.khop.chi_so, d * 1e3);
        assert!(d <= 5e-3, "{ten}: cách da {d}");
    }
    let guong = |q: Vec3| Vec3::new(-q.x, q.y, q.z);
    for (l, r) in [(1, 2), (4, 5), (9, 10), (11, 12)] {
        let lech = vt[l].distance(guong(vt[r]));
        println!("đối xứng {}/{}: {:.3} mm", TEN_MOC_THAN[l], TEN_MOC_THAN[r], lech * 1e3);
        assert!(lech <= 1e-3 && vt[l].x > 0.0, "{}: lệch đối xứng {lech}", TEN_MOC_THAN[l]);
    }
    for g in [0, 3, 6, 7, 8] {
        assert!(vt[g].x.abs() <= 1e-3, "{}: x = {}", TEN_MOC_THAN[g], vt[g].x);
    }
    let y = |i: usize| vt[i].y;
    assert!(y(0) > y(1) && y(1) > y(4) && y(0) > y(3) && y(3) > y(6), "độ cao đầu/cổ/vai/ngực");
    assert!(y(6) > y(7) && y(7) > y(8) && y(8) > y(9) && y(9) > y(11), "độ cao ngực/eo/hông/gối/mắt cá");
    assert!(vt[6].z > 0.0 && vt[7].z > 0.0 && vt[9].z > 0.0 && vt[3].z < 0.0, "trước = +z, gáy ở sau");

    // Đi theo thanh trượt: kéo mọi thanh tới lon_nhat, mốc = tổ hợp đỉnh lưới mới, vẫn trên da.
    let mut may = MayHinh::moi(nv.clone());
    for (k, &x) in nv.thanh.lon_nhat.iter().enumerate() {
        may.dat_thanh(k, x);
    }
    let mut moi = Vec::new();
    doi_truc::nhieu_diem(may.luoi_nghi_py_ref(), &mut moi);
    let mut so_doi = 0;
    for (m, q) in moc.iter().zip(&vt) {
        let q2 = m.khop.vi_tri(&moi);
        let can = m.khop.chi_so.iter().zip(&m.khop.trong_so).fold(Vec3::ZERO, |s, (&i, &w)| s + moi[i as usize] * w);
        assert!(q2.abs_diff_eq(can, 1e-6) && gan_nhat(q2, &moi) <= 5e-3, "{}", m.ten);
        so_doi += usize::from(q2.distance(*q) > 1e-3);
    }
    println!("kéo mọi thanh tối đa: {so_doi}/13 mốc dời > 1 mm, vẫn trên da");
    assert!(so_doi >= 10);
}

/// Eo/hông đúng giải phẫu, tiêu chí chỉ theo tỉ lệ thân (không hằng số riêng của model):
/// eo là cực tiểu bề rộng THẬT (thiết diện cắt cạnh, so với mức ±2 % H hai phía), hông là cực đại; cả hai nằm
/// trong vùng tìm, không dính biên; eo − hông trong [0,10; 0,25]·H; hông/eo ≥ 1,1; mỗi thiết diện ≥ 16 giao điểm.
#[test]
fn antonia_eo_hong_giai_phau() {
    let Some(v) = nap_vang("luoi_nghi") else { return };
    let dl = dung_dl(&antonia(&v)).unwrap();
    let than = dl.bo(&["goc", "spine.001", "spine.002", "spine.003"]).unwrap();
    let (nz, bo) = nguc_va_bo(&dl, &than).unwrap();
    let (eo, hong) = eo_hong(&dl, &bo, nz).unwrap();
    let (lo, hi) = dl.p.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| (a.min(q.z), b.max(q.z)));
    let h = hi - lo;
    let td = lat::ThietDien::moi(&dl.p, &dl.tam, |i| dl.thuoc(i, &bo));
    let rong = |z: f64| td.cat(z).0;
    let (zh, zg) = (dl.dau("thigh.L").unwrap().z, dl.dau("shin.L").unwrap().z);
    println!("cao {h:.3}; khớp háng {zh:.3}; ngực {nz:.3}");
    for z in (0..=30).map(|k| zh - 0.2 + 0.02 * k as f64) {
        println!("  z {z:.3}: rộng {:.4} ({} giao)", rong(z), td.cat(z).1);
    }
    println!("eo z {:.4} ({:.3} H) rộng {:.4}; hông z {:.4} ({:.3} H) rộng {:.4}", eo.z, (eo.z - lo) / h, eo.rong, hong.z, (hong.z - lo) / h, hong.rong);
    let d = 0.02 * h;
    assert!(rong(eo.z) <= rong(eo.z - d) && rong(eo.z) <= rong(eo.z + d), "eo không phải cực tiểu");
    assert!(rong(hong.z) >= rong(hong.z - d) && rong(hong.z) >= rong(hong.z + d), "hông không phải cực đại");
    let bien = lat::BUOC * h * 1.5;
    assert!(eo.z > zh + bien && eo.z < nz - bien, "eo dính biên vùng tìm");
    assert!(hong.z > zh - DUOI_HANG * (zh - zg) + bien, "hông dính biên dưới");
    let k = (eo.z - hong.z) / h;
    assert!((0.10..=0.25).contains(&k), "eo − hông = {k:.3} H");
    assert!(hong.rong >= 1.1 * eo.rong && eo.so >= 16 && hong.so >= 16);
    let moc = moc_than(&antonia(&v)).unwrap();
    let z_moc = |i: usize| moc[i].khop.chi_so.iter().zip(&moc[i].khop.trong_so).map(|(&j, &w)| dl.p[j as usize].z * f64::from(w)).sum::<f64>();
    assert!((z_moc(7) - eo.z).abs() <= LAT && (z_moc(8) - hong.z).abs() <= LAT, "mốc lệch mức thiết diện");
}
