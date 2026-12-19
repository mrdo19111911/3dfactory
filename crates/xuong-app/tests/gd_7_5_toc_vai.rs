//! GD-7.5 (test tác giả) — tầng tóc + vải trên TẦNG GIẢ (`KhoTocGia`, `KhoVaiGia`; TOC/VAI chưa xuất hàm cho app):
//! đổi tóc chỉ làm bẩn Toc → Ve, trễ ≤ 100 ms; mặc 1 món: 0 đỉnh xuyên thân đo bằng VAI-2.8
//! (`xuong_vai::do_xuyen::thu_do_xuyen` + `KcLuoi` của thân); bật/tắt mô phỏng = 1 lệnh (1 bước, chỉ bẩn Vai → Ve).
mod gd_7_chung;

use gd_7_chung::*;
use std::collections::BTreeSet;
use xuong_app::gia_ghep::DOI_VAI;
use xuong_app::kieu::*;
use xuong_app::kieu_ghep::mo_phong_cua;
use xuong_app::ung_dung::UngDungXuong;
use xuong_va_cham::kc_luoi::KcLuoi;

fn app() -> (UngDungXuong, Khung) {
    let mut u = UngDungXuong::moi(None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    (u, k)
}

fn chon_toc(id: Option<&str>) -> Lenh {
    Lenh::ChonToc { cu: None, moi: id.map(String::from) }
}

#[test]
fn doi_toc_nhanh_chi_ban_toc() {
    let (mut u, mut k) = app();
    assert_eq!(u.xem.chon_toc.kieu.len(), 3, "danh mục tóc lấy từ KhoToc");
    u.xu_ly(&[chon_toc(Some("toc_gia_vua"))]);
    let ban: BTreeSet<_> = u.do_thi.ban().into_iter().collect();
    assert_eq!(ban, BTreeSet::from([TangId::Toc, TangId::Ve]));
    k.on_dinh(&mut u);
    assert_eq!(u.canh.vat.len(), 2, "thân + tóc");
    let mut ms = Vec::new();
    for (i, id) in ["toc_gia_ngan", "toc_gia_dai", "toc_gia_vua"].iter().cycle().take(30).enumerate() {
        let _ = i;
        ms.push(k.tre_lenh(&mut u, &[chon_toc(Some(id))], TangId::Toc));
    }
    let p95 = phan_vi(&ms, 0.95);
    println!("GD-7.5 đổi tóc → cảnh: p50 {:.2} ms, p95 {p95:.2} ms (30 lần, debug)", phan_vi(&ms, 0.5));
    assert!(p95 <= 100.0, "p95 {p95} > 100 ms");
    k.tre_lenh(&mut u, &[chon_toc(None)], TangId::Toc);
    assert_eq!(u.canh.vat.len(), 1, "bỏ tóc → chỉ còn thân");
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

/// Số đỉnh áo xuyên thân (VAI-2.8) — thân = lưới GanDa đang hiện (tư thế nghỉ).
fn dem_xuyen(u: &UngDungXuong) -> (u32, f32, usize) {
    let than = &u.kho[&TangId::GanDa].luoi[0];
    let kc = KcLuoi::moi(&than.vi_tri, &than.tam);
    let ao: Vec<_> = u.kho[&TangId::Vai].luoi.iter().flat_map(|l| l.vi_tri.iter().copied()).collect();
    let s = xuong_vai::do_xuyen::thu_do_xuyen(&ao, &kc, &[]).expect("đo xuyên");
    (s.so_dinh_xuyen, s.xuyen_max_mm, ao.len())
}

#[test]
fn mac_do_khong_xuyen_va_mo_phong_mot_lenh() {
    let (mut u, mut k) = app();
    assert_eq!(u.xem.chon_do.mon.len(), 2);
    u.xu_ly(&[Lenh::MacDo { id: "tay_ao_gia".into(), mac: true }]);
    assert_eq!(u.do_thi.ban(), vec![TangId::Vai, TangId::Ve]);
    k.on_dinh(&mut u);
    assert_eq!(u.canh.vat.len(), 2, "thân + áo");
    let (xuyen, sau, so) = dem_xuyen(&u);
    println!("GD-7.5 VAI-2.8: {so} đỉnh áo, {xuyen} xuyên, sâu nhất {sau:.3} mm");
    assert!(so > 0 && xuyen == 0, "{xuyen} đỉnh xuyên");
    let ao0 = vi_tri(&u, TangId::Vai);
    // bật mô phỏng = 1 lệnh
    let buoc = u.lich_su.so_buoc_lui();
    u.xu_ly(&[Lenh::BatMoPhongVai(true)]);
    assert_eq!(u.lich_su.so_buoc_lui(), buoc + 1);
    assert!(mo_phong_cua(&u.du_an));
    assert_eq!(u.do_thi.ban(), vec![TangId::Vai, TangId::Ve]);
    k.on_dinh(&mut u);
    let ao1 = vi_tri(&u, TangId::Vai);
    let d = lech(&ao0, &ao1);
    assert!((d - (DOI_VAI.1 - DOI_VAI.0)).abs() < 1e-4, "áo phải dời thêm {} m, đo {d}", DOI_VAI.1 - DOI_VAI.0);
    assert_eq!(dem_xuyen(&u).0, 0);
    // tắt = hoàn tác
    assert!(u.hoan_tac());
    k.on_dinh(&mut u);
    assert!(!mo_phong_cua(&u.du_an));
    assert!(lech(&ao0, &vi_tri(&u, TangId::Vai)) < 1e-7);
    // mặc thêm găng (lớp phụ kiện) → 2 lưới vải
    u.xu_ly(&[Lenh::MacDo { id: "gang_tay_gia".into(), mac: true }]);
    k.on_dinh(&mut u);
    assert_eq!(u.kho[&TangId::Vai].luoi.len(), 2);
    assert_eq!(dem_xuyen(&u).0, 0);
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}
