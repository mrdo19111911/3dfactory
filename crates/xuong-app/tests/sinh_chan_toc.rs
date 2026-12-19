//! SINH "mức nền chân tóc" cho từng kiểu (P-4 + luật 5; ghi `chan_toc.toml` CẠNH danh mục + `_log/dot_1812h/chan_toc/bang.tsv`).
//! CHẠY LẠI NGUYÊN VẸN bằng MỘT lệnh (danh mục đọc qua `XUONG_TOC_TEP` = đường tuyệt đối danh_muc.toml nếu có, vắng thì toc_tep/danh_muc.toml):
//! `[XUONG_TOC_TEP=<abs>] cargo test --offline --profile thu -p xuong-app --test sinh_chan_toc -- --ignored --nocapture`.
//! Test thứ hai `than_khac_dang` đọc chan_toc.toml, đo lại trên thân cực trị.
mod sinh_chan_toc_chung;
use sinh_chan_toc_chung::*;
use std::fmt::Write as _;
use xuong_app::ghep::toc_tep;
use xuong_app::ghep::toc_that::{hop_dau, KhoTocThat};
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::{MayHinhNguoi, TuyChonDung, Vec3};
use xuong_nguon::{doc_ncm, kieu::MayHinh};

const NGAY: &str = "2026-12-19";
const RA: &str = "xuong/_log/dot_1812h/chan_toc";

fn j3(j: &serde_json::Value) -> Vec3 {
    Vec3::new(j[0].as_f64().unwrap() as f32, j[1].as_f64().unwrap() as f32, j[2].as_f64().unwrap() as f32)
}

/// `lech_mat` của họ đầu mẫu (như lượt 2): mắt nhân vật − mắt đầu mẫu sau khi đặt, mm.
fn lech_mat(goc: &std::path::Path, nv: &xuong_kieu::kieu::NhanVat, mat_nv_mm: f32, may: f32, dm: &str) -> f32 {
    let luoi = xuong_toc::nguon_toc::the_tu_nhom(&xuong_glb::kieu::doc_tep(&goc.join(dm)).expect("đầu mẫu").nhan_vat, |_| true).luoi;
    let kc = xuong_va_cham::kc_hop::KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let (m, _) = xuong_toc::can_dau_mau::ma_tran_dau_mau(&luoi, hop_dau(nv).unwrap(), &kc);
    let jp = goc.join("xuong/_log/dot_1812g/chan_toc/moc_dau_mau.json");
    if !jp.exists() {
        let st = std::process::Command::new("python").current_dir(goc.join("xuong")).args(["-I", "ngoai/_cong_cu_toc/moc_dau_mau.py", "ngoai/makehuman_toc/tai_ve/base/base.obj"]).arg(&jp).status().expect("chạy python moc_dau_mau.py");
        assert!(st.success(), "moc_dau_mau.py lỗi");
    }
    let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&jp).unwrap()).unwrap();
    let (lo_j, hi_j) = (j3(&j["hop_dau"][0]), j3(&j["hop_dau"][1]));
    let (lo, hi) = luoi.dinh.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |a, p| (a.0.min(*p), a.1.max(*p)));
    let he = (hi - lo) / (hi_j - lo_j);
    let y = |k: &str| (m.transform_point3(lo + (j3(&j[k]) - lo_j) * he).y - may) * 1e3;
    mat_nv_mm - (y("helper_l_eye") + y("helper_r_eye")) / 2.0
}

struct Kieu {
    id: String,
    ten: String,
    ho: bool,
    luoi: Vec<Vec3>,
    tam: Vec<[u32; 3]>,
    mep: f32,
    sat: f32,
}

/// `chan_toc.toml` cạnh danh mục đang dùng (`XUONG_TOC_TEP` hoặc mặc định).
fn toml_path(goc: &std::path::Path) -> std::path::PathBuf {
    toc_tep::duong(goc).expect("danh mục").with_file_name("chan_toc.toml")
}

fn lam_tron(x: f32) -> f32 {
    (x * 10.0).round() / 10.0
}

