//! DA-3.1: thể tích trụ kín, bất biến, dữ liệu giả đúng số đếm, mọi thân giả gọi được không panic.

use xuong_do_da::kieu::*;
use xuong_do_da::{gia, the_tich::*};
use xuong_kieu::kieu::*;

#[test]
fn tru_kin_64_lech_duoi_0_5_phan_tram() {
    let (r, h) = (0.05f32, 0.3f32);
    let (dinh, tam) = gia::tru_kin(r, h, 64);
    let v = the_tich_co_dau(&dinh, &tam);
    let lech = (v / gia::the_tich_tru(r, h) - 1.0).abs();
    println!("tru 64: V = {v:.6e}, pi r^2 h = {:.6e}, lech = {:.4} %", gia::the_tich_tru(r, h), lech * 100.0);
    assert!(v > 0.0, "pháp tuyến phải hướng ra ngoài");
    assert!(lech <= 0.005, "lệch {lech}");
    // đúng bằng thể tích đa giác đều (chỉ còn sai số làm tròn)
    assert!((v / gia::the_tich_tru_da_giac(r, h, 64) - 1.0).abs() < 1e-5);
    assert!((the_tich_kin(&dinh, &tam) - v).abs() < 1e-15);
}

#[test]
fn bat_bien_tinh_tien_xoay() {
    let (dinh, tam) = gia::tru_kin(0.05, 0.3, 64);
    let v = the_tich_co_dau(&dinh, &tam);
    let m = Mat4::from_rotation_translation(Quat::from_euler(glam::EulerRot::XYZ, 0.7, -1.2, 2.1), Vec3::new(3.0, -5.0, 8.0));
    let d2: Vec<Vec3> = dinh.iter().map(|&p| m.transform_point3(p)).collect();
    let v2 = the_tich_co_dau(&d2, &tam);
    assert!((v2 / v - 1.0).abs() <= 1e-5, "{v} vs {v2}");
}

#[test]
fn dao_chieu_doi_dau() {
    let (dinh, tam) = gia::tru_kin(0.05, 0.3, 64);
    let nguoc: Vec<[u32; 3]> = tam.iter().map(|t| [t[0], t[2], t[1]]).collect();
    let (v, vn) = (the_tich_co_dau(&dinh, &tam), the_tich_co_dau(&dinh, &nguoc));
    assert!(v > 0.0 && vn < 0.0 && (v + vn).abs() < 1e-12);
}

#[test]
fn ong_gap_the_tich() {
    let o = gia::ong_gap_90(0.04, 0.4, 48, 20);
    let (v0, v1) = (the_tich_co_dau(&o.nghi, &o.tam), the_tich_co_dau(&o.gap, &o.tam));
    assert!((v0 / gia::the_tich_tru_da_giac(0.04, 0.4, 48) - 1.0).abs() < 1e-5);
    // gập cứng không trộn: chỉ dải nối bị kéo → thể tích có dấu đổi ít (≈ −2,5 %), vẫn dương
    assert!(v1 > 0.0 && (v1 / v0 - 1.0).abs() < 0.05, "{v0} vs {v1}");
    assert!(o.nghi.iter().zip(&o.gap).any(|(a, b)| a != b));
}

/// Đoạn p→q cắt phần trong tam giác t (Möller–Trumbore, f64) — phép thử độc lập với crate.
fn cat(p: Vec3, q: Vec3, t: [Vec3; 3]) -> bool {
    // cùng quy ước module thật: nới f64 trước khi trừ, nhân f = 1/det
    let (p, q, t) = (p.as_dvec3(), q.as_dvec3(), t.map(|x| x.as_dvec3()));
    let (d, e1, e2) = (q - p, t[1] - t[0], t[2] - t[0]);
    let h = d.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1e-18 {
        return false;
    }
    let (f, s) = (1.0 / det, p - t[0]);
    let u = f * s.dot(h);
    let qq = s.cross(e1);
    let v = f * d.dot(qq);
    let tt = f * e2.dot(qq);
    let e = 1e-9;
    u > e && v > e && u + v < 1.0 - e && tt > e && tt < 1.0 - e
}

#[test]
fn bo_xuyen_dung_so_cap() {
    let (dinh, tam) = gia::bo_xuyen();
    let tg = |k: usize| tam[k].map(|i| dinh[i as usize]);
    let mut dem = 0;
    let mut cat_hinh_hoc = 0;
    for i in 0..tam.len() {
        for j in i + 1..tam.len() {
            let xuyen = (0..3).any(|k| cat(tg(i)[k], tg(i)[(k + 1) % 3], tg(j)))
                || (0..3).any(|k| cat(tg(j)[k], tg(j)[(k + 1) % 3], tg(i)));
            cat_hinh_hoc += xuyen as usize;
            let chung = tam[i].iter().any(|a| tam[j].contains(a));
            dem += (xuyen && !chung) as usize;
        }
    }
    assert_eq!(dem, gia::SO_CAP_XUYEN);
    assert_eq!(cat_hinh_hoc, gia::SO_CAP_XUYEN + 1, "cặp chung đỉnh (0,4) phải cắt về hình học");
}

