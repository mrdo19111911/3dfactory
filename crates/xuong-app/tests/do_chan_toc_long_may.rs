//! ĐO chân tóc so với lông mày trên mọi kiểu tóc (2 kiểu cũ + danh mục tóc tệp), Antonia mặc định, Chân tóc = 0:
//! `cargo test --offline --profile thu -p xuong-app --test do_chan_toc_long_may -- --ignored --nocapture`.
//! Mọi số đổi ra mm so với MÉP TRÊN lông mày (dương = cao hơn). Ghi `ke_hoach/bao_cao/dot_1812d/chan_toc_long_may_bang.txt`.
//! Vị trí lông mày: đúng sợi app mọc (`mat_mi::nap` → `long_may.vi_tri`) trên lưới thân.
use std::fmt::Write as _;
use xuong_app::ghep::mat_mi;
use xuong_app::ghep::toc_tep;
use xuong_app::ghep::toc_that::{hop_dau, KhoTocThat};
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::{phap_tuyen, TuyChonDung};
use xuong_toc::kieu::TruongKc;
use xuong_toc::nang_chan::DauNang;

/// Phân vị `p` (0..1) của dãy đã sắp tăng.
fn pv(s: &[f32], p: f32) -> f32 {
    if s.is_empty() {
        return f32::NAN;
    }
    s[((s.len() - 1) as f32 * p).round() as usize]
}

fn sap(mut v: Vec<f32>) -> Vec<f32> {
    v.sort_by(f32::total_cmp);
    v
}

fn so(x: f32) -> String {
    if x.is_nan() { "trống".into() } else { format!("{x:.1}") }
}

struct Dong {
    id: String,
    ten: String,
    n: usize,
    mep: f32,
    sat: f32,
    mep30: f32,
}

