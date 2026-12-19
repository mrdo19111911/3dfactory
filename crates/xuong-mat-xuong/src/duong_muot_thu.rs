//! Test làm mượt trên lưới giả: mảng phẳng (đường thẳng) và cầu UV (cung lớn).

use super::*;
use crate::duong::{do_dai, noi_moc};
use crate::kieu::Vec3;
use xuong_mat_hinh::gia::{cau, mang_phang};

fn dai(be: &BeMat, d: &DuongMuot, kin: bool) -> f32 {
    let p: Vec<Vec3> = d.diem.iter().map(|x| be.vi_tri(x)).collect();
    let mut s: f32 = p.windows(2).map(|w| w[0].distance(w[1])).sum();
    if kin {
        s += p[0].distance(p[p.len() - 1]);
    }
    s
}

fn tren_tam(d: &DuongMuot) -> bool {
    d.diem.iter().all(|x| x.bary.iter().all(|&b| b >= -1e-6) && (x.bary.iter().sum::<f32>() - 1.0).abs() < 1e-5)
}

#[test]
fn mang_phang_thanh_doan_thang() {
    let (dinh, tam) = mang_phang(21, 0.005);
    let be = BeMat::moi(&dinh, &tam).unwrap();
    let (a, b) = (0u32, 7 * 21 + 20);
    let (tho, g) = noi_moc("thang", &dinh, &be.ke, &[a, b], false).unwrap();
    let d = lam_muot(&be, &tho, &g).unwrap();
    let that = dinh[a as usize].distance(dinh[b as usize]);
    let (l_tho, l) = (do_dai(&tho, &dinh), dai(&be, &d, false));
    let truc = (dinh[b as usize] - dinh[a as usize]).normalize();
    let lech = d.diem.iter().map(|x| (be.vi_tri(x) - truc * be.vi_tri(x).dot(truc)).length()).fold(0.0, f32::max);
    assert!(tren_tam(&d));
    assert!(l_tho > l && (l / that - 1.0).abs() < 2e-3, "thô {l_tho}, mượt {l}, thẳng {that}");
    assert!(lech < 5e-5, "lệch khỏi đoạn thẳng {lech}");
    let buoc = d.diem.windows(2).map(|w| be.vi_tri(&w[0]).distance(be.vi_tri(&w[1]))).fold(0.0, f32::max);
    assert!(buoc <= BUOC_DUONG * 1.2, "bước {buoc}");
}

#[test]
fn cau_thanh_cung_lon_qua_moc() {
    let r = 0.09;
    let (dinh, tam) = cau(Vec3::ZERO, r, 48, 96);
    let be = BeMat::moi(&dinh, &tam).unwrap();
    // Vòng i (1..=48) đoạn j: chỉ số 1 + (i−1)·96 + j. Ba mốc trên một kinh tuyến lệch, mốc giữa trên xích đạo.
    let v = |i: u32, j: u32| 1 + (i - 1) * 96 + j;
    let moc = [v(10, 3), v(24, 10), v(40, 17)];
    let (tho, g) = noi_moc("cau", &dinh, &be.ke, &moc, false).unwrap();
    let d = lam_muot(&be, &tho, &g).unwrap();
    assert!(tren_tam(&d));
    for (&gi, &m) in d.ghim.iter().zip(&moc) {
        assert!(be.vi_tri(&d.diem[gi]).distance(dinh[m as usize]) < 1e-7);
    }
    let goc = |a: u32, b: u32| dinh[a as usize].normalize().dot(dinh[b as usize].normalize()).clamp(-1.0, 1.0).acos();
    let cung = r * (goc(moc[0], moc[1]) + goc(moc[1], moc[2]));
    let (l_tho, l) = (do_dai(&tho, &dinh), dai(&be, &d, false));
    assert!((l / cung - 1.0).abs() < 0.01, "mượt {l}, cung lớn {cung}, thô {l_tho}");
    assert!(l < l_tho);
    // Mọi điểm gần mặt cầu (lưới đa diện nằm trong cầu, sai lệch cỡ dây cung² / 8R).
    let sai = d.diem.iter().map(|x| r - be.vi_tri(x).length()).fold(0.0, f32::max);
    assert!(sai < 2e-4, "{sai}");
}

