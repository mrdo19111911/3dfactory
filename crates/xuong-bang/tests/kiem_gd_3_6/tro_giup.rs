//! Hàm trợ giúp của `kiem_gd_3_6.rs` (tách để mỗi tệp ≤ 300 dòng; nội dung phép thử không đổi).

use crate::chung::*;
use egui::pos2;
use xuong_bang::bo_cuc::{BangBoCuc, The};
use xuong_bang::chay_thu::keo;
use xuong_bang::gia;
use xuong_bang::kieu::*;

pub fn thanh(ten: &str, nhom: &str, min: f32, max: f32, md: f32, v: f32) -> ThanhXem {
    ThanhXem { ten: ten.into(), nhom: nhom.into(), min, max, mac_dinh: md, gia_tri: v }
}

/// Dữ liệu XẤU cho mọi bảng (trừ vài giá trị đã ghi riêng thành lỗi ở GD-3.4/3.5: ảnh khai cỡ tràn số, dai = NaN).
pub fn xem_xau() -> XemBoCuc {
    let dai = "x".repeat(4000);
    let xau = |ten: &str, nhom: &str| thanh(ten, nhom, f32::NAN, f32::INFINITY, f32::NAN, f32::NEG_INFINITY);
    let mut x = XemBoCuc::default();
    x.thong_tin = XemThongTin { tep: dai.clone(), trang_thai: "dòng 1\ndòng 2\r\n😀".into(), so_dinh: usize::MAX, so_tam: usize::MAX, so_xuong: usize::MAX, so_nut_gat: 0, so_hoat_anh: 1, xuong_moi_dinh: usize::MAX, ms_gan_da: f32::NAN, so_buoc_lui: 0, so_buoc_toi: 0 };
    x.goc_nhin = XemGocNhin { khung_day: true, hien_xuong: true, ..Default::default() };
    x.nut_gat = XemNutGat { nut: (0..40).map(|k| NutGatXem { ten: if k % 5 == 0 { String::new() } else { "trùng".into() }, gia_tri: [f32::NAN, f32::INFINITY, -1e30, 0.5][k % 4], tay: (k % 3 == 0).then_some(f32::NAN) }).collect() };
    let nan_q = Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0);
    x.cay_xuong = XemCayXuong {
        xuong: (0..50usize).map(|i| XuongXem { ten: if i % 7 == 0 { String::new() } else { format!("x{}", i % 4) }, cha: [None, Some(i), Some(999), Some(i.saturating_sub(1)), Some(i + 1), Some(usize::MAX)][i % 6], xoay_tay: if i % 3 == 0 { nan_q } else { Quat::from_xyzw(0.0, 0.0, 0.0, 0.0) } }).collect(),
        chon: Some(9999),
    };
    x.tao_than = XemTaoThan { thanh: vec![xau("a", "g"), xau("a", "g"), xau("", ""), thanh(&dai, &dai, 1.0, 1.0, 1.0, 1.0), thanh("đảo", "g", 1.0, -1.0, 0.0, 5.0)], ..Default::default() };
    x.tao_mat = XemTaoMat { num: vec![xau("n", "ARKit"), xau("n", "ARKit")], hinh: vec![xau("", ""), thanh("h", "v", 0.0, 1e-30, 0.0, 1e30)] };
    x.chon_toc = XemChonToc { kieu: vec![KieuTocXem { id: "a".into(), ten: dai.clone(), anh_nho: Some(AnhRgba8 { rong: 3, cao: 3, dl: vec![1; 7], srgb: true }) }, KieuTocXem::default()], dang_chon: Some("zzz".into()), ..Default::default() };
    x.chon_do = XemChonDo { mon: vec![MonDoXem { id: String::new(), ten: dai.clone(), lop: String::new(), dang_mac: true }, MonDoXem::default()] };
    x.chuyen_dong = XemChuyenDong { clip: vec![ClipXem { ten: "c".into(), dai: f32::NAN }, ClipXem { ten: "c".into(), dai: f32::INFINITY }], dang_chon: Some("c".into()), giay: f32::NAN, dang_phat: true, toc_do: f32::NAN };
    x.dong_thoi_gian = XemDongThoiGian { dai: 1e6, giay: f32::NAN, fps: f32::NAN, dang_phat: true, khoa: vec![f32::NAN, -5.0, 1e30], lap: Some((f32::NAN, -1.0)) };
    x.thu_vien = XemThuVien { mau: vec![MauXem { id: String::new(), ten: dai.clone(), loai: "khong_co_loai_nay".into(), anh_nho: Some(AnhRgba8 { rong: 0, cao: 4, dl: vec![], srgb: true }), noi_dung: DuAnTomTat::default() }; 3], hien_tai: DuAnTomTat::default() };
    x.bao_loi = XemBaoLoi { loi: vec![DongLoi { tang: None, noi_dung: dai, lan: u32::MAX }, DongLoi { tang: Some(TangId::Ve), noi_dung: String::new(), lan: 0 }] };
    x
}

pub fn ba_bo() -> Vec<(&'static str, XemBoCuc)> {
    vec![("giả", gia::bo_cuc()), ("rỗng", gia::bo_cuc_rong()), ("xấu", xem_xau())]
}

pub fn mot_bang<B: Bang + Default>(ten: &str, xem: &B::Xem, rong: f32, cao: f32) {
    for dai_trai in [false, true] {
        let mut p = Phien::moi(rong, cao);
        let ra = if dai_trai {
            let mut b = TrongDai(B::default());
            p.khung(&mut b, xem, vec![]).so_hinh
        } else {
            let mut b = B::default();
            p.khung(&mut b, xem, vec![]).so_hinh
        };
        assert!(ra > 0, "{ten} {rong}×{cao}: không vẽ gì");
    }
}

/// Bố cục ở thẻ `the` với dải trái kéo tới `toi_x`; trả tỉ lệ vùng 3D / cửa sổ và bề rộng dải.
pub fn do_3d(the: The, xem: &XemBoCuc, rong: f32, cao: f32, toi_x: Option<f32>) -> (f32, f32) {
    let mut p = Phien::moi(rong, cao);
    let mut b = BangBoCuc { the, ..Default::default() };
    for _ in 0..3 {
        p.khung(&mut b, xem, vec![]);
    }
    if let Some(x) = toi_x {
        let y = cao * 0.4;
        let tu = pos2(b.vung_3d.left() - 1.0, y);
        p.nhieu(&mut b, xem, keo(tu, pos2(x, y), 10));
        for _ in 0..4 {
            p.khung(&mut b, xem, vec![]);
        }
    }
    let v = b.vung_3d;
    (v.width() * v.height() / (rong * cao), v.left())
}

pub fn so_phat(l: &[Lenh]) -> usize {
    l.iter().filter(|x| matches!(x, Lenh::Phat(_))).count()
}

pub fn dong(tang: Option<TangId>, s: &str, lan: u32) -> DongLoi {
    DongLoi { tang, noi_dung: s.into(), lan }
}

pub struct Ngau(pub u64);
impl Ngau {
    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / (1u64 << 24) as f32
    }
    pub fn chon<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[(self.f() * v.len() as f32) as usize % v.len()]
    }
}
