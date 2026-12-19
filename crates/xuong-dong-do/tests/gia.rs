//! Test DONG-0.3: dữ liệu giả của `xuong-dong-do` có đúng lỗi đã hứa (tự tính bằng FK f32 của lõi).

use glam::Mat4;
use xuong_dong::gia::khung_gia;
use xuong_dong_do::gia::*;
use xuong_dong_do::kieu::*;
use xuong_kieu::kieu::the_gioi_chuyen_dong;

fn fk(k: &BoKhung, cd: &ChuyenDong) -> Vec<Mat4> {
    cd.kiem(k).unwrap();
    let mut tg = Vec::new();
    the_gioi_chuyen_dong(k, cd, &mut tg);
    tg
}

fn dau(tg: &[Mat4], cd: &ChuyenDong, f: usize, i: usize) -> V3 {
    tg[cd.o(f, i)].w_axis.truncate().as_dvec3()
}

#[test]
fn truot_dung_30_mm() {
    for k in [khung_gia(0, true, &[]), khung_gia(9, false, &[TenVrm::LeftToes])] {
        let n = 21;
        let r = ra_truot_gia(&k, n);
        let tg = fk(&k, &r.cd);
        let (chan, mui) = (k.vrm_xuong(TenVrm::LeftFoot).unwrap(), k.vrm_xuong(TenVrm::RightFoot).unwrap());
        let d = dau(&tg, &r.cd, n - 1, chan) - dau(&tg, &r.cd, 0, chan);
        let ngang = (d.x * d.x + d.z * d.z).sqrt();
        assert!((ngang - TRUOT_M).abs() <= 2e-6 && d.y.abs() <= 2e-6, "dời {d:?}");
        assert!((dau(&tg, &r.cd, 0, chan) - k.dau(chan).as_dvec3()).length() <= 2e-6);
        assert!((dau(&tg, &r.cd, n - 1, mui) - dau(&tg, &r.cd, 0, mui)).length() <= 2e-6, "chân phải đứng yên");
        if let Some(t) = k.vrm_xuong(TenVrm::LeftToes) {
            let dt = dau(&tg, &r.cd, n - 1, t) - dau(&tg, &r.cd, 0, t);
            assert!((dt - d).length() <= 2e-6, "ngón đi theo bàn chân");
        }
        let trai: Vec<_> = r.cham.iter().filter(|c| c.ben == Ben::Trai).collect();
        assert!(trai.iter().all(|c| c.tu == 0 && c.den == n - 1));
        assert_eq!(trai.len(), if k.vrm_xuong(TenVrm::LeftToes).is_some() { 3 } else { 2 });
    }
}

#[test]
fn chim_dung_5_mm_va_gai_mot_khung() {
    let k = khung_gia(3, true, &[]);
    let r = ra_chim_gia(&k, 10);
    let tg = fk(&k, &r.cd);
    for i in 0..k.so_xuong() {
        for f in 0..10 {
            let d = dau(&tg, &r.cd, f, i) - k.dau(i).as_dvec3();
            assert!((d - V3::new(0.0, -CHIM_M, 0.0)).length() <= 2e-6);
        }
    }
    assert_eq!(r.cham.len(), 6);
    let r = ra_gai_gia(&k, 11);
    let tg = fk(&k, &r.cd);
    let h = k.vrm_xuong(TenVrm::Hips).unwrap();
    for f in 0..11 {
        let dy = dau(&tg, &r.cd, f, h).y - k.dau(h).y as f64;
        let mong = if f == 5 { GAI_M } else { 0.0 };
        assert!((dy - mong).abs() <= 2e-6, "khung {f}: {dy}");
    }
}

#[test]
fn doi_xung_va_ban_lech_5_mm() {
    let k = khung_gia(6, true, &[]);
    let n = 16;
    for (lech, mong) in [(0.0, 0.0), (LECH_DOI_XUNG_M, LECH_DOI_XUNG_M)] {
        let r = ra_doi_xung_gia(&k, n, lech);
        let tg = fk(&k, &r.cd);
        let mut lon_nhat: f64 = 0.0;
        let mut nho_nhat = f64::MAX;
        for (t, i) in k.ten_vrm.iter().filter(|(t, _)| t.ben() == Some(Ben::Trai)) {
            let Some(j) = k.vrm_xuong(t.doi_ben()) else { continue };
            let canh_tay = [TenVrm::LeftUpperArm, TenVrm::LeftLowerArm, TenVrm::LeftHand].contains(t)
                || t.chi_so() >= TenVrm::LeftThumbMetacarpal.chi_so();
            for f in 0..n {
                let e = (phan_chieu(dau(&tg, &r.cd, f, *i)) - dau(&tg, &r.cd, f, j)).length();
                lon_nhat = lon_nhat.max(e);
                if canh_tay {
                    nho_nhat = nho_nhat.min(e);
                }
            }
        }
        assert!((lon_nhat - mong).abs() <= 1e-5, "lệch {lech}: lớn nhất {lon_nhat}");
        if lech > 0.0 {
            assert!((nho_nhat - mong).abs() <= 1e-5, "cả cánh tay phải lệch đúng 5 mm: {nho_nhat}");
        }
        let i = k.vrm_xuong(TenVrm::LeftHand).unwrap();
        assert!((dau(&tg, &r.cd, n / 4, i) - k.dau(i).as_dvec3()).length() > 0.05, "tay phải thật sự vung");
    }
}

#[test]
fn nghi_khong_cham() {
    let k = khung_gia(0, false, &[]);
    let r = ra_nghi_gia(&k, 4);
    assert!(r.cham.is_empty() && r.cd.so_khung == 4);
    assert_eq!(cham_ca_clip(&k, Ben::Phai, 4).len(), 3);
}
