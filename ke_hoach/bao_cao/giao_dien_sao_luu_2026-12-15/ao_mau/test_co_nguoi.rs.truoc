//! Thanh "Chiều cao" (`DuAn::co_nguoi`): lệnh/hoàn tác/lưu mở, không tầng nào tính lại khi kéo, và tệp xuất ở k = 1,1 =
//! 1,1 × tệp ở k = 1 (chiều cao, xương, đỉnh giữa clip đi bộ). `#[ignore]`: Antonia thật mặc áo + tóc.
mod gd_7_chung;
mod tac_gia_nut;

use gd_7_chung::{Khung, HAN};
use std::collections::BTreeMap;
use std::path::Path;
use tac_gia_nut::{nguoi_phu, thu_muc};
use xuong_app::gia_ghep::{MayNguoiCoDinh, CLIP_GIA};
use xuong_app::kieu::*;
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::lenh::ap;
use xuong_app::ung_dung::UngDungXuong;
use xuong_glb::kieu::KetQuaDoc;
use xuong_kieu::kieu::{lay_mau, lbs, the_gioi, Mat4, TuThe, Vec3};

const K: f32 = 1.1;

fn dat(moi: f32) -> Lenh {
    Lenh::DatCoNguoi { cu: 1.0, moi }
}

#[test]
fn lenh_dao_tu_choi_va_luu_mo() {
    let mut d = DuAn::default();
    for xau in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0, -1.0, 0.5, 2.0] {
        ap(&mut d, &dat(xau));
        assert_eq!(d, DuAn::default(), "{xau} phải bị từ chối");
    }
    let dao = ap(&mut d, &dat(K));
    assert_eq!(d.co_nguoi, K);
    let p = thu_muc("co_nguoi").join("a.xuong.json");
    xuong_app::tep::luu(&d, &p).unwrap();
    assert_eq!(xuong_app::tep::mo(&p).unwrap(), d, "lưu rồi mở giữ đúng k");
    ap(&mut d, &dao);
    assert_eq!(d, DuAn::default());
    // tệp cũ không có trường này
    let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    v.as_object_mut().unwrap().remove("co_nguoi").expect("tệp mới phải có co_nguoi");
    std::fs::write(&p, v.to_string()).unwrap();
    assert_eq!(xuong_app::tep::mo(&p).unwrap().co_nguoi, 1.0);
    // số ngoài khoảng trong tệp → lỗi, không nhận lặng lẽ
    v["co_nguoi"] = 9.0.into();
    std::fs::write(&p, v.to_string()).unwrap();
    assert!(xuong_app::tep::mo(&p).is_err());
}

#[test]
fn keo_khi_mac_ao_khong_tinh_lai_tang_nao_va_mot_buoc_hoan_tac() {
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia(), None);
    let mut k = Khung::moi();
    u.xu_ly(&[Lenh::MacDo { id: "tay_ao_gia".into(), mac: true }]);
    k.on_dinh(&mut u);
    assert!(u.kho[&TangId::Vai].luoi.iter().any(|l| !l.vi_tri.is_empty()), "phải đang mặc áo");
    let cao = u.xem.tao_than.cao_goc_m;
    assert!(cao > 0.0, "chiều cao gốc lấy từ lưới nghỉ");
    let tang = |u: &UngDungXuong| u.kho.iter().map(|(t, k)| (*t, k.the_he)).collect::<BTreeMap<_, _>>();
    let (truoc, the_he, buoc) = (tang(&u), u.do_thi.the_he(), u.lich_su.so_buoc_lui());
    u.xu_ly(&[Lenh::BatDauKeo]);
    for i in 1..=20 {
        u.xu_ly(&[dat(1.0 + 0.005 * i as f32)]);
        assert!(u.do_thi.ban().is_empty(), "không tầng nào bẩn: {:?}", u.do_thi.ban());
        k.chay(&mut u);
    }
    u.xu_ly(&[Lenh::KetThucKeo]);
    k.on_dinh(&mut u);
    assert_eq!((tang(&u), u.do_thi.the_he()), (truoc, the_he), "không tầng nào tính lại");
    assert!((u.du_an.co_nguoi - K).abs() < 1e-6 && u.canh.co_nguoi == u.du_an.co_nguoi);
    assert_eq!((u.lich_su.so_buoc_lui(), u.xem.tao_than.cao_goc_m), (buoc + 1, cao));
    u.hoan_tac();
    assert_eq!(u.du_an.co_nguoi, 1.0, "một lần hoàn tác về đúng cỡ gốc");
}

fn cao(p: &[Vec3]) -> f32 {
    let (a, b) = p.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), p| (a.min(p.y), b.max(p.y)));
    b - a
}

/// Đỉnh LBS và vị trí xương ở giữa clip (không có clip = tư thế nghỉ).
fn tu_the_giua(d: &KetQuaDoc) -> (Vec<Vec3>, Vec<Vec3>) {
    let Some(h) = d.hoat_anh.first() else {
        return (d.nhan_vat.dinh.clone(), d.nhan_vat.khung.xuong.iter().map(|x| x.nghi.w_axis.truncate()).collect());
    };
    let (mut tt, mut tg, mut dinh) = (TuThe::default(), Vec::<Mat4>::new(), Vec::new());
    lay_mau(&d.nhan_vat, h, 0.5 * h.so_khung as f32 / h.fps, &mut tt);
    the_gioi(&d.nhan_vat.khung, &tt, &mut tg);
    lbs(&d.nhan_vat, &tt, &mut dinh);
    (dinh, tg.iter().map(|m| m.w_axis.truncate()).collect())
}

