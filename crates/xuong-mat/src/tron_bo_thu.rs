//! Test `BoTron` trên dữ liệu giả: khớp bản tham chiếu `tron::tron` (+ hình sửa thêm), khung đỉnh, lỗi đầu vào.

use super::*;
use crate::gia::dau_gia;
use crate::gia_tron::{rig_tong_hop, CoRig, Lcg, VungTongHop};
use crate::gia_vung::VungGia;
use crate::kieu::{HinhKhung, Muc, NutArkit};
use crate::tron::{kich_hoat, tron};
use crate::tron_doi::{ap_doi_bien, DOI_CLOSE};

/// Lệch lớn nhất (m) giữa hai lưới.
fn lech(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x.distance(*y)).fold(0.0, f32::max)
}

fn w_ngau(g: &mut Lcg) -> TrongNut {
    std::array::from_fn(|_| g.f())
}

#[test]
fn khop_tham_chieu_dau_gia() {
    let v = VungGia { dau: dau_gia() };
    let ra = vec![v.dung(&v.dau.vao(Muc::Phim)).unwrap()];
    let nen = v.dau.nv.dinh.clone();
    let vung: [&dyn VungMat; 1] = [&v];
    let mut bo = BoTron::moi(&vung, &ra, &nen).unwrap();
    let (mut a, mut b) = (vec![Vec3::ZERO; nen.len()], vec![Vec3::ZERO; nen.len()]);
    let mut g = Lcg(7);
    for _ in 0..20 {
        let w = w_ngau(&mut g);
        tron(&vung, &ra, &ap_doi_bien(bo.doi_bien(), &w), &nen, &mut a);
        bo.chay(&w, &mut b).unwrap();
        assert!(lech(&a, &b) < 1e-6, "lệch {}", lech(&a, &b));
    }
    bo.chay(&[0.0; 52], &mut b).unwrap();
    assert_eq!(b, nen, "w = 0 giữ nguyên đúng bit");
}

#[test]
fn khop_tham_chieu_rig_tong_hop() {
    let (nen, ra) = rig_tong_hop(CoRig { so_dinh: 3000, so_xuong: 40, anh_huong: 8, so_sua: 12 }, 3);
    let ra = vec![ra];
    let vung: [&dyn VungMat; 1] = [&VungTongHop];
    let mut bo = BoTron::moi(&vung, &ra, &nen).unwrap();
    assert_eq!(bo.co().3, 12);
    let (mut a, mut b) = (vec![Vec3::ZERO; nen.len()], vec![Vec3::ZERO; nen.len()]);
    let mut g = Lcg(11);
    for _ in 0..10 {
        let w = w_ngau(&mut g);
        tron(&vung, &ra, &ap_doi_bien(bo.doi_bien(), &w), &nen, &mut a);
        bo.chay(&w, &mut b).unwrap();
        assert!(lech(&a, &b) < 1e-6, "lệch {}", lech(&a, &b));
    }
}

