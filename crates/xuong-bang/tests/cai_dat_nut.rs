//! Test tác giả — bảng Cài đặt & xuất (`BangCaiDat`): bấm "Cách gắn da" (LBS/DQS/CoR) → đúng MỘT `Lenh::DatCachGanDa`
//! (bấm giá trị đang có → không phát gì); ô "Mô phỏng vải" → `Lenh::BatMoPhongVai(giá trị mới)`; "Xuất GLB…/VRM…" →
//! `Lenh::Xem(LenhXem::Xuat(..))`; trạng thái hiện đúng theo `XemCaiDat`; bảng có mặt trong bố cục chung; dữ liệu xấu không sập.
mod chung;
use chung::*;
use xuong_bang::bo_cuc::{BangBoCuc, The};
use xuong_bang::cai_dat::{BangCaiDat, CACH_GAN, CHU_MO_PHONG, NUT_XUAT};
use xuong_bang::kieu::*;

fn o_nut(xem: &XemCaiDat, chu: &str) -> (Phien, TrongDai<BangCaiDat>, egui::Pos2) {
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = TrongDai(BangCaiDat::default());
    p.khung(&mut b, xem, vec![]);
    p.khung(&mut b, xem, vec![]);
    let o = b.0.vi_tri.lay(chu).unwrap_or_else(|| panic!("không thấy nút {chu}"));
    (p, b, o.center())
}

fn bam(xem: &XemCaiDat, chu: &str) -> Vec<Lenh> {
    let (mut p, mut b, c) = o_nut(xem, chu);
    p.bam(&mut b, xem, c)
}

#[test]
fn chon_cach_gan_phat_dung_mot_lenh() {
    let xem = XemCaiDat { cach_gan: CachGanDa::Lbs, mo_phong_vai: false };
    assert_eq!(bam(&xem, "DQS"), [Lenh::DatCachGanDa(CachGanDa::Dqs)]);
    assert_eq!(bam(&xem, "CoR"), [Lenh::DatCachGanDa(CachGanDa::Cor)]);
    assert_eq!(bam(&xem, "LBS"), [], "đang LBS: bấm LBS không phát gì");
    let xem = XemCaiDat { cach_gan: CachGanDa::Cor, mo_phong_vai: false };
    assert_eq!(bam(&xem, "LBS"), [Lenh::DatCachGanDa(CachGanDa::Lbs)]);
    assert_eq!(bam(&xem, "CoR"), []);
    assert_eq!(CACH_GAN.map(|c| c.0), ["LBS", "DQS", "CoR"]);
}

#[test]
fn mo_phong_vai_phat_gia_tri_moi() {
    assert_eq!(bam(&XemCaiDat { mo_phong_vai: false, ..Default::default() }, CHU_MO_PHONG), [Lenh::BatMoPhongVai(true)]);
    assert_eq!(bam(&XemCaiDat { mo_phong_vai: true, ..Default::default() }, CHU_MO_PHONG), [Lenh::BatMoPhongVai(false)]);
}

#[test]
fn nut_xuat_phat_lenh_xem_co_dinh_dang() {
    let xem = XemCaiDat::default();
    assert_eq!(bam(&xem, "Xuất GLB…"), [Lenh::Xem(LenhXem::Xuat(DangXuat::Glb))]);
    assert_eq!(bam(&xem, "Xuất VRM…"), [Lenh::Xem(LenhXem::Xuat(DangXuat::Vrm))]);
    assert_eq!(NUT_XUAT.map(|n| n.1.duoi()), ["glb", "vrm"]);
}

#[test]
fn trang_thai_hien_theo_xem_khong_tu_giu() {
    // không bấm gì, đổi xem giữa các khung → bảng không tự phát lệnh (không giữ trạng thái riêng)
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = TrongDai(BangCaiDat::default());
    for xem in [XemCaiDat::default(), XemCaiDat { cach_gan: CachGanDa::Dqs, mo_phong_vai: true }, XemCaiDat::default()] {
        for _ in 0..3 {
            assert!(p.khung(&mut b, &xem, vec![]).lenh.is_empty());
        }
    }
}

#[test]
fn co_mat_trong_bo_cuc_va_gia_hop_le() {
    let xem = XemBoCuc { cai_dat: XemCaiDat { cach_gan: CachGanDa::Cor, mo_phong_vai: true }, ..Default::default() };
    for the in The::TAT_CA {
        let mut p = Phien::moi(1280.0, 800.0);
        let mut b = BangBoCuc { the, ..Default::default() };
        assert!(b.cai_dat.dong_san, "Cài đặt & xuất đóng sẵn trong bố cục");
        b.cai_dat.dong_san = false; // mở để đo ô
        p.khung(&mut b, &xem, vec![]);
        p.khung(&mut b, &xem, vec![]);
        for chu in ["LBS", "DQS", "CoR", CHU_MO_PHONG] {
            assert!(b.cai_dat.vi_tri.lay(chu).is_some_and(|o| o.is_positive()), "thẻ {the:?}: thiếu {chu}");
        }
        // nút Xuất chỉ ở dải trên (không lặp trong bảng Cài đặt)
        for chu in ["Xuất GLB…", "Xuất VRM…"] {
            assert!(b.thanh_tren.vi_tri.lay(chu).is_some_and(|o| o.is_positive()), "thẻ {the:?}: thiếu {chu}");
            assert!(b.cai_dat.vi_tri.lay(chu).is_none(), "{chu} lặp ở Cài đặt");
        }
    }
    assert_eq!(xuong_bang::gia::bo_cuc().cai_dat, XemCaiDat::default());
}
