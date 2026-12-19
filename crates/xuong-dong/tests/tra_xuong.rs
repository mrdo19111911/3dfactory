//! DONG-1.1: tra xương theo TenVrm — thiếu bắt buộc → ThieuXuong nêu đúng tên; tuỳ chọn → None;
//! so golden `chi_so`, `dau_nghi` trên khung nhúng trong `vang/dong/xoay.npz`.

use xuong_dong::gia::khung_gia;
use xuong_dong::kieu::*;
use xuong_kieu::kieu::{LopXuong, Mat4, Xuong};

#[test]
fn du_xuong_tra_dung() {
    let k = khung_gia(0, true, &[]);
    let co: Vec<TenVrm> = k.ten_vrm.iter().map(|(t, _)| *t).collect();
    assert!(co.len() >= 50, "khung giả có ngón phải có ≥ 50 xương VRM");
    for &t in &co {
        let i = k.vrm_xuong(t).unwrap();
        assert_eq!(chi_so(&k, t, true), Ok(Some(i)));
        assert_eq!(chi_so(&k, t, false), Ok(Some(i)));
        assert_eq!(bat(&k, t), Ok(i));
        assert_eq!(tuy(&k, t), Some(i));
    }
    assert_eq!(can(&k, &co, "thu"), Ok(()));
    assert_eq!(can(&k, &[], "rong"), Ok(()));
}

#[test]
fn thieu_xuong_bao_dung_ten() {
    let bo = [TenVrm::LeftToes, TenVrm::RightShoulder, TenVrm::Neck];
    let k = khung_gia(1, false, &bo);
    assert_eq!(chi_so(&k, TenVrm::LeftToes, true), Err(LoiDong::ThieuXuong(vec![TenVrm::LeftToes])));
    assert_eq!(chi_so(&k, TenVrm::LeftToes, false), Ok(None));
    assert_eq!(bat(&k, TenVrm::Neck), Err(LoiDong::ThieuXuong(vec![TenVrm::Neck])));
    assert_eq!(tuy(&k, TenVrm::RightShoulder), None);
    assert_eq!(tuy(&k, TenVrm::LeftIndexProximal), None, "khung không ngón");
    assert!(bat(&k, TenVrm::Hips).is_ok());
    // can: nêu ĐỦ các tên thiếu, theo thứ tự danh sách hỏi.
    let ds = [TenVrm::Hips, TenVrm::RightShoulder, TenVrm::Spine, TenVrm::LeftToes, TenVrm::LeftThumbProximal];
    let e = can(&k, &ds, "di_bo").unwrap_err();
    assert_eq!(e, LoiDong::ThieuXuong(vec![TenVrm::RightShoulder, TenVrm::LeftToes, TenVrm::LeftThumbProximal]));
    let chu = e.to_string();
    assert!(chu.contains("rightShoulder") && chu.contains("leftToes") && !chu.contains("hips"), "{chu}");
    // Khung rỗng: thiếu mọi thứ.
    let r = BoKhung::rong();
    assert_eq!(can(&r, &[TenVrm::Hips], "x"), Err(LoiDong::ThieuXuong(vec![TenVrm::Hips])));
}

#[test]
fn theo_ben_doi_dung() {
    assert_eq!(theo_ben(Ben::Trai, TenVrm::LeftUpperArm), TenVrm::LeftUpperArm);
    assert_eq!(theo_ben(Ben::Phai, TenVrm::LeftUpperArm), TenVrm::RightUpperArm);
    assert_eq!(theo_ben(Ben::Phai, TenVrm::Hips), TenVrm::Hips);
}

/// Dựng BoKhung từ khung golden `vao.<ca>.khung.*`.
fn khung_vang(v: &xuong_vang::kieu::Vang, ca: &str) -> BoKhung {
    let p = format!("vao.{ca}.khung.");
    let g = |s: &str| format!("{p}{s}");
    let (ten, cha) = (v.chuoi(&g("ten")).unwrap(), v.i64(&g("cha")).unwrap());
    let (nghi, dai) = (v.f64(&g("nghi")).unwrap(), v.f64(&g("dai")).unwrap());
    let xuong = (0..ten.len())
        .map(|i| {
            let mut a = [0f32; 16];
            a.iter_mut().zip(&nghi[16 * i..16 * i + 16]).for_each(|(o, x)| *o = *x as f32);
            Xuong {
                ten: ten[i].clone(),
                cha: (cha[i] >= 0).then(|| cha[i] as usize),
                nghi: Mat4::from_cols_array(&a).transpose(),
                dai: dai[i] as f32,
                lop: LopXuong::Chinh,
            }
        })
        .collect();
    let (vt, vx) = (v.chuoi(&g("vrm_ten")).unwrap(), v.i64(&g("vrm_xuong")).unwrap());
    let ten_vrm = vt.iter().zip(&vx).map(|(t, i)| (TenVrm::tu_ten(t).expect(t), *i as usize)).collect();
    BoKhung::moi(xuong, ten_vrm).unwrap()
}

#[test]
fn vang_chi_so_dau_nghi() {
    let v = xuong_vang::nap::nap("dong", "xoay").unwrap().expect("thiếu golden vang/dong/xoay.npz");
    for ca in ["h0_ngon", "h1_ngon", "h0_thieu"] {
        let k = khung_vang(&v, ca);
        let ten = v.chuoi(&format!("vao.{ca}.chi_so.ten_vrm")).unwrap();
        let kq = v.i64(&format!("ra.{ca}.chi_so.ket_qua")).unwrap();
        let dau = v.f64(&format!("ra.{ca}.dau_nghi")).unwrap();
        let mut m: f64 = 0.0;
        for (j, t) in ten.iter().enumerate() {
            match TenVrm::tu_ten(t) {
                Some(tv) => {
                    let i = bat(&k, tv).unwrap();
                    assert_eq!(i as i64, kq[j], "{ca} {t}");
                    let d = dau_nghi(&k, i) - V3::new(dau[3 * j], dau[3 * j + 1], dau[3 * j + 2]);
                    m = m.max(d.abs().max_element());
                }
                None => assert_eq!(kq[j], -1, "{ca} {t}: tên lạ phải là -1"),
            }
        }
        // Tên VRM chuẩn mà khung không có → tuỳ chọn None, bắt buộc lỗi đúng tên.
        for t in TenVrm::TAT_CA.into_iter().filter(|t| !ten.iter().any(|s| s == t.ten())) {
            assert_eq!(tuy(&k, t), None);
            assert_eq!(bat(&k, t), Err(LoiDong::ThieuXuong(vec![t])));
        }
        println!("{ca}: chi_so khớp {} tên; dau_nghi lệch max = {m:e} (nghỉ ép f32)", ten.len());
        assert!(m <= 2e-5);
    }
}