#[test]
fn sua_them_the_gioi_va_khung() {
    let v = VungGia { dau: dau_gia() };
    let ra = vec![v.dung(&v.dau.vao(Muc::Phim)).unwrap()];
    let nen = v.dau.nv.dinh.clone();
    let vung: [&dyn VungMat; 1] = [&v];
    let mut bo = BoTron::moi(&vung, &ra, &nen).unwrap();
    bo.dat_doi_bien(&[]);
    let s = HinhSua { ten: "x".into(), kich: vec![(NutArkit::JawOpen, 0.5), (NutArkit::MouthClose, 1.0)], hinh: HinhKhung { chi_so: vec![3], delta_khung: vec![[0.0, 0.0, 0.004]] } };
    let mut w = [0.0; 52];
    w[NutArkit::JawOpen.chi_so()] = 1.0;
    w[NutArkit::MouthClose.chi_so()] = 0.5;
    let (mut a, mut b) = (vec![Vec3::ZERO; nen.len()], vec![Vec3::ZERO; nen.len()]);
    bo.chay(&w, &mut a).unwrap();
    bo.them_sua(std::slice::from_ref(&s), HeSua::TheGioi).unwrap();
    bo.chay(&w, &mut b).unwrap();
    let k = kich_hoat(&s, &w);
    assert!((b[3] - a[3] - Vec3::Z * 0.004 * k).length() < 1e-7 && (k - 0.5).abs() < 1e-7);
    assert!(a.iter().zip(&b).enumerate().all(|(i, (x, y))| i == 3 || x == y));
    // Khung đỉnh: (t, b, n) = (y, z, x) → [0, 0, d] ra thế giới là d·x.
    bo.bo_sua_them();
    let f = |_: u32, d: [f32; 3]| Vec3::new(d[2], d[0], d[1]);
    bo.them_sua(std::slice::from_ref(&s), HeSua::Khung(&f)).unwrap();
    bo.chay(&w, &mut b).unwrap();
    assert!((b[3] - a[3] - Vec3::X * 0.004 * k).length() < 1e-7);
    bo.bo_sua_them();
    bo.chay(&w, &mut b).unwrap();
    assert_eq!(a, b, "bỏ hình sửa thêm thì về như cũ");
}

#[test]
fn kich_lap_num_nhan_lap() {
    // Kiểu hình sửa Close của vùng môi: kích = jawOpen^n × mouthClose (núm lặp KHÔNG khử trùng) + mốc 0,05.
    let v = VungGia { dau: dau_gia() };
    let mut r = v.dung(&v.dau.vao(Muc::Phim)).unwrap();
    let h = |i: u32| HinhKhung { chi_so: vec![i, i + 1], delta_khung: vec![[0.001, 0.0, 0.002]; 2] };
    use NutArkit::{JawOpen as J, MouthClose as C};
    for (k, kich) in [vec![(J, 1.0), (C, 1.0)], vec![(J, 1.0), (J, 1.0), (C, 1.0)], vec![(J, 1.0), (J, 1.0), (J, 1.0), (C, 1.0)], vec![(J, 0.05), (C, 1.0)]].into_iter().enumerate() {
        r.sua.push(HinhSua { ten: format!("close{k}"), kich, hinh: h(10 * k as u32) });
    }
    let ra = vec![r];
    let nen = v.dau.nv.dinh.clone();
    let vung: [&dyn VungMat; 1] = [&v];
    let mut bo = BoTron::moi(&vung, &ra, &nen).unwrap();
    let (mut a, mut b) = (vec![Vec3::ZERO; nen.len()], vec![Vec3::ZERO; nen.len()]);
    for (j, c) in [(0.5, 1.0), (0.3, 0.7), (0.02, 1.0), (1.0, 0.4)] {
        let mut w = [0.0; 52];
        (w[J.chi_so()], w[C.chi_so()]) = (j, c);
        tron(&vung, &ra, &ap_doi_bien(bo.doi_bien(), &w), &nen, &mut a);
        bo.chay(&w, &mut b).unwrap();
        assert!(lech(&a, &b) < 1e-6, "lệch {}", lech(&a, &b));
        assert!((kich_hoat(&ra[0].sua[1], &w) - j * j * c).abs() < 1e-7, "jawOpen² × close (w thô)");
    }
    // Riêng phần hình sửa: jawOpen = 0,5, close = 1 → hình 1 (jawOpen²) dời 0,25 × delta so với nền.
    let mut w = [0.0; 52];
    (w[J.chi_so()], w[C.chi_so()]) = (0.5, 1.0);
    let mut c0 = vec![Vec3::ZERO; nen.len()];
    w[C.chi_so()] = 0.0;
    bo.chay(&w, &mut c0).unwrap();
    w[C.chi_so()] = 1.0;
    bo.chay(&w, &mut b).unwrap();
    let d = b[10] - c0[10];
    assert!((d - Vec3::new(0.001, 0.0, 0.002) * 0.25).length() < 1e-7, "{d:?}");
}

