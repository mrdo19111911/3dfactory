//! Phép kiểm ĐỘC LẬP của GD-1.0 (agent kiểm viết, không phải tác giả): dữ liệu giả đúng số lượng + đúng 52 tên
//! ARKit chuẩn; mọi bảng vẽ ở 1280×800 và 320×240 với dữ liệu giả VÀ rỗng không panic, không phát lệnh.
use std::collections::BTreeSet;
use xuong_bang::chay_thu::{chay_bang, ctx_moi, dau_vao};
use xuong_bang::kieu::*;
use xuong_bang::{bao_loi, bo_cuc, cay_xuong, chon_do, chon_toc, chuyen_dong, dong_thoi_gian, gia, goc_nhin};
use xuong_bang::{nut_gat, tao_mat, tao_than, thong_tin, thu_vien};

/// Danh sách 52 blendshape ARKit chuẩn (ARFaceAnchor.BlendShapeLocation), gõ lại độc lập.
const ARKIT_CHUAN: [&str; 52] = [
    "eyeBlinkLeft", "eyeLookDownLeft", "eyeLookInLeft", "eyeLookOutLeft", "eyeLookUpLeft", "eyeSquintLeft",
    "eyeWideLeft", "eyeBlinkRight", "eyeLookDownRight", "eyeLookInRight", "eyeLookOutRight", "eyeLookUpRight",
    "eyeSquintRight", "eyeWideRight", "jawForward", "jawLeft", "jawRight", "jawOpen", "mouthClose", "mouthFunnel",
    "mouthPucker", "mouthLeft", "mouthRight", "mouthSmileLeft", "mouthSmileRight", "mouthFrownLeft",
    "mouthFrownRight", "mouthDimpleLeft", "mouthDimpleRight", "mouthStretchLeft", "mouthStretchRight",
    "mouthRollLower", "mouthRollUpper", "mouthShrugLower", "mouthShrugUpper", "mouthPressLeft", "mouthPressRight",
    "mouthLowerDownLeft", "mouthLowerDownRight", "mouthUpperUpLeft", "mouthUpperUpRight", "browDownLeft",
    "browDownRight", "browInnerUp", "browOuterUpLeft", "browOuterUpRight", "cheekPuff", "cheekSquintLeft",
    "cheekSquintRight", "noseSneerLeft", "noseSneerRight", "tongueOut",
];

#[test]
fn than_60_thanh_hop_le() {
    let t = gia::tao_than().thanh;
    assert_eq!(t.len(), 60);
    let nhom: BTreeSet<_> = t.iter().map(|x| x.nhom.as_str()).collect();
    assert!(nhom.len() >= 5, "nhóm = {}", nhom.len());
    assert!(t.iter().any(|x| x.ten == "Chiều cao"));
    for x in &t {
        assert!(x.min <= x.mac_dinh && x.mac_dinh <= x.max, "thanh {} sai min/mặc định/max", x.ten);
        assert!(x.min < x.max, "thanh {} min ≥ max", x.ten);
    }
    let ten: BTreeSet<_> = t.iter().map(|x| x.ten.as_str()).collect();
    assert_eq!(ten.len(), 60, "tên thanh thân trùng");
}

#[test]
fn mat_dung_52_arkit_chuan() {
    let chuan: BTreeSet<&str> = ARKIT_CHUAN.iter().copied().collect();
    assert_eq!(chuan.len(), 52);
    let num = gia::tao_mat().num;
    assert_eq!(num.len(), 52);
    let ten: BTreeSet<&str> = num.iter().map(|x| x.ten.as_str()).collect();
    assert_eq!(ten.len(), 52, "núm trùng tên");
    assert_eq!(ten, chuan, "lệch danh sách ARKit chuẩn");
    let hang: BTreeSet<&str> = gia::ARKIT.iter().copied().collect();
    assert_eq!(hang, chuan, "hằng gia::ARKIT lệch chuẩn");
    for k in ["jawOpen", "eyeBlinkLeft", "eyeBlinkRight", "mouthSmileLeft", "tongueOut", "browInnerUp"] {
        assert!(ten.contains(k), "thiếu {k}");
    }
    for x in &num {
        assert!(x.min <= x.mac_dinh && x.mac_dinh <= x.max && x.min <= x.gia_tri && x.gia_tri <= x.max);
    }
}

