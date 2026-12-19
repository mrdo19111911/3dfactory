//! DA-5.2 đợt 12 "vai": ứng viên `CauHinhPhu16` (A đối xứng hoá trọng số quanh khớp cầu, B bảng K khớp cầu theo
//! thể tích đoạn chi). Tắt = `them_theo` từng bit; A đúng phép trung bình gương trên nhân vật nhỏ; B chỉ đổi bảng K
//! của khớp cầu.

use xuong_kieu::kieu::{BoKhung, Da, LopXuong, Mat4, NhanVat, Vec3, Xuong};
use xuong_phu::cau_hinh::{them_theo, CauHinhPhu};
use xuong_phu::cau_hinh_16::{them_theo_16, CauHinhPhu16};
use xuong_phu::doi_xung::{bang_doi_dinh, bang_doi_xuong, doi_xung_hoa_quanh};
use xuong_phu::kieu::GhiPhu;

fn nhan_vat_gia() -> Vec<NhanVat> {
    vec![xuong_phu::gia_ong::ong_thu(), xuong_phu::gia_khop::vai_gia(), xuong_phu::gia_khop::hang_gia()]
}

#[test]
fn mac_dinh_tat_trung_tung_bit() {
    assert!(CauHinhPhu16::default().la_tat());
    for nv in nhan_vat_gia() {
        assert_eq!(them_theo_16(&nv, &CauHinhPhu16::default()).unwrap(), them_theo(&nv, &CauHinhPhu::default()).unwrap());
    }
}

/// B: cùng xương, cùng trọng số; chỉ bảng K của ghi khớp cầu được đo lại (bản lề, xoắn y nguyên).
#[test]
fn doan_chi_chi_doi_bang_khop_cau() {
    let c = CauHinhPhu16 { k_doan_chi: true, ..CauHinhPhu16::default() };
    for nv in nhan_vat_gia() {
        let a = them_theo(&nv, &CauHinhPhu::default()).unwrap();
        let b = them_theo_16(&nv, &c).unwrap();
        assert_eq!((&a.khung, &a.da), (&b.khung, &b.da));
        let (ga, gb) = (GhiPhu::doc_tu(&a).unwrap(), GhiPhu::doc_tu(&b).unwrap());
        assert_eq!(ga.len(), gb.len());
        for (x, y) in ga.iter().zip(&gb) {
            assert_eq!((&x.loai, &x.ten, &x.he_so), (&y.loai, &y.ten, &y.he_so));
            if x.loai != "khop_cau" {
                assert_eq!(x.bang_k, y.bang_k);
            } else if let Some(k) = &y.bang_k {
                assert!(k.k.iter().all(|v| v.is_finite() && v.abs() <= c.co_so.k_tran + 1e-9));
            }
        }
    }
}

fn xuong(ten: &str, cha: Option<usize>, x: f32) -> Xuong {
    Xuong { ten: ten.into(), cha, nghi: Mat4::from_translation(Vec3::new(x, 0.0, 0.0)), dai: 0.1, lop: LopXuong::Chinh }
}

/// Nhân vật nhỏ: gốc giữa + xương trái (x = 0,1) + phải (x = −0,1); đỉnh 0/1 là cặp gương, đỉnh 2 giữa thân.
fn nho() -> NhanVat {
    let khung = BoKhung::moi(vec![xuong("goc", None, 0.0), xuong("trai", Some(0), 0.1), xuong("phai", Some(0), -0.1)],
                             vec![]).unwrap();
    let da = Da { con_tro: vec![0, 2, 4, 5], xuong: vec![1, 0, 2, 0, 0], trong_so: vec![0.7, 0.3, 0.5, 0.5, 1.0] };
    NhanVat { ten: "nho".into(), dinh: vec![Vec3::new(0.2, 0.0, 0.0), Vec3::new(-0.2, 0.0, 0.0), Vec3::new(0.0, 0.5, 0.0)],
              tam: vec![[0, 1, 2]], khung, da: Some(da), ..Default::default() }
}

#[test]
fn bang_guong_dinh_va_xuong() {
    let nv = nho();
    let d: Vec<glam::DVec3> = nv.dinh.iter().map(|p| p.as_dvec3()).collect();
    assert_eq!(bang_doi_dinh(&d, 1e-5), vec![Some(1), Some(0), Some(2)]);
    assert_eq!(bang_doi_xuong(&nv.khung, 1e-3), vec![Some(0), Some(2), Some(1)]);
}

#[test]
fn doi_xung_hoa_trung_binh_guong() {
    let (ra, tk) = doi_xung_hoa_quanh(&nho(), &[1]).unwrap();
    let da = ra.da.unwrap();
    let hang = |v: usize| { let (x, w) = da.hang(v); x.iter().copied().zip(w.iter().copied()).collect::<Vec<_>>() };
    let gan = |a: Vec<(u32, f32)>, b: Vec<(u32, f32)>| {
        assert_eq!(a.len(), b.len());
        a.iter().zip(&b).for_each(|(p, q)| assert!(p.0 == q.0 && (p.1 - q.1).abs() < 1e-6, "{a:?} != {b:?}"));
    };
    gan(hang(0), vec![(1, 0.6), (0, 0.4)]);
    gan(hang(1), vec![(2, 0.6), (0, 0.4)]);
    assert_eq!(hang(2), vec![(0, 1.0)]); // không chạm xương khớp → giữ nguyên
    assert_eq!((tk.dinh_doi, tk.dinh_bo), (2, 0));
    assert!((tk.lech_w_max - 0.2).abs() < 1e-6);
}

/// Không có xương gốc nào → không đỉnh nào đổi (trùng từng bit).
#[test]
fn doi_xung_khong_goc_giu_nguyen() {
    let nv = nho();
    assert_eq!(doi_xung_hoa_quanh(&nv, &[]).unwrap().0, nv);
}