#[test]
#[ignore = "cần Antonia + danh mục tóc thật"]
fn do_chan_toc_so_voi_long_may() {
    let goc = xuong_app::ghep::goc_du_an();
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()).expect("dựng").nv;
    // ---- lông mày: sợi app mọc ----
    let t0 = std::time::Instant::now();
    let mat = xuong_nguon::doc_mat::nap(&xuong_nguon::kieu::NguonMat::mac_dinh(&goc), &ncm).expect("dữ liệu mặt");
    let pm = mat_mi::nap(&goc, &ncm, &mat.khop).expect("chia mặt");
    let mut phap = Vec::new();
    phap_tuyen(&nv.dinh, &nv.tam, &mut phap);
    let soi = sap(pm.long_may.vi_tri(&nv.dinh, &phap).iter().map(|p| p.y).collect());
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    let may = pv(&soi, 0.99);
    println!("lông mày (sợi, {} điểm, {ms:.0} ms): y p50 {:.1} p99 {:.1} max {:.1} mm", soi.len(), pv(&soi, 0.5) * 1e3, may * 1e3, pv(&soi, 1.0) * 1e3);
    let mm = |y: f32| (y - may) * 1e3;
    // ---- số của đầu ----
    let (dau, kc) = DauNang::tu_nhan_vat(&nv).expect("đầu");
    let hop = hop_dau(&nv).unwrap();
    // không có xương mắt trong khung → tâm mắt = trọng tâm các đỉnh cầu mắt (bộ phận `Mat`, lưới thân hiện tại)
    let cau: Vec<f32> = pm.tam[1].iter().flatten().map(|&i| nv.dinh[i as usize].y).collect();
    let tam_mat = cau.iter().sum::<f32>() / cau.len() as f32;
    let dau_so = format!(
        "ĐẦU: y_chan(0°) cao hơn lông mày {:.1} mm; đỉnh đầu (hộp) cao hơn {:.1} mm; đỉnh đầu theo MocDau {:.1} mm; tâm mắt THẤP hơn mép trên lông mày {:.1} mm (p50 sợi: {:.1} mm); cằm thấp hơn {:.1} mm",
        mm(dau.moc.y_chan(0.0)), mm(hop.1.y), mm(dau.moc.y(1.0)), -mm(tam_mat), (pv(&soi, 0.5) - tam_mat) * 1e3, -mm(dau.moc.cam)
    );
    println!("{dau_so}");
    // ---- từng kiểu ----
    let dm = toc_tep::duong(&goc).filter(|p| p.is_file()).expect("danh mục");
    let (b, e) = toc_tep::doc_tep(&dm);
    assert_eq!(e, None);
    let mut k = KhoTocThat::moi(goc.clone());
    *k.tep().expect("kênh").write().unwrap() = b.clone();
    let mut ids: Vec<(String, String)> = k.danh_muc().into_iter().map(|m| (m.id.clone(), m.ten.clone())).filter(|(id, _)| b.tim(id).is_some() || id.starts_with("white") || id.starts_with("ponytail") || id.contains("zhair")).collect();
    if ids.len() != b.toc.len() + 2 {
        println!("CHÚ Ý: lọc ra {} kiểu, danh mục {} + 2 cũ; danh_muc() có: {:?}", ids.len(), b.toc.len(), k.danh_muc().iter().map(|m| m.id.clone()).collect::<Vec<_>>());
        ids = k.danh_muc().into_iter().map(|m| (m.id, m.ten)).collect();
    }
    let mut ds = Vec::new();
    for (id, ten) in ids {
        let luoi = match k.dung(&id, &nv) {
            Ok(l) => l,
            Err(e) => {
                println!("{id}: LOI {e}");
                continue;
            }
        };
        let dinh: Vec<_> = luoi.iter().flat_map(|l| l.vi_tri.iter().copied()).collect();
        let lay = |gioi: f32, sat: bool| {
            let y: Vec<f32> = dinh.iter().filter(|p| dau.moc.phuong_vi(**p) <= gioi && p.y > dau.moc.cam && (!sat || kc.kc(**p).0 <= 0.006)).map(|p| p.y).collect();
            let y = sap(y);
            (y.len(), pv(&y, 0.02))
        };
        let (n, mep) = lay(15.0, false);
        let (_, sat) = lay(15.0, true);
        let (_, mep30) = lay(30.0, false);
        ds.push(Dong { id, ten, n, mep: mm(mep), sat: mm(sat), mep30: mm(mep30) });
    }
    ds.sort_by(|a, b| a.mep.total_cmp(&b.mep).then(a.id.cmp(&b.id)));
    let mut out = format!("{dau_so}\nlông mày: p99 y sợi = {:.1} mm (hệ lưới thân)\nid | tên | số đỉnh dải | mep | mep_sat | mep_30 | can | can_sat   (mm so với mép trên lông mày; can = 50 − mep; ! = ngoài −20..+40)\n", may * 1e3);
    let co = |c: f32| if c.is_nan() { "-".to_string() } else { format!("{:.1}{}", c, if !(-20.0..=40.0).contains(&c) { "!" } else { "" }) };
    for d in &ds {
        let _ = writeln!(out, "{} | {} | {} | {} | {} | {} | {} | {}", d.id, d.ten, d.n, so(d.mep), so(d.sat), so(d.mep30), co(50.0 - d.mep), co(50.0 - d.sat));
    }
    let tk = |f: fn(&Dong) -> f32| sap(ds.iter().map(f).filter(|x| !x.is_nan()).collect());
    for (ten, v) in [("mep", tk(|d| d.mep)), ("mep_sat", tk(|d| d.sat))] {
        let _ = writeln!(out, "{ten}: n={} trung vị {} | p10 {} | p90 {}", v.len(), so(pv(&v, 0.5)), so(pv(&v, 0.1)), so(pv(&v, 0.9)));
    }
    let m = tk(|d| d.mep);
    let dem = |a: f32, z: f32| m.iter().filter(|&&x| x >= a && x < z).count();
    let _ = writeln!(out, "mep < 0: {} | 0–30: {} | 30–45: {} | 45–55: {} | > 55: {} | trống: {}", dem(f32::MIN, 0.0), dem(0.0, 30.0), dem(30.0, 45.0), dem(45.0, 55.0), dem(55.0, f32::MAX), ds.len() - m.len());
    let can_qua = ds.iter().filter(|d| !d.mep.is_nan() && 50.0 - d.mep > 40.0).count();
    let _ = writeln!(out, "cần nâng quá +40 mm (can > 40): {can_qua} kiểu");
    print!("{out}");
    std::fs::write(goc.join("xuong/ke_hoach/bao_cao/dot_1812d/chan_toc_long_may_bang.txt"), out).unwrap();
}
