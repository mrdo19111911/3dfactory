//! Màu tóc theo thanh đậm nhạt: 0 = màu phẳng bản 1612, 0,5 = màu gốc của kiểu hoặc màu đã chọn, 1 = đậm nhất;
//! mọi kiểu trong kho thật có ảnh nhỏ giải mã được.
use std::path::PathBuf;
use xuong_app::canh::vl_toc;
use xuong_app::ghep::toc_that::KhoTocThat;
use xuong_app::kieu_ghep::KhoToc;
use xuong_app::ngoai_hinh::{MucMau, NgoaiHinh};
use xuong_toc::sinh_anh::anh_soi;
use xuong_toc::toc_the_kieu::AnhToc;
use xuong_ve::kieu::VlToc;

fn o_muc(toc: f32, mau_toc: Option<[f32; 3]>) -> NgoaiHinh {
    NgoaiHinh { mau_toc, muc: MucMau { toc, ..NgoaiHinh::default().muc }, ..NgoaiHinh::default() }
}

#[test]
fn ba_bac_mau_toc() {
    let a = AnhToc { mau_goc: [0.3, 0.2, 0.1], ..anh_soi().clone() };
    let anh = Some((7, &a));
    let cu = VlToc::default();
    for chon in [None, Some([0.48, 0.30, 0.13])] {
        let [m0, m5, m1] = [0.0, 0.5, 1.0].map(|m| vl_toc(anh, &o_muc(m, chon)));
        assert_eq!((m0.mau, m0.soi), (cu.mau, 0.0), "mức 0 = màu và cách tô của bản 1612");
        assert_eq!((m5.mau, m5.soi), (chon.unwrap_or(a.mau_goc), 1.0));
        let sang = |v: &VlToc| v.mau.iter().sum::<f32>();
        assert!(sang(&m1) < 0.9 * sang(&m5) && m1.mau[0] > 0.02, "{:?}", m1.mau);
        assert!([m0, m5, m1].iter().all(|v| v.anh_alpha == Some(7)), "hình sợi có ở mọi mức");
    }
    assert_eq!(vl_toc(None, &NgoaiHinh::default()).mau, cu.mau, "tóc không có ảnh giữ màu cũ");
}

#[test]
fn kieu_nao_cung_co_anh_nho() {
    for k in KhoTocThat::moi(PathBuf::from("Z:/khong/ton/tai")).danh_muc() {
        let a = k.anh_nho.unwrap_or_else(|| panic!("{} thiếu ảnh nhỏ", k.id));
        assert!(a.rong == a.cao && a.dl.len() == (a.rong * a.cao * 4) as usize, "{}", k.id);
    }
}
