//! Test của dữ liệu giả + chữ ký cấp crate (không GPU).
use super::*;
use crate::kieu::{chay, doan_gan_nhat, keo_vong, tia, tia_tam_giac, tiep_tuyen, ve_ngoai};
use crate::kieu::{BoVe, Canh, Den, LoaiChuot, MayQuay, NutChuot, SuKienChuot, UngDung, VatLieu};

/// Kiểm bất biến của một `LuoiVe`; trả mô tả lỗi đầu tiên.
fn kiem_luoi(l: &LuoiVe) -> Result<(), String> {
    let n = l.vi_tri.len();
    if n == 0 || l.tam.is_empty() {
        return Err("lưới rỗng".into());
    }
    if l.phap.len() != n || l.uv.as_ref().map(|u| u.len()) != Some(n) {
        return Err(format!("độ dài lệch: {n} vị trí, {} pháp, uv {:?}", l.phap.len(), l.uv.as_ref().map(|u| u.len())));
    }
    if let Some(i) = l.phap.iter().position(|p| (p.length() - 1.0).abs() > 1e-4) {
        return Err(format!("pháp tuyến {i} không đơn vị: {:?}", l.phap[i]));
    }
    for (k, t) in l.tam.iter().enumerate() {
        if t.iter().any(|&i| i as usize >= n) {
            return Err(format!("tam giác {k} có chỉ số tràn: {t:?}"));
        }
        let [a, b, c] = t.map(|i| l.vi_tri[i as usize]);
        let e = (b - a).cross(c - a);
        if e.length() < 1e-9 {
            return Err(format!("tam giác {k} suy biến"));
        }
        let pt = t.iter().map(|&i| l.phap[i as usize]).sum::<Vec3>();
        if e.dot(pt) <= 0.0 {
            return Err(format!("tam giác {k} quay ngược pháp tuyến"));
        }
    }
    Ok(())
}

#[test]
fn luoi_gia_hop_le_du_5_loai() {
    let ds = luoi_gia();
    assert_eq!(ds.len(), 5);
    for (i, (l, _)) in ds.iter().enumerate() {
        kiem_luoi(l).unwrap_or_else(|e| panic!("vật {i}: {e}"));
    }
    let loai: Vec<_> = ds.iter().map(|(_, v)| std::mem::discriminant(v)).collect();
    for k in 0..5 {
        assert!(!loai[k + 1..].contains(&loai[k]), "vật liệu trùng loại ở vật {k}");
    }
    assert!(matches!(ds[0].1, VatLieu::Don(_)) && ds[0].0.dong);
    assert_eq!(ds, luoi_gia(), "phải tất định");
}

#[test]
fn cau_phap_tuyen_huong_ra_ngoai() {
    let ds = luoi_gia();
    for (l, tam) in [(&ds[1].0, Vec3::new(0.0, 0.3, 0.0)), (&ds[4].0, Vec3::new(0.0, 0.38, 0.24))] {
        assert!(l.vi_tri.iter().zip(&l.phap).all(|(p, n)| (*p - tam).dot(*n) > 0.0));
    }
}

#[test]
fn ong_dinh_cung_thu_tu_voi_luoi_dau() {
    let (vi_tri, phap) = ong_dinh(0.0);
    let ds = luoi_gia();
    assert_eq!((vi_tri, phap), (ds[0].0.vi_tri.clone(), ds[0].0.phap.clone()));
    let (sau, _) = ong_dinh(0.5);
    assert_ne!(sau, ds[0].0.vi_tri, "ống phải nhấp nhô theo thời gian");
}