#[test]
fn vong_kin_tren_cau() {
    let (dinh, tam) = cau(Vec3::ZERO, 0.05, 24, 48);
    let be = BeMat::moi(&dinh, &tam).unwrap();
    let v = |i: u32, j: u32| 1 + (i - 1) * 48 + j;
    let moc = [v(12, 0), v(12, 12), v(12, 24), v(12, 36)];
    let (tho, g) = noi_moc("vong", &dinh, &be.ke, &moc, true).unwrap();
    let d = lam_muot(&be, &tho, &g).unwrap();
    assert_eq!(d.ghim.len(), 4);
    assert!(tren_tam(&d));
    let l = dai(&be, &d, true);
    // Tổng 4 cung lớn giữa các mốc liên tiếp (khép vòng).
    let goc = |a: u32, b: u32| dinh[a as usize].normalize().dot(dinh[b as usize].normalize()).clamp(-1.0, 1.0).acos();
    let chu_vi: f32 = (0..4).map(|k| 0.05 * goc(moc[k], moc[(k + 1) % 4])).sum();
    assert!((l / chu_vi - 1.0).abs() < 0.01, "{l} vs {chu_vi}");
}

#[test]
fn nep_gap_90_do_day_cung_sat_da() {
    // Mảng 11×11, bước 4 mm, gập 90° quanh x = 20 mm (nửa x > 20 mm dựng đứng theo +z).
    let (mut dinh, tam) = mang_phang(11, 0.004);
    for p in dinh.iter_mut().filter(|p| p.x > 0.0201) {
        *p = Vec3::new(0.02, p.y, p.x - 0.02);
    }
    let be = BeMat::moi(&dinh, &tam).unwrap();
    let (tho, g) = noi_moc("gap", &dinh, &be.ke, &[2 * 11, 8 * 11 + 10], false).unwrap();
    let d = lam_muot(&be, &tho, &g).unwrap();
    for w in d.diem.windows(2) {
        let (a, b) = (be.vi_tri(&w[0]), be.vi_tri(&w[1]));
        let m = (a + b) * 0.5;
        let kc = be.vi_tri(&be.chieu_lan(m, w[0].tam, None)).distance(m);
        assert!(kc <= SAI_DAY_CUNG * 1.01, "{kc} {a} {b}");
        assert!(a.distance(b) <= BUOC_DUONG * 1.001);
    }
    // Trải phẳng: trắc địa = đoạn thẳng từ (0, 8) tới (20 + 20, 32) mm.
    let l: f32 = d.diem.windows(2).map(|w| be.vi_tri(&w[0]).distance(be.vi_tri(&w[1]))).sum();
    let that = Vec3::new(0.04, 0.024, 0.0).length();
    assert!((l / that - 1.0).abs() < 2e-3, "{l} vs {that}");
}

#[test]
fn loi_khi_duong_rong() {
    let (dinh, tam) = mang_phang(3, 0.01);
    let be = BeMat::moi(&dinh, &tam).unwrap();
    let rong = DuongMat::default();
    assert!(tu_chuoi(&be, &rong, &[]).is_err());
    let mot = DuongMat { ten: "1".into(), dinh: vec![4], kin: false };
    assert!(tu_chuoi(&be, &mot, &[1]).is_err());
    assert_eq!(lam_muot(&be, &mot, &[0, 0]).unwrap().diem.len(), 1);
    // Đầu vào hỏng hợp đồng: trả lỗi, không panic.
    let ngoai = DuongMat { ten: "n".into(), dinh: vec![0, 1, 99], kin: false };
    assert!(matches!(lam_muot(&be, &ngoai, &[0, 2]), Err(LoiMat::KichThuoc { .. })));
    let du = DuongMat { ten: "g".into(), dinh: vec![0, 1, 2, 5, 8], kin: false };
    assert!(lam_muot(&be, &du, &[4, 0]).is_err());
    assert!(be.tam_quanh(99).is_empty() && be.tai_dinh(99).is_none());
}

#[test]
fn vi_tri_luoi_ngan_tra_loi() {
    use crate::duong::{do_dai_be_mat, vi_tri_be_mat};
    use crate::kieu::{DuongBeMat, KhopDinh};
    let (dinh, _) = mang_phang(3, 0.01);
    let k = KhopDinh { chi_so: vec![0, 8], trong_so: vec![0.5, 0.5], lech: Vec3::ZERO };
    let d = DuongBeMat { diem: vec![k.clone(), k], ..Default::default() };
    assert_eq!(vi_tri_be_mat(&d, &dinh).unwrap().len(), 2);
    assert!(vi_tri_be_mat(&d, &dinh[..5]).is_err());
    assert!(do_dai_be_mat(&d, &dinh[..5]).is_err());
}