#[test]
fn bo_lat_dung_so_dem() {
    let (nghi, moi, tam) = gia::bo_lat();
    assert_eq!(tam.len(), gia::SO_TAM_BO_LAT);
    let n = |d: &[Vec3], t: &[u32; 3]| {
        let [a, b, c] = t.map(|i| d[i as usize]);
        (b - a).cross(c - a)
    };
    let lat = tam.iter().filter(|t| n(&nghi, t).dot(n(&moi, t)) < 0.0).count();
    assert_eq!(lat, gia::SO_TAM_LAT);
}

#[test]
fn doi_xung_lech_1mm() {
    let l = gia::luoi_doi_xung_lech();
    let lech = (0..l.dinh.len())
        .map(|i| {
            let p = l.dinh[l.doi[i] as usize];
            (Vec3::new(-p.x, p.y, p.z) - l.dinh[i]).length()
        })
        .fold(0.0f32, f32::max);
    assert!((lech - gia::LECH_CAI_SAN).abs() < 1e-6, "{lech}");
    assert!(l.tam.iter().flatten().all(|&i| (i as usize) < l.dinh.len()));
}

struct DungYen;
impl GanDa for DungYen {
    fn chuan_bi(&mut self, _nv: &NhanVat) {}
    fn gan(&self, _m: &[Mat4], dinh_nghi: &[Vec3], ra: &mut [Vec3]) {
        ra.copy_from_slice(dinh_nghi);
    }
}

#[test]
fn than_gia_khong_panic() {
    use xuong_do_da::*;
    let nv = gia::nhan_vat_tru(0.05, 0.3, 16);
    let (d, t, m) = (&nv.dinh, &nv.tam, [Mat4::IDENTITY]);
    let vk = VungKhop::moi(0);
    let _ = (vung::ho(&nv.khung, 0), vung::dinh_ho(&nv, 0), vung::doc_truc(&nv, 0, d));
    let _ = (vung::dinh_doan(&nv, 0, 0.0, 1.0), vung::tam_doan(&nv, 0, 0.0, 1.0));
    let _ = (the_tich_doan(&nv, d, &vk), ti_le_the_tich(&nv, d, &vk));
    let _ = (the_tich_than::thanh_phan(d.len(), t), the_tich_than::ti_le_the_tich_than(&nv, d));
    let _ = (ban_kinh::ban_kinh_cac_lat(&nv, d, 0, 16, 0.0, 1.0), ban_kinh::ti_le_ban_kinh(&nv, d, &vk));
    let _ = (lat::phap_mat(d, t), lat::xoay_tron(&nv, &m), lat::dem_lat(&nv, &m, d, t));
    let b = bvh::Bvh::dung(d, t);
    let _ = (b.cap_chong(), bvh::cap_chong_vet_can(d, t));
    let _ = (xuyen::doan_cat_tam(d[0], d[1], [d[2], d[3], d[4]]), xuyen::xuyen_them(d, d, t));
    let _ = (gian::do_gian(d, d, t), nep::nhi_dien(d, t), nep::nep_moi(d, d, t));
    let _ = mom::loi_lom_mm(d, d, &[0, 1], Vec3::ZERO, Vec3::ZERO, mom::BAN_KINH_MOM);
    let doi = doi_xung::bang_doi(d, 1e-4);
    let _ = doi_xung::lech_trai_phai(d, &doi, &[0, 1]);
    let _ = (tu_the_chuan::bo_17(&nv), tu_the_chuan::bo_6_toc(&nv));
    for ten in tu_the_chuan::TEN_17 {
        let ng = nguong::nguong(ten, CapCong::P);
        let _ = nguong::kiem(&ChiSo::default(), &ng);
    }
    let kq = chay_cong(&nv, &DungYen, &[], CapCong::N);
    let _ = (bao_cao::bang_chu(&kq), bao_cao::json(&kq), bao_cao::doc_json("{}"));
    let kd = tim_he_so::KhoangDo { ten: "k".into(), tu: 0.0, den: 1.0, so_buoc: 3 };
    let _ = tim_he_so::do_luoi(&[kd], &ChiSo::default(), |_| ChiSo::default());
    let _ = tim_he_so::muc_tieu(&ChiSo::default(), &ChiSo::default());
}
