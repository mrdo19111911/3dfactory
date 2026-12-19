//! Tra gốc "lộ da sau đầu" của tóc đầu mẫu (dot 1812i, chỉ xuất dữ liệu, không assert nghiệp vụ).
//! Với mỗi id (biến `GOC_LO_KIEU` = "id1,id2" hoặc "tat_ca" = mọi kiểu có đầu mẫu) xuất vào `_log/dot_1812i/goc_lo/`:
//!   <id>.meta.txt, <id>.t.u32 (tam giác), <id>.uv.f32, <id>.a.u8 (kênh alpha ảnh màu, rộng×cao trong meta),
//!   <id>.<gđ>.f32 với gđ: g (chỉ ma trận đầu mẫu = gđ 0 đưa sang hệ B), g2 (+Δy), pre (+xuyên tâm), s1 (G-5b),
//!   s2 (G-9 của kho thật), s3 (s2 + mức nền chân tóc), <id>.xt.f32 (mỗi đỉnh: doi, de, c, r − r̄_A của bước xuyên tâm).
//! G-10 R7 (lưới tóc có thể đã CHIA: s2 / s3 dài hơn g): thêm <id>.in.f32 (hình vào `day_mat`), <id>.t2.u32 (tam giác sau chia),
//!   <id>.goc.u32 (tam giác gốc của từng tam giác sau chia), <id>.cha.u32 (hai đỉnh cha của từng đỉnh thêm), <id>.uv2.f32 (UV đã nối dài của kho).
//! Da: daA.v.f32/daA.t.u32 (đầu mẫu sau ma trận), daB.v.f32/daB.t.u32 (thân Antonia), chung.meta.txt.
//! Biến `GOC_LO_RA`: thư mục xuất khác (tương đối từ gốc dự án).
//! Chạy: `cargo test --offline --profile thu -p xuong-app --test toc_goc_lo -- --ignored --nocapture`
use std::path::{Path, PathBuf};
use xuong_app::ghep::toc_that::{hop_dau, KhoTocThat};
use xuong_app::ghep::toc_tep;
use xuong_app::ghep::toc_vai::nang_toc;
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::{TuyChonDung, Vec3};
use xuong_toc::can_dau_mau::{bang_dau_mau, dat_theo_dau_mau, dat_xuyen_tam, ma_tran_dau_mau, tam_xuyen_tam};
use xuong_toc::day_mat::day_mat;
use xuong_toc::do_can::day_va_do;
use xuong_toc::khop_tai::{dung_khop_tai, KHOP_TAI};
use xuong_toc::nguon_toc::{ap_ma_tran, the_tu_nhom};
use xuong_toc::xuyen_tam::{BangXuyenTam, ThamSoXt};
use xuong_va_cham::kc_hop::KcHop;

fn ghi_f32(p: &Path, v: impl IntoIterator<Item = f32>) {
    let b: Vec<u8> = v.into_iter().flat_map(f32::to_le_bytes).collect();
    std::fs::write(p, b).unwrap();
}

fn ghi_v(p: &Path, v: &[Vec3]) {
    ghi_f32(p, v.iter().flat_map(|q| q.to_array()));
}

fn ghi_t(p: &Path, t: &[[u32; 3]]) {
    let b: Vec<u8> = t.iter().flatten().flat_map(|x| x.to_le_bytes()).collect();
    std::fs::write(p, b).unwrap();
}

