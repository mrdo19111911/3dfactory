//! Đợt 14 — thang gốc 4 ngón (`ngon::goc4`): tắt = `ngon::them_vao(GOC_GON)` từng bit; Σw = 1, ≤ 6 xương/hàng, hàng
//! ngoài cặp (bàn, đốt 1) giữ bit; theo CẤU TRÚC (đổi tên → cùng da); xương thang quay đúng f·θ quanh tâm khớp.
//! Chạy: `cargo test -p xuong-phu --release --test ngon_goc`.

mod chung_a;

use xuong_kieu::kieu::{nghi_cuc_bo, BoKhung, NhanVat, Quat, TuThe, Vec3};
use xuong_phu::chuoi::{tao, them_chuoi};
use xuong_phu::gia::ban_tay_gia;
use xuong_phu::kieu::{GhiPhu, XuongPhu};
use xuong_phu::ngon::goc4::{khop_goc, them_vao, CauHinhGoc4, KHOA_GOC4};
use xuong_phu::ngon::{self, CauHinhNgon};

fn tay_gia() -> NhanVat {
    let ds: Vec<Box<dyn XuongPhu>> = ["xoan", "ban_le", "khop_cau"].iter().map(|l| tao(l).unwrap()).collect();
    them_chuoi(&ban_tay_gia(true), &ds).unwrap()
}

fn antonia() -> NhanVat {
    let v = chung_a::nap("phu_antonia_f32");
    xuong_phu::cau_hinh::them_mac_dinh(&chung_a::nv_goc(&v)).unwrap()
}

fn tat_trung_bit(nv: &NhanVat) {
    assert_eq!(them_vao(nv, &CauHinhGoc4::default()).unwrap(), *nv, "mặc định = y nguyên");
    let gg = ngon::them_vao(nv, &CauHinhNgon::GOC_GON).unwrap();
    for ch in [CauHinhGoc4 { so_vong: 0, ..CauHinhGoc4::DE_XUAT_GOC }, CauHinhGoc4 { tron: 0.0, ..CauHinhGoc4::DE_XUAT_GOC }] {
        assert_eq!(them_vao(nv, &ch).unwrap(), gg, "tắt = GOC_GON từng bit");
    }
}

/// Kiểm da của ứng viên: Σw = 1, ≤ 6/hàng, hàng không dính cột bàn/đốt 1/múi gốc giữ bit; trả số hàng đổi.
fn kiem_da(nv: &NhanVat, ch: &CauHinhGoc4) -> usize {
    let nen = ngon::them_vao(nv, &CauHinhNgon::GOC_GON).unwrap();
    let ra = them_vao(nv, ch).unwrap();
    let goc = khop_goc(&nen, ch.goc_lech);
    assert_eq!(ra.khung.so_xuong(), nen.khung.so_xuong() + goc.len() * ch.so_vong, "số xương thang");
    let (a, b) = (nen.da.as_ref().unwrap(), ra.da.as_ref().unwrap());
    let ten = |i: u32| nen.khung.xuong[i as usize].ten.clone();
    let dinh_cap = |c: u32| goc.iter().any(|&(bb, d)| c as usize == bb || c as usize == d
        || ten(c).starts_with(&format!("{}_sua", nen.khung.xuong[d].ten)));
    let mut doi = 0;
    for v in 0..a.so_dinh() {
        let ((x0, w0), (x1, w1)) = (a.hang(v), b.hang(v));
        let s: f32 = w1.iter().sum();
        assert!((s - 1.0).abs() < 1e-5, "Σw đỉnh {v} = {s}");
        assert!(x1.len() <= ch.k_dinh.max(x0.len()), "đỉnh {v}: {} xương", x1.len());
        if (x0, w0) != (x1, w1) {
            doi += 1;
            assert!(x0.iter().any(|&c| dinh_cap(c)), "đỉnh {v} đổi mà không dính cặp gốc");
        }
    }
    let ghi = GhiPhu::doc_tu(&ra).unwrap();
    assert_eq!(ghi.iter().filter(|g| g.bo_sung.contains_key(KHOA_GOC4)).count(), goc.len());
    doi
}

