//! G5 — tóc/áo theo người (LBS cứng ở bước vẽ, `ung_dung_theo.rs`) + da của tầng Toc/Vai (`du_lieu.da_luoi`).
//! Nguồn giả: người giả VRM (`xuong_vrm::gia::nhan_vat_a`) + tóc/áo giả. `#[ignore]`: Antonia thật + `bo_cong_so` +
//! một kiểu tóc ở một khung `di_bo` (đo ms/khung bản debug, kc áo–thân).
#[path = "gd_7_chung/mod.rs"]
mod gd_7_chung;

use gd_7_chung::*;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use xuong_app::gia_ghep::MayNguoiCoDinh;
use xuong_app::kieu::*;
use xuong_app::kieu_ghep::{DuLieuTang, NguonGhep};
use xuong_app::ung_dung::UngDungXuong;
use xuong_app::ung_dung_theo::tao_dang;
use xuong_kieu::kieu::{lbs_dinh, Da, Mat4, Quat, TenVrm, Vec3};
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;

/// `da_luoi` hợp lệ: một `Da` mỗi lưới, đủ đỉnh, không hàng rỗng, Σw = 1, xương trong khung.
fn kiem_da(kq: &KetQuaTang, so_xuong: usize) -> Arc<Vec<Option<Da>>> {
    let da = kq.du_lieu.da_luoi.clone().expect("thiếu da_luoi");
    assert_eq!(da.len(), kq.luoi.len());
    for (l, d) in kq.luoi.iter().zip(da.iter()) {
        let d = d.as_ref().expect("lưới không có da");
        assert_eq!(d.so_dinh(), l.vi_tri.len());
        for i in 0..d.so_dinh() {
            let (xs, ws) = d.hang(i);
            assert!(!xs.is_empty(), "hàng {i} rỗng");
            assert!((ws.iter().sum::<f32>() - 1.0).abs() < 1e-3, "hàng {i}: Σw = {}", ws.iter().sum::<f32>());
            assert!(xs.iter().all(|&b| (b as usize) < so_xuong));
        }
    }
    da
}

#[test]
fn tao_dang_mot_xuong_dung_ma_tran() {
    let l = LuoiVe { vi_tri: vec![Vec3::X, Vec3::Y, Vec3::Z], phap: vec![Vec3::Z; 3], uv: None, tam: vec![[0, 1, 2]], dong: false };
    let da = Da { con_tro: vec![0, 1, 2, 3], xuong: vec![1; 3], trong_so: vec![1.0; 3] };
    let goc = KetQuaTang {
        tang: Some(TangId::Toc),
        the_he: 3,
        luoi: vec![l.clone()],
        du_lieu: DuLieuTang { da_luoi: Some(Arc::new(vec![Some(da)])), ..Default::default() },
        ..Default::default()
    };
    let m = Mat4::from_rotation_translation(Quat::from_rotation_y(0.7), Vec3::new(0.1, 0.2, 0.3));
    let kq = tao_dang(&goc, &[Mat4::IDENTITY, m], 9);
    assert_eq!(kq.the_he, 9);
    let r = &kq.luoi[0];
    for i in 0..3 {
        assert!((r.vi_tri[i] - m.transform_point3(l.vi_tri[i])).length() < 1e-6);
        assert!((r.phap[i] - m.transform_vector3(Vec3::Z)).length() < 1e-6);
    }
    assert_eq!(r.tam, l.tam);
    // không da → giữ nguyên lưới, chỉ đổi thế hệ
    let tron = KetQuaTang { du_lieu: DuLieuTang::default(), ..goc.clone() };
    assert_eq!(tao_dang(&tron, &[Mat4::IDENTITY, m], 9).luoi, tron.luoi);
}

fn ban_tao_dang(u: &UngDungXuong) -> BTreeMap<TangId, KetQuaTang> {
    let mut moi = BTreeMap::from([(TangId::Dong, u.kho[&TangId::Dong].clone())]);
    u.tao_dang_toc_vai(&mut moi);
    moi
}

