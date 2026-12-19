//! P-3: mỗi kiểu tóc nhớ mức "Chân tóc" riêng; một lần đổi kiểu = một bước hoàn tác (trả cả kiểu lẫn mức).
use xuong_app::kieu::*;
use xuong_app::lich_su::LichSu;

fn chon(ls: &mut LichSu, d: &mut DuAn, id: &str) {
    ls.thuc_hien(d, &Lenh::ChonToc { cu: d.toc.clone(), moi: Some(id.into()) });
}
fn nang(ls: &mut LichSu, d: &mut DuAn, mm: f32) {
    ls.thuc_hien(d, &Lenh::DatNangToc { cu: d.toc_nang_mm, moi: mm });
}

#[test]
fn doi_kieu_theo_muc_va_hoan_tac() {
    let (mut d, mut ls) = (DuAn::default(), LichSu::moi());
    chon(&mut ls, &mut d, "a");
    nang(&mut ls, &mut d, 12.0);
    chon(&mut ls, &mut d, "b");
    assert_eq!((d.toc.as_deref(), d.toc_nang_mm), (Some("b"), 0.0), "kiểu chưa chỉnh = 0");
    nang(&mut ls, &mut d, -8.0);
    chon(&mut ls, &mut d, "a");
    assert_eq!(d.toc_nang_mm, 12.0, "quay lại kiểu cũ, mức cũ trở lại");
    let truoc = ls.so_buoc_lui();
    assert!(ls.hoan_tac(&mut d)); // một bước trả cả kiểu lẫn mức
    assert_eq!(ls.so_buoc_lui(), truoc - 1);
    assert_eq!((d.toc.as_deref(), d.toc_nang_mm), (Some("b"), -8.0));
    assert!(ls.lam_lai(&mut d));
    assert_eq!((d.toc.as_deref(), d.toc_nang_mm), (Some("a"), 12.0));
}

#[test]
fn tep_ghi_doc_lai() {
    let (mut d, mut ls) = (DuAn::default(), LichSu::moi());
    chon(&mut ls, &mut d, "a");
    nang(&mut ls, &mut d, 12.0);
    let cu = serde_json::to_string(&d).unwrap();
    assert!(!cu.contains("toc_nang_nho"), "chưa đổi kiểu: tệp không có khoá mới");
    chon(&mut ls, &mut d, "b");
    let j = serde_json::to_string(&d).unwrap();
    assert!(j.contains("toc_nang_nho"));
    assert_eq!(serde_json::from_str::<DuAn>(&j).unwrap(), d);
}