/// Dòng người dùng đã chốt (chú thích chứa `NGƯỜI DÙNG CHỐT`) của kiểu `id` trong toml đang có: (giá trị, nguyên văn cả dòng).
fn dong_chot<'a>(toml: &'a str, id: &str) -> Option<(f32, &'a str)> {
    let l = toml.lines().find(|l| l.strip_prefix(id).is_some_and(|r| r.starts_with(" = ")))?;
    let v = l[id.len() + 3..].split_whitespace().next()?.parse().ok()?;
    l.contains("NGƯỜI DÙNG CHỐT").then_some((v, l))
}

#[test]
#[ignore = "cần Antonia + danh mục tóc thật + moc_dau_mau.json"]
fn sinh_chan_toc() {
    let goc = xuong_app::ghep::goc_du_an();
    let ncm = doc_ncm::nap(&doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()).expect("dựng").nv;
    let b = boi(&goc, &ncm, &nv);
    let (bang, e) = toc_tep::doc_tep(&toc_tep::duong(&goc).expect("danh mục"));
    assert_eq!(e, None);
    let dm = bang.toc.iter().find_map(|t| t.dau_mau.clone()).expect("đầu mẫu");
    let pm = xuong_app::ghep::mat_mi::nap(&goc, &ncm, &xuong_nguon::doc_mat::nap(&xuong_nguon::kieu::NguonMat::mac_dinh(&goc), &ncm).unwrap().khop).unwrap();
    let dinh_mat: std::sync::Arc<[u32]> = pm.tam[1].iter().flatten().copied().collect();
    let mat_ct: Vec<f32> = dinh_mat.iter().map(|&i| nv.dinh[i as usize].y).collect();
    let mat_nv = (mat_ct.iter().sum::<f32>() / mat_ct.len() as f32 - b.may) * 1e3;
    let lech_cu = lech_mat(&goc, &nv, mat_nv, b.may, &dm);
    let mut k = KhoTocThat::moi(goc.clone());
    *k.tep().expect("kênh").write().unwrap() = bang.clone();
    k.dat_dinh_mat(dinh_mat); // bật đường G-9 trước mọi `dung`
    let mut dy_mm: Option<f32> = None;
    let mut ds: Vec<Kieu> = Vec::new();
    for mu in k.danh_muc() {
        let ho = bang.tim(&mu.id).is_some_and(|t| t.dau_mau.is_some());
        let l = k.dung(&mu.id, &nv).expect("dựng").remove(0);
        if ho && dy_mm.is_none() {
            dy_mm = k.xuyen_tam().dy_gan_nhat.map(|d| d * 1e3);
        }
        let (mep, sat) = b.mep(&l.vi_tri);
        ds.push(Kieu { id: mu.id, ten: mu.ten, ho, luoi: l.vi_tri, tam: l.tam, mep, sat });
    }
    let dy = dy_mm.expect("không có kiểu họ nào đặt qua G-9");
    assert!((dy - 15.3).abs() <= 1.0, "Δy đã áp {dy:.2} mm khác 15,3 quá 1 mm: DỪNG, báo");
    // lệch mặt CÒN LẠI sau khi đặt = lệch như cũ (ma_tran_dau_mau) − Δy đã áp; kiểu không đầu mẫu không bị dời ⇒ 0
    let lech = lech_cu - dy;
    println!("Δy G-9 = {dy:+.2} mm; lech_mat cũ = {lech_cu:.2} mm (mắt NV {mat_nv:.1}); lech còn lại = {lech:.2} mm");
    let lech_k = |d: &Kieu| if d.ho { lech } else { 0.0 };
    // mục 2: ranh giới 35
    let mut gan: Vec<&Kieu> = ds.iter().filter(|d| d.ho && !d.sat.is_nan() && (d.mep - d.sat).abs() <= 2.0).collect();
    gan.sort_by(|a, c| a.sat.total_cmp(&c.sat));
    println!("RANH GIỚI 35 (|mep−sat|≤2, sắp theo sat + lech_mat):");
    gan.iter().for_each(|d| println!("  {:>6.1}  {}  (mep {:.1} sat {:.1}){}", d.sat + lech, d.id, d.mep, d.sat, if (30.0..40.0).contains(&(d.sat + lech)) { "   <-- 30–40" } else { "" }));
    let thay = |d: &Kieu| !d.sat.is_nan() && (d.mep - d.sat).abs() <= 2.0 && d.sat + lech_k(d) >= 35.0;
    // bước c
    let mut kq: Vec<(String, f32, bool)> = Vec::new();
    for d in ds.iter().filter(|d| thay(d)) {
        let (m, s, ok) = giai(&b, &d.luoi, &b.ids_sat(&d.luoi), 50.0);
        println!("giải {}: m {m:.2} mép theo dõi sau {s:.2} {}", d.id, if ok { "OK" } else { "KHÔNG HỘI TỤ" });
        kq.push((d.id.clone(), m, ok));
    }
    // mức RIÊNG (nếu tự đặt sat = 50) của mọi kiểu họ có đỉnh sát da, để so ở ranh giới 35
    let mut rieng = String::from("id\tsat0+lech\tm_rieng\tmep_theo_doi_sau\n");
    for d in ds.iter().filter(|d| d.ho) {
        let ids = b.ids_sat(&d.luoi);
        if !ids.is_empty() {
            let (m, s, ok) = giai(&b, &d.luoi, &ids, 50.0);
            let _ = writeln!(rieng, "{}\t{:.1}\t{m:.1}\t{s:.1}{}", d.id, d.sat + lech, if ok { "" } else { " KHONG_HOI_TU" });
        }
    }
    std::fs::create_dir_all(goc.join(RA)).unwrap();
    std::fs::write(goc.join(RA).join("m_rieng.tsv"), rieng).unwrap();
    let la_ho = |id: &str| ds.iter().any(|d| d.id == id && d.ho);
    let med = pv(&sap(kq.iter().filter(|x| x.2 && la_ho(&x.0)).map(|x| x.1).collect()), 0.5);
    let med = lam_tron(med);
    println!("trung vị họ = {med:.1} mm; luật 2: {} kiểu (không hội tụ {})", kq.len(), kq.iter().filter(|x| !x.2).count());
    // luật (5): kiểu họ còn lại mà ở mức `med` mép tóc < −8 mm ⇒ nâng cho mép = −5 ± 0,5, miễn m ≤ 40; hơn thế giữ `med`
    let mut mai: Vec<(String, f32, bool)> = Vec::new();
    for d in ds.iter().filter(|d| !thay(d)) {
        let ids = b.ids_dai(&d.luoi);
        if ids.is_empty() || !(b.sat_theo(&b.nang(&d.luoi, med), &ids) < -8.0) {
            continue;
        }
        let (m, s, ok) = giai(&b, &d.luoi, &ids, -5.0);
        println!("luật 5 {}: m {m:.1} mép sau {s:.1} {}", d.id, if ok && m <= 40.0 { "OK" } else { "VƯỢT TRẦN / không hội tụ ⇒ giữ med" });
        mai.push((d.id.clone(), m, ok && m <= 40.0));
    }
    let toml_cu = std::fs::read_to_string(toml_path(&goc)).unwrap_or_default();
    let gio = std::process::Command::new("date").arg("+%Y-%m-%d %H:%M:%S").output().map_or_else(|_| "?".into(), |o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    let dmp = toc_tep::duong(&goc).expect("danh mục").display().to_string();
    let mut toml = format!("# Mức nền chân tóc (mm) tính sẵn trên nhân vật mặc định, {NGAY}, đường đặt G-9. Sinh bởi: cargo test --offline --profile thu -p xuong-app --test sinh_chan_toc -- --ignored\n# Sinh lúc {gio} trên danh mục {dmp}
# Kiểu có mái dùng trung vị họ = {med:.1} mm (luật 5: mái không che mắt, mép −5 mm, tối đa 40 mm). Mức áp = mức nền + thanh Chân tóc. Kiểu không đầu mẫu: đo bằng đúng luật 2 / 5, không áp được = 0.0; chờ kiểm bằng ảnh.\n# Đường đặt G-9 (chồng theo mắt + chiếu xuyên tâm): Δy đã áp {dy:+.2} mm, lệch mặt còn lại {lech:.2} mm.\ndich_mm = 50.0\n[muc]\n");
    let mut tsv = String::from("id\tloai\tluat\tmep0\tsat0\tm\tmep_sau\tsat_sau_do_lai\tsat_theo_doi_sau\tlat_m\tgian_m\tlat_m40\tgian_m40\n");
    let mut ids: Vec<&Kieu> = ds.iter().collect();
    ids.sort_by(|a, c| a.id.cmp(&c.id));
    let mut te: Vec<(String, f32, usize, f32)> = Vec::new();
    let mut nen = String::from("id\tluat\tsat0\tmep0\tmuc_nen\tloai\n");
    let mut cong_d: Vec<(String, f32)> = Vec::new();
    for d in ids {
        // kiểu không đầu mẫu không có "mức họ" để quay về: luật không áp được ⇒ 0.0
        let ve = if d.ho { med } else { 0.0 };
        let chot = if d.ho { None } else { dong_chot(&toml_cu, &d.id) };
        let (loai, luat, m) = match (chot, kq.iter().find(|x| x.0 == d.id), mai.iter().find(|x| x.0 == d.id)) {
            (Some((v, _)), _, _) => ("nguoi_dung_chot", "chot", v),
            (None, Some((_, m, true)), _) => ("thay_duoc", "2", lam_tron(*m)),
            (None, Some(_), _) => ("khong_hoi_tu", "2-loi", ve),
            (None, None, Some((_, m, true))) => ("mai_5", "5", lam_tron(*m)),
            (None, None, Some(_)) => ("mai_5_vuot_tran", "5-vuot-tran", ve),
            (None, None, None) if d.ho => ("theo_ho", "3", med),
            _ => ("khong_ap_duoc", "-", 0.0),
        };
        let (s1, s2) = (b.nang(&d.luoi, m), b.nang(&d.luoi, m + 40.0));
        let ids_s = b.ids_sat(&d.luoi);
        let ((mep, sat), (l1, g1), (l2, g2)) = (b.mep(&s1), meo(&d.tam, &d.luoi, &s1), meo(&d.tam, &d.luoi, &s2));
        let ghi = if d.ho { String::new() } else { format!("   # kiểu không đầu mẫu, luật {luat}{}: chờ kiểm bằng ảnh", if luat == "-" { " (2 và 5 đều không áp được ⇒ 0.0)" } else { "" }) };
        match chot {
            Some((_, dong)) => drop(writeln!(toml, "{dong}")),
            None => drop(writeln!(toml, "{} = {m:.1}{ghi}", d.id)),
        }
        let _ = writeln!(nen, "{}\t{luat}\t{:.1}\t{:.1}\t{m:.1}\t{loai}{}", d.id, d.sat, d.mep, if d.ho { "" } else { " (không đầu mẫu, chờ kiểm bằng ảnh)" });
        if luat == "2" {
            let ss = b.sat_theo(&s1, &ids_s);
            cong_d.push((d.id.clone(), ss));
        }
        let _ = writeln!(tsv, "{}\t{loai}\t{luat}\t{:.1}\t{:.1}\t{m:.1}\t{mep:.1}\t{sat:.1}\t{:.1}\t{l1}\t{g1:.2}\t{l2}\t{g2:.2}", d.id, d.mep, d.sat, b.sat_theo(&s1, &ids_s));
        te.push((d.id.clone(), m, l1, g1));
        te.push((format!("{}+40", d.id), m + 40.0, l2, g2));
        let _ = &d.ten;
    }
    std::fs::create_dir_all(goc.join(RA)).unwrap();
    std::fs::write(goc.join(RA).join("bang.tsv"), tsv).unwrap();
    std::fs::write(toml_path(&goc), toml).unwrap();
    let nen_p = goc.join("xuong/ke_hoach/bao_cao/dot_1812h_toc");
    std::fs::create_dir_all(&nen_p).unwrap();
    std::fs::write(nen_p.join("muc_nen_g9.txt"), nen).unwrap();
    let hong: Vec<&(String, f32)> = cong_d.iter().filter(|x| (x.1 - 50.0).abs() > 2.0).collect();
    println!("CỔNG (d): {} kiểu luật 2, ngoài 50±2: {hong:?}", cong_d.len());
    te.sort_by(|a, c| c.2.cmp(&a.2).then(c.3.total_cmp(&a.3)));
    println!("MÉO NHẤT (lật, giãn): {:?}", te.iter().take(8).map(|x| format!("{} m {:.1} lật {} giãn {:.2}", x.0, x.1, x.2, x.3)).collect::<Vec<_>>());
    // mục 3: 2 kiểu cũ
    let mut cu = String::new();
    for d in ds.iter().filter(|d| !d.ho) {
        for m in [0.0, 15.0, 30.0, 45.0] {
            let s = b.nang(&d.luoi, m);
            let (mep, sat) = b.mep(&s);
            let theo = b.sat_theo(&s, &b.ids_sat(&d.luoi));
            let _ = writeln!(cu, "{} m {m:.0}: mep {mep:.1} sat(đo lại) {sat:.1} sat(theo dõi đỉnh sát da ở mức 0) {theo:.1} lật {}", d.id, meo(&d.tam, &d.luoi, &s).0);
        }
    }
    print!("{cu}");
    std::fs::write(goc.join(RA).join("kieu_cu.txt"), cu).unwrap();
    assert!(cong_d.iter().all(|x| (x.1 - 50.0).abs() <= 2.0), "cổng (d) không đạt: {cong_d:?}");
}

/// Mục 5: thân cực trị. Đọc m của 4 kiểu thay_duoc từ chan_toc.toml, đo `sat` so với lông mày của chính thân đó.
#[test]
#[ignore = "cần Antonia + danh mục tóc thật + chan_toc.toml"]
fn than_khac_dang() {
    let goc = xuong_app::ghep::goc_du_an();
    let ncm = std::sync::Arc::new(doc_ncm::nap(&doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia"));
    let toml = std::fs::read_to_string(toml_path(&goc)).unwrap();
    let m_cua = |id: &str| -> f32 { toml.lines().find_map(|l| l.strip_prefix(&format!("{id} = "))?.split_whitespace().next()?.parse().ok()).expect(id) };
    let ids = ["mh_long01", "mh_ponytail01", "mh_short01", "mh_grinsegold_wig_bun_blonde_braids"];
    let (bang, _) = toc_tep::doc_tep(&toc_tep::duong(&goc).unwrap());
    let dinh_mat: std::sync::Arc<[u32]> = xuong_app::ghep::mat_mi::nap(&goc, &ncm, &xuong_nguon::doc_mat::nap(&xuong_nguon::kieu::NguonMat::mac_dinh(&goc), &ncm).unwrap().khop).unwrap().tam[1].iter().flatten().copied().collect();
    let m0 = MayHinh::moi(ncm.clone());
    let ten_dau: Vec<String> = m0.thanh().iter().map(|t| t.ten.clone()).filter(|t| ["orehead", "Head", "Eyebrow", "Eye height", "Face", "Skull", "Neck"].iter().any(|k| t.contains(k))).collect();
    println!("thanh đầu/mặt có: {ten_dau:?}");
    let nho: Vec<String> = std::env::var("THAN_THANH").unwrap_or_default().split(',').filter(|x| !x.is_empty()).map(String::from).collect();
    let mut dang: Vec<(String, String, bool)> = vec![("goc".into(), String::new(), true)];
    for t in &nho {
        dang.push((format!("{t}_max"), t.clone(), true));
        dang.push((format!("{t}_min"), t.clone(), false));
    }
    for (nhan, thanh, cao) in dang.iter().map(|(a, b, c)| (a.as_str(), b.as_str(), *c)) {
        let mut m = MayHinh::moi(ncm.clone());
        m.dat_kep(false);
        let chon: Vec<(usize, f32)> = (0..m.thanh().len()).filter(|&i| m.thanh()[i].ten == thanh).map(|i| (i, if cao { m.thanh()[i].lon_nhat } else { m.thanh()[i].nho_nhat })).collect();
        for (kx, v) in chon {
            m.dat_thanh(kx, f64::from(v));
        }
        let nv = m.dung_nhan_vat(&TuyChonDung::default()).expect("dựng thân");
        let b = boi(&goc, &ncm, &nv);
        let mut k = KhoTocThat::moi(goc.clone());
        *k.tep().unwrap().write().unwrap() = bang.clone();
        k.dat_dinh_mat(dinh_mat.clone());
        for id in ids {
            let l = k.dung(id, &nv).expect("dựng tóc").remove(0);
            let mm = m_cua(id);
            let (mep, sat) = (b.mep(&b.nang(&l.vi_tri, mm)).0, b.sat_theo(&b.nang(&l.vi_tri, mm), &b.ids_sat(&l.vi_tri)));
            println!("THAN {nhan:<11} {id:<40} m {mm:>5.1} -> mep {mep:>6.1} sat_theo_doi {sat:>6.1}  (lệch khỏi 50: {:+.1})", sat - 50.0);
        }
    }
}