#[test]
fn toc_ao_theo_xuong_khi_xoay() {
    let nv = xuong_vrm::gia::nhan_vat_a();
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(nv.clone())), "người giả VRM"), None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some("toc_gia_vua".into()) }, Lenh::MacDo { id: "tay_ao_gia".into(), mac: true }]);
    k.on_dinh(&mut u);
    let so_xuong = nv.khung.xuong.len();
    let head = nv.khung.vrm_xuong(TenVrm::Head).unwrap();
    let da_toc = kiem_da(&u.kho[&TangId::Toc], so_xuong);
    assert!(da_toc[0].as_ref().unwrap().xuong.iter().all(|&b| b as usize == head), "tóc phải theo đúng Head");
    kiem_da(&u.kho[&TangId::Vai], so_xuong);
    // không clip, không xoay → cảnh giữ đúng lưới nghỉ của kho
    for t in [TangId::Toc, TangId::Vai] {
        assert_eq!(u.canh.the_he_tang(t), Some(u.kho[&t].the_he), "{t:?}");
        assert!(!ban_tao_dang(&u).contains_key(&t));
    }
    let (toc0, ao0) = (u.kho[&TangId::Toc].luoi[0].clone(), u.kho[&TangId::Vai].luoi[0].clone());
    let tay = nv.khung.vrm_xuong(TenVrm::LeftUpperArm).unwrap();
    let xoay = |b: usize, q: Quat| Lenh::XoayXuong { xuong: nv.khung.xuong[b].ten.clone(), cu: None, moi: Some(q) };
    u.xu_ly(&[xoay(head, Quat::from_rotation_x(0.5)), xoay(tay, Quat::from_rotation_z(0.8))]);
    k.on_dinh(&mut u);
    let mtd = u.kho[&TangId::Dong].du_lieu.ma_tran_da.clone().unwrap();
    assert!(u.canh.the_he_tang(TangId::Toc) > Some(u.kho[&TangId::Toc].the_he), "bản tạo dáng phải lên cảnh");
    assert_eq!(u.kho[&TangId::Toc].luoi[0], toc0, "kho giữ lưới nghỉ");
    let moi = ban_tao_dang(&u);
    let toc = &moi[&TangId::Toc].luoi[0];
    let mut dich = 0.0f32;
    for (p, q) in toc.vi_tri.iter().zip(&toc0.vi_tri) {
        assert!((*p - mtd[head].transform_point3(*q)).length() < 1e-5);
        dich = dich.max((*p - *q).length());
    }
    assert!(dich > 1e-3, "tóc phải dời khi đầu xoay ({dich})");
    let ao = &moi[&TangId::Vai].luoi[0];
    let mut mong = Vec::new();
    lbs_dinh(&ao0.vi_tri, u.kho[&TangId::Vai].du_lieu.da_luoi.as_ref().unwrap()[0].as_ref().unwrap(), &mtd, &mut mong);
    assert!(lech(&ao.vi_tri, &mong) < 1e-6);
    assert!(lech(&ao.vi_tri, &ao0.vi_tri) > 1e-3, "áo phải dời khi tay xoay");
    assert!(ao.phap.iter().all(|n| (n.length() - 1.0).abs() < 1e-3));
    // hoàn tác hết xoay → cảnh nhận lại lưới nghỉ
    while !u.du_an.xoay_tay.is_empty() {
        assert!(u.hoan_tac());
    }
    k.on_dinh(&mut u);
    let moi = ban_tao_dang(&u);
    assert_eq!(moi[&TangId::Toc].luoi, u.kho[&TangId::Toc].luoi);
    assert_eq!(moi[&TangId::Vai].luoi, u.kho[&TangId::Vai].luoi);
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

/// Chờ tính xong (hạn dài: mặc áo thật ~1 phút ở debug) rồi chạy 2 khung.
fn cho(u: &mut UngDungXuong, k: &mut Khung) {
    assert!(u.cho_tinh_xong(Duration::from_secs(900)), "không xong; lỗi: {:?}", u.nhat_ky.xem());
    k.chay(u);
    k.chay(u);
}

