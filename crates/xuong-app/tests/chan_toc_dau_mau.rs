//! KIỂM GIẢ THUYẾT "họ tóc tải về ngồi thấp vì mặt đầu mẫu MakeHuman đặt thấp hơn mặt nhân vật" (CHỈ ĐO).
//! Chạy: `cargo test --offline --profile thu -p xuong-app --test chan_toc_dau_mau -- --ignored --nocapture`.
//! Cần `_log/dot_1812g/chan_toc/moc_dau_mau.json` (python -I ngoai/_cong_cu_toc/moc_dau_mau.py ...). Mọi số: mm so với mép trên lông mày.
use std::fmt::Write as _;
use xuong_app::ghep::mat_mi;
use xuong_app::ghep::toc_tep;
use xuong_app::ghep::toc_that::{hop_dau, KhoTocThat};
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::{phap_tuyen, TuyChonDung, Vec3};
use xuong_toc::kieu::{LuoiToc, TruongKc};
use xuong_toc::nang_chan::{nang_va_day, DauNang};

fn sap(mut v: Vec<f32>) -> Vec<f32> {
    v.sort_by(f32::total_cmp);
    v
}

fn pv(s: &[f32], p: f32) -> f32 {
    if s.is_empty() { f32::NAN } else { s[((s.len() - 1) as f32 * p).round() as usize] }
}

fn tk(v: Vec<f32>) -> String {
    let s = sap(v.into_iter().filter(|x| !x.is_nan()).collect());
    format!("n={} trung vị {:.1} min {:.1} max {:.1} p10 {:.1} p90 {:.1}", s.len(), pv(&s, 0.5), pv(&s, 0.0), pv(&s, 1.0), pv(&s, 0.1), pv(&s, 0.9))
}

/// (mep, mep_sat): phân vị 2 % theo y của đỉnh dải ≤15° trước trán (như `do_chan_toc_long_may.rs`), mm so với `may`.
fn do_mep(d: &[Vec3], dau: &DauNang, kc: &dyn TruongKc, may: f32) -> (f32, f32) {
    let lay = |sat: bool| {
        let y = sap(d.iter().filter(|p| dau.moc.phuong_vi(**p) <= 15.0 && p.y > dau.moc.cam && (!sat || kc.kc(**p).0 <= 0.006)).map(|p| p.y).collect());
        (pv(&y, 0.02) - may) * 1e3
    };
    (lay(false), lay(true))
}

/// (tam giác lật, tỉ lệ cạnh lớn nhất) của `sau` so `goc` trong vùng có đỉnh bị dời.
fn do_meo(tam: &[[u32; 3]], goc: &[Vec3], sau: &[Vec3]) -> (usize, f32) {
    let (mut lat, mut gian) = (0, 1.0f32);
    for t in tam {
        let i = t.map(|x| x as usize);
        if !i.iter().any(|&k| goc[k] != sau[k]) {
            continue;
        }
        let n = |d: &[Vec3]| (d[i[1]] - d[i[0]]).cross(d[i[2]] - d[i[0]]);
        let n0 = n(goc);
        if n0.length() > 1e-12 && n0.dot(n(sau)) <= 0.0 {
            lat += 1;
        }
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let l0 = (goc[i[a]] - goc[i[b]]).length();
            if l0 > 1e-6 {
                gian = gian.max((sau[i[a]] - sau[i[b]]).length() / l0);
            }
        }
    }
    (lat, gian)
}

struct Kieu {
    id: String,
    ho: bool,
    luoi: Vec<Vec3>,
    tam: Vec<[u32; 3]>,
    mep: f32,
    sat: f32,
}

fn j3(j: &serde_json::Value) -> Vec3 {
    Vec3::new(j[0].as_f64().unwrap() as f32, j[1].as_f64().unwrap() as f32, j[2].as_f64().unwrap() as f32)
}

