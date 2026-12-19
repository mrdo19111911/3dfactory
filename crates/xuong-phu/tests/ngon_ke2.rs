//! Đợt 13 — luật kẽ (`ngon::ke2`, `CauHinhNgon2`, `them_vao2`): tắt = trùng từng bit; dốc tuyến tính sẵn là điểm bất
//! động; hàng một chuỗi giữ nguyên bit; Σw giữ; số xương/đỉnh không tăng; luật theo CẤU TRÚC (đổi tên mọi xương → cùng
//! kết quả); cặp chuỗi lệch góc > `ram_goc` không bị đổi; `GOC_KE2` chạy trên bàn tay giả 2 tay.
//! Số đo cổng: `xuong-do-da/tests/ngon4_cong.rs`. Chạy: `cargo test -p xuong-phu --release --test ngon_ke2`.

use xuong_kieu::kieu::{BoKhung, Mat4, NhanVat};
use xuong_phu::chuoi::{ba_loai, them_chuoi};
use xuong_phu::gia::ban_tay_gia;
use xuong_phu::ngon::ke2::{tron_ke, CauHinhKe2};
use xuong_phu::ngon::ke_gia::tay_ke_gia;
use xuong_phu::ngon::{them_vao, them_vao2, CauHinhNgon, CauHinhNgon2};

fn doc(ram: f64, ram_goc: f64) -> CauHinhKe2 {
    CauHinhKe2 { ram, ram_goc, k_max: 6, ..Default::default() }
}

fn hang(nv: &NhanVat, v: usize) -> (Vec<u32>, Vec<f32>) {
    let (x, w) = nv.da.as_ref().unwrap().hang(v);
    (x.to_vec(), w.to_vec())
}

#[test]
fn tat_trung_tung_bit() {
    let nv = them_chuoi(&ban_tay_gia(true), &ba_loai()).unwrap();
    assert_eq!(them_vao2(&nv, &CauHinhNgon2::default()).unwrap(), nv);
    assert_eq!(tron_ke(&nv, &[], &CauHinhKe2::default()).unwrap(), nv);
    let g = CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ..Default::default() };
    assert_eq!(them_vao2(&nv, &g).unwrap(), them_vao(&nv, &CauHinhNgon::GOC_GON).unwrap(), "ke2 tắt = them_vao");
    assert!(CauHinhKe2::default().tat() && !CauHinhNgon2::GOC_KE2.ke2.tat());
}

/// Lưới giả có trọng số giữa hai chuỗi tuyến tính theo x (đúng hướng nối hai gốc) ⇒ dốc là điểm bất động.
#[test]
fn doc_tuyen_tinh_la_diem_bat_dong() {
    let nv = tay_ke_gia();
    let ra = tron_ke(&nv, &[], &doc(2.0, 0.0)).unwrap();
    let mut lech = 0f32;
    for v in 0..nv.dinh.len() {
        let ((x0, w0), (x1, w1)) = (hang(&nv, v), hang(&ra, v));
        let mut a: Vec<(u32, f32)> = x0.into_iter().zip(w0).collect();
        let mut b: Vec<(u32, f32)> = x1.into_iter().zip(w1).collect();
        a.sort_by_key(|e| e.0);
        b.sort_by_key(|e| e.0);
        assert_eq!(a.iter().map(|e| e.0).collect::<Vec<_>>(), b.iter().map(|e| e.0).collect::<Vec<_>>(), "đỉnh {v}");
        lech = a.iter().zip(&b).map(|(p, q)| (p.1 - q.1).abs()).fold(lech, f32::max);
    }
    assert!(lech < 1e-5, "lệch {lech}");
}

/// Trọng số dốc GẮT (bậc ở giữa kẽ): sau luật, hàng một chuỗi giữ bit, Σw giữ, số xương không tăng, tỉ lệ ở giữa kẽ
/// về gần dốc tuyến tính.
#[test]
fn doc_gat_duoc_trai_ra() {
    let mut nv = tay_ke_gia();
    let da = nv.da.as_mut().unwrap();
    // làm gắt: mỗi hàng, đổi trọng số đốt 1 hai chuỗi (cột 2,4 / 4,6 …) theo mũ 4
    for v in 0..da.so_dinh() {
        let (a, b) = (da.con_tro[v] as usize, da.con_tro[v + 1] as usize);
        let tong: f32 = da.trong_so[a..b].iter().sum();
        let mu: Vec<f32> = da.trong_so[a..b].iter().map(|w| w.powi(4)).collect();
        let tm: f32 = mu.iter().sum();
        da.trong_so[a..b].iter_mut().zip(&mu).for_each(|(w, m)| *w = m / tm * tong);
    }
    let ra = tron_ke(&nv, &[], &doc(2.0, 0.0)).unwrap();
    let mut doi = 0;
    for v in 0..nv.dinh.len() {
        let ((x0, w0), (x1, w1)) = (hang(&nv, v), hang(&ra, v));
        let (s0, s1): (f32, f32) = (w0.iter().sum(), w1.iter().sum());
        assert!((s0 - s1).abs() < 1e-5, "Σw đỉnh {v}");
        assert!(x1.len() <= x0.len(), "đỉnh {v} tăng xương");
        let chuoi = |x: &[u32]| x.iter().filter(|&&b| b >= 2).map(|&b| (b - 2) / 2).collect::<std::collections::BTreeSet<_>>();
        if chuoi(&x0).len() < 2 {
            assert_eq!((&x0, &w0), (&x1, &w1), "hàng một chuỗi đỉnh {v} phải giữ bit");
        } else {
            doi += (w0 != w1) as usize;
        }
    }
    assert!(doi > 0, "không hàng nào đổi");
}