/// (p50, p95) |kc| (mm) từ các điểm `p` tới lưới thân `than`.
fn p50_mm(than: &LuoiVe, p: &[Vec3]) -> (f32, f32) {
    let kc = KcHop::moi(&than.vi_tri, &than.tam, 1e-6);
    let mut d: Vec<f32> = p.iter().map(|&x| kc.kc(x).0.abs() * 1000.0).collect();
    d.sort_by(f32::total_cmp);
    (d[d.len() / 2], d[(d.len() - 1) * 95 / 100])
}

/// ms trung bình của `tao_dang` (10 lần).
fn do_ms(kq: &KetQuaTang, mtd: &[Mat4]) -> f64 {
    let t = Instant::now();
    for _ in 0..10 {
        std::hint::black_box(tao_dang(kq, mtd, 1));
    }
    t.elapsed().as_secs_f64() * 100.0
}

#[test]
#[ignore = "cần Antonia + quan_ao + models thật"]
fn antonia_cong_so_toc_di_bo() {
    let goc = xuong_app::ghep::goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    let mut k = Khung::moi();
    cho(&mut u, &mut k);
    let toc_id = "voluminous_long_ponytail_with_bones";
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some(toc_id.into()) }]);
    // Từng bộ (lần lượt, chỉ mặc một bộ): nghỉ → đi bộ 0,5 s → bỏ clip, cởi.
    for bo in ["bo_cong_so", "vay_xanh_mu", "do_chien"] {
        u.xu_ly(&[Lenh::MacDo { id: bo.into(), mac: true }]);
        let t0 = Instant::now();
        cho(&mut u, &mut k);
        let s_mac = t0.elapsed().as_secs_f64();
        assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
        let so_xuong = u.kho[&TangId::Xuong].du_lieu.nhan_vat.as_ref().unwrap().khung.xuong.len();
        kiem_da(&u.kho[&TangId::Toc], so_xuong);
        kiem_da(&u.kho[&TangId::Vai], so_xuong);
        let ao0 = vi_tri(&u, TangId::Vai);
        let kc0 = p50_mm(&u.kho[&TangId::GanDa].luoi[0], &ao0);
        let ten: Vec<_> = u.xem.chuyen_dong.clip.iter().map(|c| c.ten.clone()).collect();
        assert!(ten.iter().any(|t| t == "di_bo"), "không có clip di_bo: {ten:?}");
        u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some("di_bo".into()) }, Lenh::DatGiay(0.5)]);
        cho(&mut u, &mut k);
        let moi = ban_tao_dang(&u);
        let mtd = u.kho[&TangId::Dong].du_lieu.ma_tran_da.clone().unwrap();
        for t in [TangId::Toc, TangId::Vai] {
            let kq = &moi[&t];
            let so: usize = kq.luoi.iter().map(|l| l.vi_tri.len()).sum();
            assert!(kq.luoi.iter().all(|l| l.vi_tri.iter().chain(&l.phap).all(|p| p.is_finite())), "{t:?}: đỉnh không hữu hạn");
            println!("G5 {bo} {t:?}: {so} đỉnh, tạo dáng {:.2} ms/khung (debug)", do_ms(&u.kho[&t], &mtd));
        }
        let ao1: Vec<Vec3> = moi[&TangId::Vai].luoi.iter().flat_map(|l| l.vi_tri.iter().copied()).collect();
        let kc1 = p50_mm(&u.kho[&TangId::GanDa].luoi[0], &ao1);
        println!("G5 {bo}: mặc {s_mac:.1} s; kc áo–thân p50/p95: nghỉ {:.1}/{:.1} mm, đi bộ 0,5 s {:.1}/{:.1} mm", kc0.0, kc0.1, kc1.0, kc1.1);
        assert!(kc1.0 <= 2.0 * kc0.0, "{bo}: đi bộ {} mm > 2 × nghỉ {} mm", kc1.0, kc0.0);
        u.xu_ly(&[Lenh::ChonClip { cu: Some("di_bo".into()), moi: None }, Lenh::MacDo { id: bo.into(), mac: false }]);
        cho(&mut u, &mut k);
    }
}
