//! Kho vải thật (`ghep::vai_that::KhoVaiThat`): danh mục 2 bộ, id lạ → Err, thư mục thiếu không panic;
//! `#[ignore]`: mặc 2 bộ lên thân Antonia thật (cần dữ liệu `D:\single-person-v4`) + đo khoảng cách áo → thân.
use std::path::PathBuf;
use std::time::Instant;
use xuong_app::ghep::vai_glb::DocGlbApp;
use xuong_app::ghep::vai_that::KhoVaiThat;
use xuong_app::kieu::{DuAn, TangId};
use xuong_app::kieu_ghep::KhoVai;
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::gia::nhan_vat_gia;
use xuong_kieu::kieu::{TuyChonDung, Vec3};
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;
use xuong_vai::kieu::DocGlb;

fn goc_du_an() -> PathBuf {
    std::env::var_os("SP4_GOC").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"D:\single-person-v4"))
}

/// (id, tệp GLB) của 2 bộ.
const HAI_BO: [(&str, &str); 2] =
    [("do_chien", "quiet__do_chien.glb"), ("bo_cong_so", "gloria__bo_cong_so.glb")];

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
fn danh_muc_hai_bo_va_id_la() {
    let mut k = KhoVaiThat::moi(PathBuf::from(r"Z:\khong\ton\tai"));
    let id: Vec<String> = k.danh_muc().into_iter().map(|m| m.id).collect();
    assert_eq!(id, ["do_chien", "bo_cong_so"]);
    let nv = nhan_vat_gia(12, 25);
    assert!(k.mac("khong_co", &nv, &nv.dinh, false).is_err());
    // Thư mục không tồn tại: bộ hợp lệ vẫn trả Err, không panic.
    assert!(k.mac("do_chien", &nv, &nv.dinh, false).is_err());
}

#[test]
#[ignore = "cần thân Antonia + quan_ao thật"]
fn mac_hai_bo_len_antonia() {
    let goc = goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let nv = n.may_nguoi.dung_nhan_vat(&TuyChonDung::default()).expect("dựng nhân vật");
    let (lo, hi) = nv.dinh.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), p| (a.min(*p), b.max(*p)));
    println!("thân: {} đỉnh, hộp {lo:?} .. {hi:?}", nv.dinh.len());
    let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let (lo, hi) = (lo - Vec3::splat(0.3), hi + Vec3::splat(0.3));
    let mut k = KhoVaiThat::moi(goc.clone());
    for (id, tep) in HAI_BO {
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

/// Dự án lưu từ hồi app còn Váy xanh: vẫn mở được, bỏ món đó + báo, giữ dáng, tóc và món còn lại.
#[test]
#[ignore = "cần thân Antonia + quan_ao + tóc thật"]
fn mo_du_an_cu_co_vay_da_bo() {
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc_du_an())).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    let toc = u.xem.chon_toc.kieu[0].id.clone();
    for con in [vec!["bo_cong_so"], vec![]] {
        let mut d = DuAn { toc: Some(toc.clone()), ..Default::default() };
        d.than.insert("Waist narrow".into(), 1.0);
        d.do_mac = con.iter().chain(&["vay_xanh_mu"]).map(|s| s.to_string()).collect();
        let p = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("du_an_cu_{}.xuong.json", con.len()));
        xuong_app::tep::luu(&d, &p).unwrap();
        u.nhat_ky.xoa();
        u.mo(&p).expect("mở dự án cũ");
        assert!(u.cho_tinh_xong(std::time::Duration::from_secs(900)), "{:?}", u.nhat_ky.xem());
        println!("dự án cũ có váy + {con:?}: {:?}", u.nhat_ky.xem().loi);
        assert_eq!(u.du_an, d, "giữ nguyên dáng, tóc");
        assert!(!u.kho[&TangId::Toc].luoi.is_empty(), "tóc phải còn");
        assert_eq!(u.kho[&TangId::Vai].luoi.len(), con.len() + d.do_lot.mac as usize, "món còn lại (+ đồ lót mặc sẵn) phải được mặc, không hơn");
        assert_eq!(u.nhat_ky.xem().loi.iter().filter(|l| l.noi_dung.contains("không có món đồ \"vay_xanh_mu\": món này không còn trong app")).count(), 1);
        u.dong_bo_xem();
        let la = u.xem.chon_do.mon.iter().find(|m| m.id == "vay_xanh_mu").expect("món không còn vẫn hiện để bỏ");
        assert_eq!(la.ten, "Váy xanh có mũ (không còn, bấm để bỏ)");
    }
}