#[test]
fn ung_dung_gia_chay_3_khung() {
    let mut u = UngDungGia::moi();
    let mut bv = BoVeGia::default();
    for k in 0..3 {
        let c = u.khung(1.0 / 60.0, &mut bv);
        assert_eq!(c.vat.len(), 5);
        assert_eq!(c.den.len(), 1);
        assert!(c.den[0].bong && c.san && !c.doan.is_empty());
        assert!(c.nen.duong_cu(), "cảnh giả ghim NEN_KIEM_CU (đường cũ)");
        assert_eq!(c.lenh_cam.is_some(), k == 0);
        assert!(c.vat.iter().all(|v| bv.luoi.contains_key(&v.luoi)));
    }
    assert_eq!((bv.so_tai_luoi, bv.so_ghi_dinh), (5, 3));
    assert_eq!(bv.byte_ghi, 3 * 25 * 17 * 24);
    assert!(bv.loi.is_empty(), "{:?}", bv.loi);
    assert!(u.tieu_de().contains("giả"));
    let ctx = egui::Context::default();
    ctx.run_ui(egui::RawInput::default(), |ui| u.giao_dien(ui.ctx())).drop_without_applying_deltas();
}

#[test]
fn bo_ve_gia_bo_qua_loi_goi_sai() {
    let mut bv = BoVeGia::default();
    let a = bv.tai_anh(&anh_gia(16, 8));
    let l = bv.tai_luoi(&luoi_gia()[2].0);
    assert!(a >= 1 && l > a, "id tăng dần từ 1");
    bv.ghi_dinh(99, 0, &[Vec3::ZERO], &[Vec3::Y]);
    bv.ghi_dinh(l, 1000, &[Vec3::ZERO], &[Vec3::Y]);
    bv.ghi_dinh(l, 0, &[Vec3::ZERO], &[]);
    bv.bo(l);
    bv.bo(l);
    bv.bo_anh(a);
    assert_eq!((bv.loi.len(), bv.byte_ghi), (4, 0));
    assert!(bv.luoi.is_empty() && bv.anh.is_empty());
}

#[test]
fn anh_gia_ban_co() {
    let a = anh_gia(32, 16);
    assert_eq!(a.dl.len(), 32 * 16 * 4);
    assert_eq!((a.dl[0], a.dl[8 * 4], a.dl[3]), (230, 40, 255));
}

#[test]
fn ham_cap_crate_khong_panic() {
    // `chay` thật (XEM-1.4) mở cửa sổ → không gọi trong test; chỉ giữ kiểm chữ ký.
    let _: fn(Box<dyn UngDung>) -> Result<(), String> = chay;
    // `ve_ngoai` thật (XEM-2.1): có GPU → ảnh đúng cỡ; không có GPU → Err rõ ràng, không panic.
    match ve_ngoai(&mut UngDungGia::moi(), 64, 40, &MayQuay::default(), 0.0) {
        Ok(a) => assert_eq!((a.rong, a.cao, a.dl.len()), (64, 40, 64 * 40 * 4)),
        Err(e) => assert!(!e.is_empty()),
    }
}

#[test]
fn than_gia_cua_ham_toan_khong_panic() {
    let may = MayQuay::default();
    let t = tia(&may, Vec2::new(10.0, 10.0), [0, 0, 640, 400]);
    assert!((t.huong.length() - 1.0).abs() < 1e-5);
    let l = &luoi_gia()[1].0;
    let _ = doan_gan_nhat(&t, &[(Vec3::ZERO, Vec3::Y, [1.0; 3])], 5.0, &may, [0, 0, 640, 400]);
    let _ = tia_tam_giac(&t, &l.vi_tri, &l.tam);
    assert_eq!(tiep_tuyen(&l.vi_tri, &l.phap, l.uv.as_deref().unwrap(), &l.tam).len(), l.vi_tri.len());
    assert!(keo_vong(&t, &t, Vec3::ZERO, Vec3::Y).is_finite());
    let mut u = UngDungGia::moi();
    let sk = SuKienChuot { loai: LoaiChuot::Nhan, nut: NutChuot::Trai, px: Vec2::ZERO, vung: [0, 0, 640, 400], may };
    assert!(!u.chuot(t, sk));
    assert_eq!(u.so_chuot, 1);
    let _ = (Canh::default(), Den::default());
}