/// Lệch lớn nhất |b − K·a|.
fn lech(a: &[Vec3], b: &[Vec3]) -> f32 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(p, q)| (*p * K - *q).length()).fold(0.0, f32::max)
}

/// Xuất `duoi` ở k = 1 và K từ app đã tính xong, đọc lại, so. Trả (chiều cao gốc, số đỉnh, có clip).
fn so_hai_co(u: &mut UngDungXuong, thu: &Path, duoi: &str) -> (f32, usize, bool) {
    let mut doc = Vec::new();
    for (k, ten) in [(1.0, "goc"), (K, "phong")] {
        u.xu_ly(&[dat(k)]);
        let p = thu.join(format!("{ten}.{duoi}"));
        u.xuat_tep(&p).unwrap_or_else(|e| panic!("{e:?}"));
        doc.push(xuong_glb::kieu::doc_tep(&p).unwrap());
    }
    u.xu_ly(&[dat(1.0)]);
    let (a, b) = (&doc[0], &doc[1]);
    let (ca, cb) = (cao(&a.nhan_vat.dinh), cao(&b.nhan_vat.dinh));
    let ((da, xa), (db, xb)) = (tu_the_giua(a), tu_the_giua(b));
    let (ld, lx, ln) = (lech(&da, &db), lech(&xa, &xb), lech(&a.nhan_vat.dinh, &b.nhan_vat.dinh));
    println!("[{duoi}] cao {ca:.6} → {cb:.6} m (lệch {:.2e}); nghỉ {ln:.2e}; giữa clip: đỉnh {ld:.2e}, xương {lx:.2e} m; {} đỉnh, {} xương, clip {}",
        (cb - K * ca).abs(), da.len(), xa.len(), a.hoat_anh.len());
    assert!((cb - K * ca).abs() <= 1e-5, "[{duoi}] chiều cao {cb} ≠ {K} × {ca}");
    assert!(ld <= 1e-4 && lx <= 1e-4 && ln <= 1e-4, "[{duoi}] đỉnh {ld}, xương {lx}, nghỉ {ln}");
    assert!(a.nhan_vat.uv == b.nhan_vat.uv && a.nhan_vat.tam == b.nhan_vat.tam, "[{duoi}] uv, tam giác giữ nguyên");
    // VRM ép còn 4 xương/đỉnh và khớp lại trọng số trên khung (`xuong_da::cat_k`) nên số lẻ theo cỡ; đã đo bằng vị trí ở trên.
    let (wa, wb) = (a.nhan_vat.da.as_ref().unwrap(), b.nhan_vat.da.as_ref().unwrap());
    assert!((&wa.con_tro, &wa.xuong) == (&wb.con_tro, &wb.xuong), "[{duoi}] xương của từng đỉnh giữ nguyên");
    assert!(duoi == "vrm" || wa.trong_so == wb.trong_so, "[{duoi}] trọng số giữ nguyên");
    for (x, y) in a.nhan_vat.hinh.iter().zip(&b.nhan_vat.hinh) {
        assert!(lech(&x.delta, &y.delta) <= 1e-5, "[{duoi}] hình {}", x.ten);
    }
    (ca, da.len(), !a.hoat_anh.is_empty())
}

#[test]
fn xuat_nguoi_gia_co_xuong_phu_dung_k_lan() {
    let nguon = NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(nguoi_phu())), "người giả có xương phụ");
    let mut u = UngDungXuong::moi_ghep(nguon, None);
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(CLIP_GIA.into()) }, Lenh::MacDo { id: "tay_ao_gia".into(), mac: true }]);
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
    let thu = thu_muc("co_nguoi_xuat");
    assert!(so_hai_co(&mut u, &thu, "glb").2, "GLB phải có clip");
    so_hai_co(&mut u, &thu, "vrm");
}

#[test]
#[ignore = "cần Antonia + quan_ao + tóc thật"]
fn antonia_mac_ao_co_toc_di_bo_dung_k_lan() {
    let goc = xuong_app::ghep::goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    let toc = u.xem.chon_toc.kieu[0].id.clone();
    u.xu_ly(&[
        Lenh::ChonClip { cu: None, moi: Some("di_bo".into()) },
        Lenh::ChonToc { cu: None, moi: Some(toc.clone()) },
        Lenh::MacDo { id: "bo_cong_so".into(), mac: true },
    ]);
    assert!(u.cho_tinh_xong(std::time::Duration::from_secs(900)), "{:?}", u.nhat_ky.xem());
    Khung::moi().chay(&mut u);
    println!("Antonia: cao gốc {:.4} m, tóc {toc}", u.xem.tao_than.cao_goc_m);
    let thu = thu_muc("co_nguoi_antonia");
    for duoi in ["glb", "vrm"] {
        so_hai_co(&mut u, &thu, duoi);
    }
}