/// Đổi tên mọi xương (luật chỉ theo cấu trúc) ⇒ cùng da.
#[test]
fn theo_cau_truc() {
    let nv = tay_ke_gia();
    let mut x = nv.khung.xuong.clone();
    x.iter_mut().enumerate().for_each(|(i, b)| b.ten = format!("q{i}"));
    let nv2 = NhanVat { khung: BoKhung::moi(x, Vec::new()).unwrap(), ..nv.clone() };
    let ch = doc(2.0, 0.0);
    assert_eq!(tron_ke(&nv, &[], &ch).unwrap().da, tron_ke(&nv2, &[], &ch).unwrap().da);
}

/// Xoay đốt 1 chuỗi giữa 0,5 rad ⇒ với `ram_goc` = 0,3 mọi cặp KỀ (đều chứa chuỗi giữa) bị loại ⇒ da y nguyên.
#[test]
fn cap_lech_goc_khong_doi() {
    let mut nv = tay_ke_gia();
    let mut x = nv.khung.xuong.clone();
    let i = x.iter().position(|b| b.ten == "n11").unwrap();
    x[i].nghi = Mat4::from_translation(x[i].nghi.w_axis.truncate()) * Mat4::from_rotation_z(0.5);
    nv.khung = BoKhung::moi(x, Vec::new()).unwrap();
    let ra = tron_ke(&nv, &[], &doc(2.0, 0.3)).unwrap();
    assert_eq!(ra.da, nv.da, "mọi cặp kề có chuỗi giữa (lệch 0,5 rad) ⇒ không đổi");
}

#[test]
fn goc_ke2_chay_tren_tay_gia() {
    let nv = them_chuoi(&ban_tay_gia(true), &ba_loai()).unwrap();
    let a = them_vao(&nv, &CauHinhNgon::GOC_GON).unwrap();
    let b = them_vao2(&nv, &CauHinhNgon2::GOC_KE2).unwrap();
    assert_eq!(a.khung, b.khung, "ke2 không thêm xương");
    assert_eq!(a.ghi_chu, b.ghi_chu);
    let (da, db) = (a.da.as_ref().unwrap(), b.da.as_ref().unwrap());
    assert!(db.nhieu_nhat() <= da.nhieu_nhat().max(6));
    for v in 0..a.dinh.len() {
        let (s0, s1): (f32, f32) = (da.hang(v).1.iter().sum(), db.hang(v).1.iter().sum());
        assert!((s0 - s1).abs() < 1e-5);
    }
}

/// `them_vao3` tắt ke3 = `them_vao2` từng bit; bật ép K chỉ đổi bảng K ghi khớp gốc (khung, da giữ nguyên).
#[test]
fn ke3_tat_trung_bit_va_chi_doi_bang_k() {
    use xuong_phu::kieu::GhiPhu;
    use xuong_phu::ngon::ke3::CauHinhKe3;
    use xuong_phu::ngon::{them_vao3, CauHinhNgon3};
    let nv = them_chuoi(&ban_tay_gia(true), &ba_loai()).unwrap();
    assert_eq!(them_vao3(&nv, &CauHinhNgon3::default()).unwrap(), nv);
    let c2 = CauHinhNgon2::GOC_KE2;
    let a = them_vao2(&nv, &c2).unwrap();
    assert_eq!(them_vao3(&nv, &CauHinhNgon3 { ngon2: c2, ..Default::default() }).unwrap(), a);
    let b = them_vao3(&nv, &CauHinhNgon3 { ngon2: c2, ke3: CauHinhKe3 { k_ep: 0.1, ..Default::default() } }).unwrap();
    assert_eq!((&a.khung, &a.da), (&b.khung, &b.da));
    let (ga, gb) = (GhiPhu::doc_tu(&a).unwrap(), GhiPhu::doc_tu(&b).unwrap());
    let doi = ga.iter().zip(&gb).filter(|(x, y)| x != y).count();
    assert!(doi > 0 && doi < ga.len(), "chỉ ghi khớp gốc đổi: {doi}/{}", ga.len());
}
