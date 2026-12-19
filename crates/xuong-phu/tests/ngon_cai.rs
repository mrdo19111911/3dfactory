//! Đợt 13 — da ngón cái (`ngon_cai`): tắt = `ngon::them_vao` / `them_vao2` từng bit (tay giả + Antonia); luật rò giữ Σw = 1,
//! không thêm xương vào hàng, hàng không đổi giữ bit, theo CẤU TRÚC (đổi tên xương → cùng da); `bo_lech` bỏ đúng số xương
//! của chuỗi lệch (Antonia: ngón cái hai tay, 2 khớp đầu). Chạy: `cargo test -p xuong-phu --release --test ngon_cai`.

mod chung_a;

use xuong_kieu::kieu::{BoKhung, NhanVat};
use xuong_phu::chuoi::{tao, them_chuoi};
use xuong_phu::gia::ban_tay_gia;
use xuong_phu::kieu::XuongPhu;
use xuong_phu::ngon::{them_vao, them_vao2, CauHinhNgon, CauHinhNgon2};
use xuong_phu::ngon_cai::{ro::{don_ro, goc_ke, ma_chuoi}, them_vao as them_cai, CauHinhNgonCai};

fn tay_gia() -> NhanVat {
    let ds: Vec<Box<dyn XuongPhu>> = ["xoan", "ban_le", "khop_cau"].iter().map(|l| tao(l).unwrap()).collect();
    them_chuoi(&ban_tay_gia(true), &ds).unwrap()
}

fn antonia() -> NhanVat {
    let v = chung_a::nap("phu_antonia_f32");
    xuong_phu::cau_hinh::them_mac_dinh(&chung_a::nv_goc(&v)).unwrap()
}

fn tat_trung_bit(nv: &NhanVat) {
    assert_eq!(them_cai(nv, &CauHinhNgonCai::default()).unwrap(), *nv, "mặc định = y nguyên");
    for co_so in [CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ..Default::default() }, CauHinhNgon2::GOC_KE2] {
        let ch = CauHinhNgonCai { co_so, ..Default::default() };
        assert_eq!(them_cai(nv, &ch).unwrap(), them_vao2(nv, &co_so).unwrap(), "ro tắt, bo_lech 0 = them_vao2");
    }
    let g = CauHinhNgonCai { co_so: CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ..Default::default() }, ..Default::default() };
    assert_eq!(them_cai(nv, &g).unwrap(), them_vao(nv, &CauHinhNgon::GOC_GON).unwrap());
}

#[test]
fn tat_trung_tung_bit_tay_gia() {
    tat_trung_bit(&tay_gia());
}

#[test]
fn tat_trung_tung_bit_antonia() {
    tat_trung_bit(&antonia());
}

/// Luật rò (`RO_THU`, và bản mọi chuỗi): Σw giữ, số xương/hàng không tăng, xương mới không xuất hiện, hàng đổi giảm dần,
/// hàng không đổi giữ bit; Antonia: chỉ đỉnh của chuỗi lệch (ngón cái) đổi khi `goc_lech` = 0,3.
#[test]
fn ro_chuan_hoa_va_khong_them_xuong() {
    let nv = antonia();
    for (ro, chi_lech) in [(CauHinhNgonCai::RO_THU, true), (xuong_phu::ngon_cai::ro::CauHinhRo { goc_lech: 0.0, ..CauHinhNgonCai::RO_THU }, false)] {
        let (ra, dem) = don_ro(&nv, &ro).unwrap();
        let (a, b) = (nv.da.as_ref().unwrap(), ra.da.as_ref().unwrap());
        let mut doi = 0;
        for v in 0..a.so_dinh() {
            let ((x0, w0), (x1, w1)) = (a.hang(v), b.hang(v));
            if (x0, w0) == (x1, w1) {
                continue;
            }
            doi += 1;
            let (s0, s1): (f32, f32) = (w0.iter().sum(), w1.iter().sum());
            assert!((s0 - s1).abs() < 1e-5, "Σw đỉnh {v}: {s0} → {s1}");
            assert!(x1.len() <= x0.len() && x1.iter().all(|x| x0.contains(x)), "đỉnh {v} thêm xương");
            assert!(w1.windows(2).all(|p| p[0] >= p[1]), "đỉnh {v} không giảm dần");
        }
        assert!(doi > 0 && doi == dem.iter().sum::<usize>(), "đỉnh đổi {doi} vs đếm {dem:?}");
        let (_, goc) = ma_chuoi(&nv.khung);
        for (i, &d) in dem.iter().enumerate() {
            if chi_lech && goc_ke(&nv.khung, &goc, i) < 0.3 {
                assert_eq!(d, 0, "chuỗi {i} không lệch mà đổi");
            }
        }
        assert_eq!(ra.khung, nv.khung);
    }
}

/// Đổi tên mọi xương (luật chỉ theo cấu trúc) ⇒ cùng da sau luật rò.
#[test]
fn ro_theo_cau_truc() {
    let nv = antonia();
    let mut x = nv.khung.xuong.clone();
    x.iter_mut().enumerate().for_each(|(i, b)| b.ten = format!("q{i}"));
    let nv2 = NhanVat { khung: BoKhung::moi(x, Vec::new()).unwrap(), ..nv.clone() };
    let ro = xuong_phu::ngon_cai::ro::CauHinhRo { goc_lech: 0.0, ..CauHinhNgonCai::RO_THU };
    assert_eq!(don_ro(&nv, &ro).unwrap().0.da, don_ro(&nv2, &ro).unwrap().0.da);
}

/// `DE_XUAT_CAI` (bo_lech 2): Antonia mất đúng xương sửa của 2 khớp đầu ngón cái hai tay (gốc gọn 2 + MCP 3×4 = 14 mỗi
/// tay ⇒ 28) so với `GOC_GON`; chỉ ngón cái là chuỗi lệch (≥ 0,3 rad); số xương/đỉnh ≤ 6 như `GOC_GON`.
#[test]
fn bo_lech_so_xuong() {
    let nv = antonia();
    let (_, goc) = ma_chuoi(&nv.khung);
    let lech: Vec<usize> = (0..goc.len()).filter(|&i| goc_ke(&nv.khung, &goc, i) >= 0.3).collect();
    assert_eq!(lech.len(), 2, "Antonia: 2 chuỗi lệch (ngón cái hai tay)");
    for &i in &lech {
        let ten = nv.khung.vrm_cua(goc[i].1).map(|t| t.ten()).unwrap_or("");
        assert!(ten.contains("Thumb"), "chuỗi lệch {ten}");
    }
    let gg = them_vao(&nv, &CauHinhNgon::GOC_GON).unwrap();
    let de = them_cai(&nv, &CauHinhNgonCai::DE_XUAT_CAI).unwrap();
    let them = |a: &NhanVat| a.khung.so_xuong() - nv.khung.so_xuong();
    println!("xương ngón: GOC_GON +{}, DE_XUAT_CAI +{}", them(&gg), them(&de));
    assert_eq!(them(&gg) - them(&de), 28);
    assert!(de.da.as_ref().unwrap().nhieu_nhat() <= gg.da.as_ref().unwrap().nhieu_nhat().max(6));
    let d = de.da.as_ref().unwrap();
    assert!((0..d.so_dinh()).all(|v| (d.hang(v).1.iter().sum::<f32>() - 1.0).abs() < 1e-5), "Σw = 1");
}