/// Xuất một kiểu (mọi giai đoạn).
#[allow(clippy::too_many_arguments)]
fn mot_kieu(ra: &Path, k: &mut KhoTocThat, goc: &Path, id: &str, tep: &str, nv: &xuong_kieu::kieu::NhanVat, m: xuong_kieu::kieu::Mat4, kc: &KcHop, bang: &BangXuyenTam, dy: f32) {
    let ve = k.dung(id, nv).unwrap_or_else(|e| panic!("{id}: {e}"));
    let s2 = k.da_dat(id).expect("da_dat").dinh.clone();
    let nen = k.nang_mac_dinh_mm(id);
    let mut v3 = ve.clone();
    nang_toc(&mut v3, nv, nen).expect("nâng");
    let raw = the_tu_nhom(&xuong_glb::kieu::doc_tep(&goc.join(tep)).unwrap().nhan_vat, |_| true);
    let g = ap_ma_tran(&raw.luoi, m);
    let g2: Vec<Vec3> = g.dinh.iter().map(|q| *q + Vec3::Y * dy).collect();
    let mut pre = g2.clone();
    bang.ap(&mut pre);
    let (t9, _, _, cha9) = dat_xuyen_tam(&raw.luoi, m, dy, bang, kc, 1e-3);
    let trung = t9.dinh == s2;
    // R7: dựng lại hình vào `day_mat` (xuyên tâm → khớp tai → đẩy đỉnh) để có bảng tam giác gốc; kiểm chéo với `dat_xuyen_tam`
    let mut vin = pre.clone();
    if let (true, Some(tai)) = (KHOP_TAI, &bang.tai) {
        tai.ap(&mut vin);
    }
    day_va_do(&mut vin, kc, 1e-3);
    let mut v7 = vin.clone();
    let (c7, _) = day_mat(&mut v7, &g.tam, kc, 0.5e-3, &|_| true);
    assert!(v7 == t9.dinh && c7.cha == cha9 && c7.tam == t9.tam, "{id}: dựng lại R7 khác dat_xuyen_tam");
    let uv2: Vec<f32> = ve[0].uv.iter().flatten().flat_map(|u| [u[0], u[1]]).collect();
    let (s1, _) = dat_theo_dau_mau(&raw.luoi, m, kc, 1e-3);
    let xt: Vec<f32> = g2.iter().flat_map(|p| {
        let (dv, h) = bang.doi(*p);
        let (ra_, de, c) = bang.tra(h);
        [dv, de, c, (*p - bang.tam).length() - ra_]
    }).collect();
    let f = |s: &str| ra.join(format!("{id}.{s}"));
    ghi_v(&f("g.f32"), &g.dinh);
    ghi_v(&f("g2.f32"), &g2);
    ghi_v(&f("pre.f32"), &pre);
    ghi_v(&f("s1.f32"), &s1.dinh);
    ghi_v(&f("s2.f32"), &s2);
    ghi_v(&f("s3.f32"), &v3[0].vi_tri);
    ghi_f32(&f("xt.f32"), xt);
    ghi_t(&f("t.u32"), &g.tam);
    ghi_v(&f("in.f32"), &vin);
    ghi_t(&f("t2.u32"), &c7.tam);
    std::fs::write(f("goc.u32"), c7.goc.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    std::fs::write(f("cha.u32"), c7.cha.iter().flatten().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    ghi_f32(&f("uv2.f32"), uv2);
    let uv_ok = raw.uv.len() == g.dinh.len();
    ghi_f32(&f("uv.f32"), raw.uv.iter().flat_map(|u| [u[0], u[1]]));
    let (w, h) = match k.anh(id) {
        Some(a) => {
            let al: Vec<u8> = a.anh.dl.chunks_exact(4).map(|p| p[3]).collect();
            std::fs::write(f("a.u8"), al).unwrap();
            (a.anh.rong, a.anh.cao)
        }
        None => (0, 0),
    };
    let meta = format!("id\t{id}\nn_dinh\t{}\nn_tam\t{}\nuv_ok\t{}\nanh_w\t{w}\nanh_h\t{h}\nnen_mm\t{nen}\ns2_trung_dat_xuyen_tam\t{}\nn_luoi_ve\t{}\nn_dinh_them\t{}\nn_tam_sau\t{}\n", g.dinh.len(), g.tam.len(), u8::from(uv_ok), u8::from(trung), ve.len(), c7.cha.len(), c7.tam.len());
    std::fs::write(f("meta.txt"), meta).unwrap();
    println!("{id}: {} dinh, nen {nen} mm, trung {trung}", g.dinh.len());
}

#[test]
#[ignore = "dữ liệu thật; xuất lưới tóc/da theo giai đoạn cho phân tích Python"]
fn goc_lo_xuat() {
    let goc: PathBuf = xuong_app::ghep::goc_du_an();
    // `GOC_LO_RA` (tương đối từ gốc dự án) đổi thư mục xuất; mặc định như cũ. Từ G-10, s2 / s3 đã gồm `day_mat`.
    let ra = goc.join(std::env::var("GOC_LO_RA").unwrap_or("xuong/_log/dot_1812i/goc_lo".into()));
    std::fs::create_dir_all(&ra).unwrap();
    let p_dm = toc_tep::duong(&goc).expect("danh mục");
    let (mut b, loi) = toc_tep::doc_tep(&p_dm);
    assert!(loi.is_none(), "{loi:?}");
    // như app (`ung_dung_chay.rs`): mức nền chân tóc đọc riêng rồi gắn vào danh mục
    b.chan_toc = xuong_app::ghep::chan_toc::doc_tep(&xuong_app::ghep::chan_toc::duong(&p_dm)).0;
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()).expect("dựng").nv;
    let mat = xuong_nguon::doc_mat::nap(&xuong_nguon::kieu::NguonMat::mac_dinh(&goc), &ncm).expect("dữ liệu mặt");
    let pm = xuong_app::ghep::mat_mi::nap(&goc, &ncm, &mat.khop).expect("chia mặt");
    let chi_mat: Vec<u32> = pm.tam[1].iter().flatten().copied().collect();
    let mut k = KhoTocThat::moi(goc.clone());
    *k.tep().unwrap().write().unwrap() = b.clone();
    k.dat_dinh_mat(chi_mat.clone().into());
    let hop = hop_dau(&nv).unwrap();
    let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let p_dau = b.toc.iter().find_map(|t| t.dau_mau.clone()).expect("đầu mẫu");
    let dm = the_tu_nhom(&xuong_glb::kieu::doc_tep(&goc.join(&p_dau)).unwrap().nhan_vat, |_| true).luoi;
    let m = ma_tran_dau_mau(&dm, hop, &kc).0;
    let dm_m = ap_ma_tran(&dm, m);
    let ym_z: f32 = chi_mat.iter().map(|&i| nv.dinh[i as usize].z).sum::<f32>() / chi_mat.len() as f32;
    ghi_v(&ra.join("daA.v.f32"), &dm_m.dinh);
    ghi_t(&ra.join("daA.t.u32"), &dm_m.tam);
    ghi_v(&ra.join("daB.v.f32"), &nv.dinh);
    ghi_t(&ra.join("daB.t.u32"), &nv.tam);
    let loc = std::env::var("GOC_LO_KIEU").unwrap_or("mh_culturalibre_hair_18,mh_elvs_50s_updo,mh_bob02,mh_short04".into());
    let ds: Vec<_> = b.toc.iter().filter(|t| t.dau_mau.as_ref() == Some(&p_dau) && (loc == "tat_ca" || loc.split(',').any(|x| x == t.id))).collect();
    // lần dựng đầu cho Δy của chính kho, rồi bảng y như kho
    k.dung(&ds[0].id, &nv).expect("dựng");
    let dy = k.xuyen_tam().dy_gan_nhat.expect("Δy");
    let mut bang = bang_dau_mau(&dm, m, dy, hop, &kc, &ThamSoXt::default());
    // G-11: khớp tai như kho thật
    if KHOP_TAI {
        let a: Vec<Vec3> = dm_m.dinh.iter().map(|p| *p + Vec3::Y * dy).collect();
        bang.tai = Some(dung_khop_tai((&a, &dm_m.tam), (&nv.dinh, &nv.tam), tam_xuyen_tam(hop), ym_z, Some(&bang)));
    }
    let o = tam_xuyen_tam(hop);
    let ym: f32 = chi_mat.iter().map(|&i| nv.dinh[i as usize].y).sum::<f32>() / chi_mat.len() as f32;
    let zm: f32 = chi_mat.iter().map(|&i| nv.dinh[i as usize].z).sum::<f32>() / chi_mat.len() as f32;
    let meta = format!("dy\t{dy}\nO\t{} {} {}\nhop_lo\t{} {} {}\nhop_hi\t{} {} {}\nmat_y\t{ym}\nmat_z\t{zm}\nhop_le\t{} {}\nco\t{}\n", o.x, o.y, o.z, hop.0.x, hop.0.y, hop.0.z, hop.1.x, hop.1.y, hop.1.z, bang.hop_le.0, bang.hop_le.1, m.to_scale_rotation_translation().0.x);
    std::fs::write(ra.join("chung.meta.txt"), &meta).unwrap();
    print!("{meta}");
    let mut dsid = String::new();
    for t in &ds {
        mot_kieu(&ra, &mut k, &goc, &t.id, &t.tep, &nv, m, &kc, &bang, dy);
        dsid += &format!("{}\n", t.id);
    }
    std::fs::write(ra.join(if loc == "tat_ca" { "ds_tat_ca.txt" } else { "ds.txt" }), dsid).unwrap();
    // `GOC_LO_THU=glb,glb_khop`: cùng kiểu nhưng đọc từ thư mục khác thay `glb_khop_v2` ⇒ chỉ gđ 0 (`<id>@<thư mục>.g.f32`)
    for thu in std::env::var("GOC_LO_THU").unwrap_or_default().split(',').filter(|s| !s.is_empty()) {
        for t in &ds {
            let p = goc.join(t.tep.replace("glb_khop_v2", thu));
            let Ok(kq) = xuong_glb::kieu::doc_tep(&p) else { println!("{}@{thu}: không đọc được {}", t.id, p.display()); continue };
            let raw = the_tu_nhom(&kq.nhan_vat, |_| true);
            let g = ap_ma_tran(&raw.luoi, m);
            ghi_v(&ra.join(format!("{}@{thu}.g.f32", t.id)), &g.dinh);
            ghi_t(&ra.join(format!("{}@{thu}.t.u32", t.id)), &g.tam);
            println!("{}@{thu}: {} đỉnh {} tam giác", t.id, g.dinh.len(), g.tam.len());
        }
    }
}