#[test]
fn tat_trung_tung_bit_tay_gia() {
    tat_trung_bit(&tay_gia());
}

#[test]
fn tat_trung_tung_bit_antonia() {
    tat_trung_bit(&antonia());
}

#[test]
fn chuan_hoa_antonia() {
    let nv = antonia();
    let goc = khop_goc(&nv, 0.3);
    assert_eq!(goc.len(), 8, "Antonia: 4 ngón dài × 2 tay (bỏ ngón cái lệch)");
    for ch in [CauHinhGoc4::DE_XUAT_GOC, CauHinhGoc4 { thay_goc: false, so_vong: 2, tron: 0.5, ..CauHinhGoc4::DE_XUAT_GOC },
               CauHinhGoc4 { goc_lech: 0.0, ..CauHinhGoc4::DE_XUAT_GOC }] {
        let doi = kiem_da(&nv, &ch);
        println!("{ch:?}: hàng đổi {doi}");
        assert!(doi > 0);
    }
}

#[test]
fn chuan_hoa_tay_gia() {
    let nv = tay_gia();
    assert!(kiem_da(&nv, &CauHinhGoc4 { goc_lech: 0.0, ..CauHinhGoc4::DE_XUAT_GOC }) > 0);
}

/// Đổi tên mọi xương (luật chỉ theo cấu trúc) ⇒ cùng da, cùng số xương.
#[test]
fn theo_cau_truc() {
    let nv = antonia();
    let mut x = nv.khung.xuong.clone();
    x.iter_mut().enumerate().for_each(|(i, b)| b.ten = format!("q{i}"));
    let nv2 = NhanVat { khung: BoKhung::moi(x, Vec::new()).unwrap(), ..nv.clone() };
    let (a, b) = (them_vao(&nv, &CauHinhGoc4::DE_XUAT_GOC).unwrap(), them_vao(&nv2, &CauHinhGoc4::DE_XUAT_GOC).unwrap());
    assert_eq!(a.da, b.da);
    assert_eq!(a.khung.so_xuong(), b.khung.so_xuong());
}

/// Đốt 1 quay θ (cục bộ) ⇒ xương thang k quay đúng f_k·θ quanh CÙNG trục, đầu xương giữ ở tâm khớp.
#[test]
fn thang_quay_dung_phan() {
    let ra = them_vao(&antonia(), &CauHinhGoc4::DE_XUAT_GOC).unwrap();
    let kh = &ra.khung;
    let ghi: Vec<GhiPhu> = GhiPhu::doc_tu(&ra).unwrap().into_iter().filter(|g| g.bo_sung.contains_key(KHOA_GOC4)).collect();
    let ngon_x = ngon::Ngon::default();
    for g in &ghi {
        let d = kh.vi_tri(g.duoi.as_deref().unwrap()).unwrap();
        let mut tt = TuThe { cuc_bo: nghi_cuc_bo(kh), hinh: Vec::new() };
        let q = Quat::from_axis_angle(Vec3::new(1.0, 0.0, 0.2).normalize(), 1.4);
        tt.cuc_bo[d].r = (tt.cuc_bo[d].r * q).normalize();
        ngon_x.tinh(g, kh, &mut tt).unwrap();
        let n0 = nghi_cuc_bo(kh);
        for (t, &f) in g.ten.iter().zip(&g.he_so) {
            let j = kh.vi_tri(t).unwrap();
            let lech = n0[j].r.inverse() * tt.cuc_bo[j].r; // cục bộ theo hệ nghỉ của thang (= hệ nghỉ đốt 1)
            let goc = 2.0 * lech.xyz().length().atan2(lech.w.abs());
            assert!((goc - f * 1.4).abs() < 1e-4, "{t}: góc {goc} vs {}", f * 1.4);
            assert!(lech.xyz().normalize().dot(q.xyz().normalize()).abs() > 0.9999, "{t}: trục lệch");
            assert!((tt.cuc_bo[j].t - n0[j].t).length() < 1e-6, "{t}: dời đầu xương");
        }
    }
}