#[test]
#[ignore = "cần Antonia + danh mục tóc thật + moc_dau_mau.json"]
fn kiem_gia_thuyet_dau_mau() {
    let goc = xuong_app::ghep::goc_du_an();
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()).expect("dựng").nv;
    let mat = xuong_nguon::doc_mat::nap(&xuong_nguon::kieu::NguonMat::mac_dinh(&goc), &ncm).expect("dữ liệu mặt");
    let pm = mat_mi::nap(&goc, &ncm, &mat.khop).expect("chia mặt");
    let mut phap = Vec::new();
    phap_tuyen(&nv.dinh, &nv.tam, &mut phap);
    let may = pv(&sap(pm.long_may.vi_tri(&nv.dinh, &phap).iter().map(|p| p.y).collect()), 0.99);
    let mm = |y: f32| (y - may) * 1e3;
    let (dau, kc) = DauNang::tu_nhan_vat(&nv).expect("đầu");
    let cau: Vec<f32> = pm.tam[1].iter().flatten().map(|&i| nv.dinh[i as usize].y).collect();
    let (mat_nv, dinh_nv, cam_nv) = (mm(cau.iter().sum::<f32>() / cau.len() as f32), mm(dau.moc.y(1.0)), mm(dau.moc.cam));
    println!("NHÂN VẬT: mắt {mat_nv:.1} đỉnh {dinh_nv:.1} cằm {cam_nv:.1} y_chan(0°) {:.1}", mm(dau.moc.y_chan(0.0)));
    // ---- B: mốc đầu mẫu sau khi đặt đúng như app ----
    let (b, e) = toc_tep::doc_tep(&toc_tep::duong(&goc).expect("danh mục"));
    assert_eq!(e, None);
    let dm_tep = b.toc.iter().find_map(|t| t.dau_mau.clone()).expect("có đầu mẫu");
    let luoi = xuong_toc::nguon_toc::the_tu_nhom(&xuong_glb::kieu::doc_tep(&goc.join(&dm_tep)).expect("đọc đầu mẫu").nhan_vat, |_| true).luoi;
    let hop = hop_dau(&nv).unwrap();
    let kc_ = xuong_va_cham::kc_hop::KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let (m, _) = xuong_toc::can_dau_mau::ma_tran_dau_mau(&luoi, hop, &kc_);
    let (s, r, t) = m.to_scale_rotation_translation();
    println!("ma trận đầu mẫu: co {s:?} quay {r:?} dời {t:?}");
    let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(goc.join("xuong/_log/dot_1812g/chan_toc/moc_dau_mau.json")).unwrap()).unwrap();
    let (lo_j, hi_j) = (j3(&j["hop_dau"][0]), j3(&j["hop_dau"][1]));
    let (lo, hi) = luoi.dinh.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |a, p| (a.0.min(*p), a.1.max(*p)));
    let he = (hi - lo) / (hi_j - lo_j);
    println!("hộp đầu mẫu glb {lo:?}..{hi:?}; json {lo_j:?}..{hi_j:?}; tỉ lệ đơn vị {he:?}");
    let dat = |p: Vec3| m.transform_point3(lo + (p - lo_j) * he);
    let mep_may = |p: Vec3| mm(dat(p).y);
    let (mat_m, cam_m, dinh_m) = ((mep_may(j3(&j["helper_l_eye"])) + mep_may(j3(&j["helper_r_eye"]))) / 2.0, mep_may(Vec3::new(0.0, j["cam"].as_f64().unwrap() as f32, 0.0)), mep_may(Vec3::new(0.0, j["dinh"].as_f64().unwrap() as f32, 0.0)));
    let (jm_m, jh) = ((mep_may(j3(&j["joint_l_eye"])) + mep_may(j3(&j["joint_r_eye"]))) / 2.0, mep_may(Vec3::new(0.0, j["helper_hair"]["mep_p02_dai_15"].as_f64().unwrap() as f32, 0.0)));
    let (lech_mat, lech_dinh, lech_cam) = (mat_nv - mat_m, dinh_nv - dinh_m, cam_nv - cam_m);
    let ti = |dinh: f32, mat: f32| dinh - mat;
    println!("ĐẦU MẪU sau đặt: mắt(helper) {mat_m:.1} mắt(joint) {jm_m:.1} đỉnh {dinh_m:.1} cằm {cam_m:.1} | mép helper-hair dải giữa {jh:.1} (không phải chân tóc: là bề mặt 'vùng tóc' kéo xuống ngang cằm)");
    println!("LỆCH (nhân vật − mẫu; dương = mặt mẫu thấp hơn): mắt {lech_mat:.1} đỉnh {lech_dinh:.1} cằm {lech_cam:.1}; mắt→đỉnh mẫu {:.1} / nhân vật {:.1} = tỉ số {:.3}", ti(dinh_m, mat_m), ti(dinh_nv, mat_nv), ti(dinh_m, mat_m) / ti(dinh_nv, mat_nv));
    // ---- pass 1: dựng mọi kiểu ở m = 0 ----
    let mut k = KhoTocThat::moi(goc.clone());
    *k.tep().expect("kênh").write().unwrap() = b.clone();
    let mut ds: Vec<Kieu> = Vec::new();
    for mu in k.danh_muc() {
        let ho = b.tim(&mu.id).is_some_and(|t| t.dau_mau.is_some());
        let l = k.dung(&mu.id, &nv).expect("dựng").remove(0);
        let (mep, sat) = do_mep(&l.vi_tri, &dau, &kc, may);
        ds.push(Kieu { id: mu.id, ho, luoi: l.vi_tri, tam: l.tam, mep, sat });
    }
    let ro = |d: &Kieu| d.ho && !d.sat.is_nan() && (d.mep - d.sat).abs() <= 2.0 && d.mep >= 0.0;
    let nhom_ro: Vec<&Kieu> = ds.iter().filter(|d| ro(d)).collect();
    println!("NHÓM CHÂN TÓC RÕ (họ đầu mẫu, |mep−sat|≤2, mep≥0): {} kiểu: {:?}", nhom_ro.len(), nhom_ro.iter().map(|d| format!("{}:{:.1}", d.id, d.mep)).collect::<Vec<_>>());
    let med_ro = pv(&sap(nhom_ro.iter().map(|d| d.mep).collect()), 0.5);
    let m2 = 50.0 - med_ro;
    let ung_vien = [("m0", 0.0), ("m1=lech_mat", lech_mat), ("m2=50-med_ro", m2)];
    println!("ứng viên: {ung_vien:?}  (m3 không có: helper-hair không có mép chân tóc)");
    // ---- pass 2: từng ứng viên, đúng nang_va_day, không kẹp ----
    let mut out = String::new();
    let _ = writeln!(out, "NV: mắt {mat_nv:.1} đỉnh {dinh_nv:.1} cằm {cam_nv:.1}; mẫu đặt: mắt {mat_m:.1} đỉnh {dinh_m:.1} cằm {cam_m:.1}; lech_mat {lech_mat:.1} lech_dinh {lech_dinh:.1} lech_cam {lech_cam:.1}");
    let _ = writeln!(out, "nhóm rõ: {:?}", nhom_ro.iter().map(|d| d.id.as_str()).collect::<Vec<_>>());
    for (ten, mmu) in ung_vien {
        let mut dong = Vec::new();
        for d in &ds {
            let mut sau = d.luoi.clone();
            nang_va_day(&mut sau, &dau, &kc, mmu / 1000.0);
            let (mep, sat) = do_mep(&sau, &dau, &kc, may);
            let (lat, gian) = do_meo(&d.tam, &d.luoi, &sau);
            dong.push((d.id.clone(), d.ho, ro(d), d.mep < 0.0, mep, sat, lat, gian));
        }
        let ch = |f: &dyn Fn(&(String, bool, bool, bool, f32, f32, usize, f32)) -> bool| -> Vec<f32> { dong.iter().filter(|x| f(x)).map(|x| x.4).collect() };
        let _ = writeln!(out, "\n== {ten} (m = {mmu:.1} mm) ==");
        let _ = writeln!(out, "nhóm rõ mep (đích 50): {}", tk(ch(&|x| x.2)));
        let _ = writeln!(out, "nhóm có mái (mep0<0, họ) mep (đích 0..10): {}", tk(ch(&|x| x.1 && x.3)));
        let _ = writeln!(out, "toàn họ mep: {}", tk(ch(&|x| x.1)));
        let _ = writeln!(out, "2 kiểu cũ: {:?}", dong.iter().filter(|x| !x.1).map(|x| format!("{} mep {:.1}", x.0, x.4)).collect::<Vec<_>>());
        let lat_tong: usize = dong.iter().map(|x| x.6).sum();
        let mut te: Vec<_> = dong.iter().collect();
        te.sort_by(|a, b| b.6.cmp(&a.6).then(b.7.total_cmp(&a.7)));
        let _ = writeln!(out, "tam giác lật tổng {lat_tong}; 5 kiểu tệ nhất (lật, giãn max): {:?}", te.iter().take(5).map(|x| format!("{} lật {} giãn {:.2}", x.0, x.6, x.7)).collect::<Vec<_>>());
        for x in &dong {
            let _ = writeln!(out, "  {} | {} | mep {:.1} | sat {:.1} | lật {} | giãn {:.2}", x.0, if x.1 { "họ" } else { "riêng" }, x.4, x.5, x.6, x.7);
        }
    }
    print!("{out}");
    let _: Option<LuoiToc> = None;
    std::fs::write(goc.join("xuong/ke_hoach/bao_cao/dot_1812d/chan_toc_dau_mau_bang.txt"), out).unwrap();
}
