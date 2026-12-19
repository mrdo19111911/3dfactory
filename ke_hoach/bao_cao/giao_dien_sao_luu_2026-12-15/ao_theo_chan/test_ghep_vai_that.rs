//! Kho vải thật (`ghep::vai_that::KhoVaiThat`): danh mục 3 bộ, id lạ → Err, thư mục thiếu không panic;
//! `#[ignore]`: mặc 3 bộ lên thân Antonia thật (cần dữ liệu `D:\single-person-v4`) + đo khoảng cách áo → thân.
use std::path::PathBuf;
use std::time::Instant;
use xuong_app::ghep::vai_glb::DocGlbApp;
use xuong_app::ghep::vai_that::KhoVaiThat;
use xuong_app::kieu_ghep::KhoVai;
use xuong_kieu::kieu::gia::nhan_vat_gia;
use xuong_kieu::kieu::{TuyChonDung, Vec3};
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;
use xuong_vai::kieu::DocGlb;

fn goc_du_an() -> PathBuf {
    std::env::var_os("SP4_GOC").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"D:\single-person-v4"))
}

/// (id, tệp GLB) của 3 bộ.
const BA_BO: [(&str, &str); 3] =
    [("vay_xanh_mu", "sinestrea__vay_xanh_mu.glb"), ("do_chien", "quiet__do_chien.glb"), ("bo_cong_so", "gloria__bo_cong_so.glb")];

/// Đo áo → thân (mm): "p50 / p95 của |kc|, tb kc có dấu (như `kc_tb_*_mm` của VAI), số đỉnh".
fn do_kc(kc: &KcHop, p: &[Vec3]) -> String {
    let co_dau: Vec<f32> = p.iter().map(|&x| kc.kc(x).0 * 1000.0).collect();
    let tb = co_dau.iter().map(|&x| x as f64).sum::<f64>() / co_dau.len().max(1) as f64;
    let mut d: Vec<f32> = co_dau.iter().map(|x| x.abs()).collect();
    d.sort_by(f32::total_cmp);
    let q = |t: f32| d.get(((d.len() as f32 - 1.0) * t) as usize).copied().unwrap_or(f32::NAN);
    format!("p50 {:.1} mm, p95 {:.1} mm, tb có dấu {tb:.2} mm, {} đỉnh", q(0.5), q(0.95), p.len())
}

#[test]
fn danh_muc_ba_bo_va_id_la() {
    let mut k = KhoVaiThat::moi(PathBuf::from(r"Z:\khong\ton\tai"));
    let id: Vec<String> = k.danh_muc().into_iter().map(|m| m.id).collect();
    assert_eq!(id, ["vay_xanh_mu", "do_chien", "bo_cong_so"]);
    let nv = nhan_vat_gia(12, 25);
    assert!(k.mac("khong_co", &nv, &nv.dinh, false).is_err());
    // Thư mục không tồn tại: bộ hợp lệ vẫn trả Err, không panic.
    assert!(k.mac("vay_xanh_mu", &nv, &nv.dinh, false).is_err());
}

#[test]
#[ignore = "cần thân Antonia + quan_ao thật"]
fn mac_ba_bo_len_antonia() {
    let goc = goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let nv = n.may_nguoi.dung_nhan_vat(&TuyChonDung::default()).expect("dựng nhân vật");
    let (lo, hi) = nv.dinh.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), p| (a.min(*p), b.max(*p)));
    println!("thân: {} đỉnh, hộp {lo:?} .. {hi:?}", nv.dinh.len());
    let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let (lo, hi) = (lo - Vec3::splat(0.3), hi + Vec3::splat(0.3));
    let mut k = KhoVaiThat::moi(goc.clone());
    for (id, tep) in BA_BO {
        let tho = DocGlbApp.doc(&goc.join("quan_ao").join(tep)).expect("đọc GLB");
        let p: Vec<Vec3> = tho.manh.iter().flat_map(|m| m.dinh.iter().copied()).collect();
        println!("{id}: GLB THÔ kc áo→thân {}", do_kc(&kc, &p));
        let t = Instant::now();
        let l = k.mac(id, &nv, &nv.dinh, false).unwrap_or_else(|e| panic!("mặc {id}: {e}"));
        println!("{id}: ĐÃ MẶC {:.1} s; kc áo→thân {}", t.elapsed().as_secs_f64(), do_kc(&kc, &l.vi_tri));
        assert!(!l.vi_tri.is_empty() && !l.tam.is_empty(), "{id}: lưới rỗng");
        assert!(l.vi_tri.iter().all(|p| p.is_finite()), "{id}: đỉnh không hữu hạn");
        assert!(l.vi_tri.iter().all(|p| p.cmpge(lo).all() && p.cmple(hi).all()), "{id}: ra ngoài hộp thân + 0,3 m");
        assert_eq!(l.phap.len(), l.vi_tri.len());
        // da miền cấp (`mac_nghi_co_da`, gộp theo mảnh): đủ đỉnh, không hàng rỗng, Σw = 1, xương trong khung thân.
        let d = k.da(id).unwrap_or_else(|| panic!("{id}: kho không có da"));
        assert_eq!(d.so_dinh(), l.vi_tri.len(), "{id}: da sai số đỉnh");
        for i in 0..d.so_dinh() {
            let (xs, ws) = d.hang(i);
            assert!(!xs.is_empty() && (ws.iter().sum::<f32>() - 1.0).abs() < 1e-3, "{id}: hàng {i} hỏng");
            assert!(xs.iter().all(|&b| (b as usize) < nv.khung.xuong.len()), "{id}: hàng {i} xương ngoài khung");
        }
        assert_eq!(k.mac(id, &nv, &nv.dinh, false).as_ref().ok(), Some(&l), "{id}: lần 2 khác");
    }
}