#[test]
fn doi_bien_close_mac_dinh_va_tat() {
    // Mặc định BẬT: phim_mới(j, C) = phim_cũ(j, C_hd); tắt (`&[]`) về đúng bit tham chiếu w thô.
    let v = VungGia { dau: dau_gia() };
    let mut r = v.dung(&v.dau.vao(Muc::Phim)).unwrap();
    use NutArkit::{JawOpen as J, MouthClose as C};
    r.sua.push(HinhSua { ten: "close".into(), kich: vec![(J, 1.0), (C, 1.0)], hinh: HinhKhung { chi_so: vec![5], delta_khung: vec![[0.0, 0.0, 0.004]] } });
    let ra = vec![r];
    let nen = v.dau.nv.dinh.clone();
    let vung: [&dyn VungMat; 1] = [&v];
    let mut bo = BoTron::moi(&vung, &ra, &nen).unwrap();
    assert_eq!(bo.doi_bien(), &[DOI_CLOSE][..], "mặc định bật mouthClose");
    let (mut a, mut b) = (vec![Vec3::ZERO; nen.len()], vec![Vec3::ZERO; nen.len()]);
    for (j, c) in [(0.25, 0.25), (0.5, 0.25), (0.0, 1.0), (1.0, 1.0), (0.75, 0.1)] {
        let mut w = [0.0; 52];
        (w[J.chi_so()], w[C.chi_so()]) = (j, c);
        bo.dat_doi_bien(&[DOI_CLOSE]);
        bo.chay(&w, &mut a).unwrap();
        bo.dat_doi_bien(&[]);
        bo.chay(&ap_doi_bien(&[DOI_CLOSE], &w), &mut b).unwrap();
        assert_eq!(a, b, "({j}, {c}): bật = cũ ở C hiệu dụng");
        bo.chay(&w, &mut b).unwrap();
        tron(&vung, &ra, &w, &nen, &mut a);
        assert!(lech(&a, &b) < 1e-6, "tắt = tham chiếu thô");
    }
    // Chéo Close = jaw: hình sửa Close (jaw × Close) gần đủ như Close = 1.
    bo.dat_doi_bien(&[DOI_CLOSE]);
    let mut w = [0.0; 52];
    (w[J.chi_so()], w[C.chi_so()]) = (0.25, 0.25);
    bo.chay(&w, &mut a).unwrap();
    w[C.chi_so()] = 1.0;
    bo.chay(&w, &mut b).unwrap();
    assert!(lech(&a, &b) < 0.004 * 0.25 * 1e-3, "chéo 0,25 lệch {}", lech(&a, &b));
}

#[test]
fn loi_dau_vao() {
    let v = VungGia { dau: dau_gia() };
    let mut ra = vec![v.dung(&v.dau.vao(Muc::Phim)).unwrap()];
    let nen = v.dau.nv.dinh.clone();
    let vung: [&dyn VungMat; 1] = [&v];
    assert!(BoTron::moi(&vung, &[], &nen).is_err(), "số vùng lệch");
    {
        let mut bo = BoTron::moi(&vung, &ra, &nen).unwrap();
        assert!(bo.chay(&[0.0; 52], &mut vec![Vec3::ZERO; 3]).is_err(), "out ngắn");
        let hong = HinhSua { ten: "h".into(), kich: vec![], hinh: HinhKhung { chi_so: vec![0, 1], delta_khung: vec![[0.0; 3]] } };
        assert!(bo.them_sua(&[hong], HeSua::TheGioi).is_err(), "delta ngắn");
        let vuot = HinhSua { ten: "v".into(), kich: vec![], hinh: HinhKhung { chi_so: vec![nen.len() as u32], delta_khung: vec![[0.0; 3]] } };
        assert!(bo.them_sua(&[vuot], HeSua::TheGioi).is_err(), "đỉnh vượt");
        assert_eq!(bo.co().3, 0);
    }
    ra[0].da.xuong[0] = 999;
    assert!(BoTron::moi(&vung, &ra, &nen).is_err(), "xương vượt");
}