#[test]
fn toc_do_clip_xuong() {
    let toc = gia::chon_toc().kieu;
    assert_eq!(toc.len(), 8);
    assert_eq!(toc.iter().map(|k| k.id.as_str()).collect::<BTreeSet<_>>().len(), 8, "id tóc trùng");
    let mon = gia::chon_do().mon;
    assert_eq!(mon.len(), 12);
    assert_eq!(mon.iter().map(|m| m.id.as_str()).collect::<BTreeSet<_>>().len(), 12, "id đồ trùng");
    assert!(mon.iter().map(|m| m.lop.as_str()).collect::<BTreeSet<_>>().len() >= 3);
    let clip = gia::chuyen_dong().clip;
    assert_eq!(clip.len(), 5);
    assert!(clip.iter().all(|c| c.dai > 0.0 && c.dai.is_finite()));
    let cay = gia::cay_xuong();
    assert!(!cay.xuong.is_empty());
    for (i, x) in cay.xuong.iter().enumerate() {
        if let Some(c) = x.cha {
            assert!(c < i, "xương {} có cha {c} không đứng trước", x.ten);
        }
    }
    assert_eq!(cay.xuong.iter().filter(|x| x.cha.is_none()).count(), 1, "một gốc");
}

/// Vẽ bảng ở hai cỡ, với dữ liệu giả và rỗng; trả tổng số lệnh phát ra.
fn ve_hai_co<B: Bang + Default>(gia: B::Xem) -> usize
where
    B::Xem: Default,
{
    let mut so_lenh = 0;
    for (r, c) in [(1280.0, 800.0), (320.0, 240.0)] {
        for xem in [&gia, &B::Xem::default()] {
            let ctx = ctx_moi();
            let mut b = B::default();
            for k in 0..3 {
                let kq = chay_bang(&ctx, &mut b, xem, dau_vao(r, c, Vec::new(), k as f64 / 60.0));
                assert!(kq.so_hinh > 0, "bảng {} không vẽ ở {r}×{c}", b.ten());
                so_lenh += kq.lenh.len();
            }
        }
    }
    so_lenh
}

#[test]
fn moi_bang_ve_hai_co_khong_panic_khong_lenh() {
    let tong = ve_hai_co::<thong_tin::BangThongTin>(gia::thong_tin())
        + ve_hai_co::<goc_nhin::BangGocNhin>(gia::goc_nhin())
        + ve_hai_co::<nut_gat::BangNutGat>(gia::nut_gat())
        + ve_hai_co::<cay_xuong::BangCayXuong>(gia::cay_xuong())
        + ve_hai_co::<tao_than::BangTaoThan>(gia::tao_than())
        + ve_hai_co::<tao_mat::BangTaoMat>(gia::tao_mat())
        + ve_hai_co::<chon_toc::BangChonToc>(gia::chon_toc())
        + ve_hai_co::<chon_do::BangChonDo>(gia::chon_do())
        + ve_hai_co::<chuyen_dong::BangChuyenDong>(gia::chuyen_dong())
        + ve_hai_co::<dong_thoi_gian::BangDongThoiGian>(gia::dong_thoi_gian())
        + ve_hai_co::<thu_vien::BangThuVien>(gia::thu_vien())
        + ve_hai_co::<bao_loi::BangBaoLoi>(gia::bao_loi());
    assert_eq!(tong, 0, "không có đầu vào thì bảng không được phát lệnh");
}

#[test]
fn bo_cuc_ba_khung_hai_co() {
    for (r, c) in [(1280.0, 800.0), (320.0, 240.0)] {
        for xem in [gia::bo_cuc(), gia::bo_cuc_rong()] {
            let ctx = ctx_moi();
            let mut b = bo_cuc::BangBoCuc::default();
            for k in 0..3 {
                let kq = chay_bang(&ctx, &mut b, &xem, dau_vao(r, c, Vec::new(), k as f64 / 60.0));
                assert!(kq.so_hinh > 0);
                assert!(kq.lenh.is_empty(), "bố cục phát lệnh khi không có đầu vào: {:?}", kq.lenh);
            }
        }
    }
}

/// Ràng buộc kiểu lúc biên dịch: Lenh `Clone + PartialEq`; bảng chỉ nhận `&Xem` + `&mut Vec<Lenh>`.
#[test]
fn rang_buoc_kieu() {
    fn can<T: Clone + PartialEq + std::fmt::Debug>() {}
    can::<Lenh>();
    can::<DuAnTomTat>();
    can::<XemBoCuc>();
    let _ve: fn(&mut tao_than::BangTaoThan, &mut egui::Ui, &XemTaoThan, &mut Vec<Lenh>) =
        <tao_than::BangTaoThan as Bang>::ve;
    assert_eq!(TangId::TAT_CA.iter().collect::<BTreeSet<_>>().len(), 9);
}
