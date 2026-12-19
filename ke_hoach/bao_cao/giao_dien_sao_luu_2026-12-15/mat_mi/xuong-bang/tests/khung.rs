//! Test khung GD-1.0: mọi bảng vẽ 1 khung không panic (dữ liệu giả và rỗng), `gia` đúng số lượng, `Lenh` so được.
//! Mỗi mục GD-3.x viết test riêng ở `tests/<ten_bang>.rs` (không sửa file này).
use xuong_bang::chay_thu::{bam, chay_khung};
use xuong_bang::kieu::*;
use xuong_bang::{bao_loi, bo_cuc, cay_xuong, chon_do, chon_toc, chuyen_dong, dong_thoi_gian, gia, goc_nhin};
use xuong_bang::{nut_gat, tao_mat, tao_than, thong_tin, thu_vien};

/// Vẽ bảng 1 khung với dữ liệu giả và 1 khung với dữ liệu rỗng; phải có hình.
fn hai_lan<B: Bang + Default>(gia: B::Xem) -> &'static str
where
    B::Xem: Default,
{
    let mut b = B::default();
    for xem in [gia, B::Xem::default()] {
        let kq = chay_khung(&mut b, &xem, vec![Vec::new()]);
        assert!(kq[0].so_hinh > 0, "bảng {} không vẽ gì", b.ten());
    }
    b.ten()
}

#[test]
fn moi_bang_ve_mot_khung_khong_panic() {
    let ten = [
        hai_lan::<thong_tin::BangThongTin>(gia::thong_tin()),
        hai_lan::<goc_nhin::BangGocNhin>(gia::goc_nhin()),
        hai_lan::<nut_gat::BangNutGat>(gia::nut_gat()),
        hai_lan::<cay_xuong::BangCayXuong>(gia::cay_xuong()),
        hai_lan::<tao_than::BangTaoThan>(gia::tao_than()),
        hai_lan::<tao_mat::BangTaoMat>(gia::tao_mat()),
        hai_lan::<chon_toc::BangChonToc>(gia::chon_toc()),
        hai_lan::<chon_do::BangChonDo>(gia::chon_do()),
        hai_lan::<chuyen_dong::BangChuyenDong>(gia::chuyen_dong()),
        hai_lan::<dong_thoi_gian::BangDongThoiGian>(gia::dong_thoi_gian()),
        hai_lan::<thu_vien::BangThuVien>(gia::thu_vien()),
        hai_lan::<bao_loi::BangBaoLoi>(gia::bao_loi()),
        hai_lan::<bo_cuc::BangBoCuc>(gia::bo_cuc()),
    ];
    let mut khac = ten.to_vec();
    khac.sort();
    khac.dedup();
    assert_eq!(khac.len(), ten.len(), "tên bảng phải duy nhất: {ten:?}");
}

#[test]
fn bo_cuc_bam_chuot_khong_panic() {
    let mut b = bo_cuc::BangBoCuc::default();
    let kq = chay_khung(&mut b, &gia::bo_cuc(), bam(egui::pos2(100.0, 100.0)));
    assert_eq!(kq.len(), 3);
    assert!(kq[2].con_trong.width() > 0.0);
}

#[test]
fn gia_dung_so_luong() {
    let than = gia::tao_than();
    assert_eq!(than.thanh.len(), 60);
    let nhom: std::collections::BTreeSet<_> = than.thanh.iter().map(|t| t.nhom.as_str()).collect();
    assert!(nhom.len() >= 5);
    assert!(than.thanh.iter().any(|t| t.ten == "Chiều cao"));
    let mat = gia::tao_mat();
    assert_eq!(mat.num.len(), 52);
    assert!(mat.num.iter().any(|t| t.ten == "jawOpen") && mat.num.iter().any(|t| t.ten == "eyeBlinkLeft"));
    let ten52: std::collections::BTreeSet<_> = gia::ARKIT.iter().collect();
    assert_eq!(ten52.len(), 52, "52 núm không trùng tên");
    assert_eq!(gia::chon_toc().kieu.len(), 8);
    let do_ = gia::chon_do();
    assert_eq!(do_.mon.len(), 12);
    assert!(do_.mon.iter().map(|m| m.lop.as_str()).collect::<std::collections::BTreeSet<_>>().len() >= 3);
    assert_eq!(gia::chuyen_dong().clip.len(), 5);
    let cay = gia::cay_xuong();
    assert_eq!(cay.xuong.len(), 20);
    assert!(cay.xuong.iter().enumerate().all(|(i, x)| x.cha.is_none_or(|c| c < i)), "cha trước con");
    assert_eq!(gia::nut_gat().nut.len(), 10);
    assert_eq!(gia::bo_cuc(), gia::bo_cuc(), "giả phải tất định");
    assert_eq!(gia::bo_cuc_rong(), XemBoCuc::default());
}

#[test]
fn lenh_clone_va_so_sanh() {
    let a = Lenh::XoayXuong { xuong: "head".into(), cu: Some(Quat::IDENTITY), moi: Some(Quat::from_rotation_y(0.5)) };
    assert_eq!(a.clone(), a);
    let b = Lenh::DatThanh { tang: TangId::Than, ten: "Chiều cao".into(), cu: Some(0.0), moi: Some(0.5) };
    assert_ne!(a, b);
    let m = Lenh::ApMau { cu: Box::default(), moi: Box::new(DuAnTomTat { toc: Some(None), ..Default::default() }) };
    assert_eq!(m.clone(), m);
    assert_eq!(Lenh::Xem(LenhXem::Goc(GocNhin::Ben)), Lenh::Xem(LenhXem::Goc(GocNhin::Ben)));
    assert_eq!(TangId::TAT_CA.len(), 9);
    assert!(TangId::TAT_CA.windows(2).all(|w| w[0] < w[1]), "TAT_CA theo thứ tự tính");
}
