//! CỔNG G-11 "khớp riêng vùng tai" trên dữ liệu thật (Antonia + 67 kiểu có đầu mẫu).
//! `... --test om_dau_thu -- --ignored --nocapture tai_that`     (a) tìm tai trên da thật so với `goc_tai/tai_hinh.json` ± 2 mm
//! `... --test om_dau_thu -- --ignored --nocapture khop_tai_67`  (b) (c) (e) → `_log/dot_1812i/khop_tai/bang_tai.tsv` + `tom.txt`
//! "Trước" = `dat_xuyen_tam` với bảng KHÔNG có khớp tai (= đường cũ / `KHOP_TAI = false`); "sau" = kho thật (`KhoTocThat`,
//! gồm E khi `KHOP_TAI`). Cả hai đo SAU đẩy đỉnh + `day_mat`. cat_A (đầu mẫu, gđ g) đọc từ `goc_tai/cat.tsv` của Python.
use std::collections::HashMap;
use std::time::Instant;
use xuong_app::ghep::toc_that::KhoTocThat;
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::Vec3;
use xuong_toc::can_dau_mau::{bang_dau_mau, dat_xuyen_tam, tam_xuyen_tam};
use xuong_toc::khop_tai::{dung_khop_tai, KHOP_TAI};
use xuong_toc::nguon_toc::{ap_ma_tran, the_tu_nhom};
use xuong_toc::tim_tai::tim_tai;
use xuong_toc::xuyen_tam::{BangXuyenTam, ThamSoXt};

use super::cat_tai::{cat_dac, dac, tai_dem};
use super::chung::{bien, Chung};
use super::do67::bien_dang;

const RA: &str = "xuong/_log/dot_1812i/khop_tai";

/// Chỉ số đỉnh mắt của Antonia (như `cong_g9::kho`).
fn chi_mat(c: &Chung) -> Vec<u32> {
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&c.goc)).expect("nạp Antonia");
    let mat = xuong_nguon::doc_mat::nap(&xuong_nguon::kieu::NguonMat::mac_dinh(&c.goc), &ncm).expect("dữ liệu mặt");
    let pm = xuong_app::ghep::mat_mi::nap(&c.goc, &ncm, &mat.khop).expect("chia mặt");
    pm.tam[1].iter().flatten().copied().collect()
}

/// Gắn khớp tai (như kho thật) vào bảng `bang` dựng bằng `bang_dau_mau` ở đường test (cho bài khác dùng, vd. `cong_g9`).
pub fn them_tai(c: &Chung, dy: f32, bang: &mut BangXuyenTam) {
    if !KHOP_TAI { return }
    let chi = chi_mat(c);
    let mat_z = chi.iter().map(|&i| c.nv.dinh[i as usize].z).sum::<f32>() / chi.len() as f32;
    let a: Vec<Vec3> = c.dm_m.dinh.iter().map(|p| *p + Vec3::Y * dy).collect();
    let e = dung_khop_tai((&a, &c.dm_m.tam), (&c.nv.dinh, &c.nv.tam), tam_xuyen_tam(c.hop), mat_z, Some(bang));
    bang.tai = Some(e);
}

/// Kho thật + chỉ số đỉnh mắt.
fn kho(c: &Chung) -> (KhoTocThat, Vec<u32>) {
    let chi = chi_mat(c);
    let mut k = KhoTocThat::moi(c.goc.clone());
    *k.tep().unwrap().write().unwrap() = c.b.clone();
    k.dat_dinh_mat(chi.clone().into());
    (k, chi)
}

/// Δy của kho (dựng kiểu đầu tiên có đầu mẫu).
fn dy(c: &Chung, k: &mut KhoTocThat) -> f32 {
    let id = c.b.toc.iter().find(|t| t.dau_mau.is_some()).unwrap().id.clone();
    k.dung(&id, &c.nv).expect("dựng");
    k.xuyen_tam().dy_gan_nhat.expect("Δy")
}

fn ghi(ten: &str, s: &str) {
    let p = xuong_app::ghep::goc_du_an().join(RA);
    std::fs::create_dir_all(&p).unwrap();
    std::fs::write(p.join(ten), s).unwrap();
}

/// Giá trị số `khoa` trong khối `"ten"` của tai_hinh.json (đọc thô, không cần serde).
fn json_so(s: &str, ten: &str, khoa: &str) -> f64 {
    let b = &s[s.find(&format!("\"{ten}\"")).expect(ten)..];
    let v = &b[b.find(&format!("\"{khoa}\":")).expect(khoa) + khoa.len() + 3..];
    v[..v.find([',', '\n']).unwrap()].trim().parse().unwrap()
}

#[test]
#[ignore = "dữ liệu thật; G-11 (a) tìm tai trên da thật"]
fn tai_that() {
    let c = super::chung::chuan_bi();
    let (mut k, _) = kho(&c);
    let dy = dy(&c, &mut k);
    let a: Vec<Vec3> = c.dm_m.dinh.iter().map(|p| *p + Vec3::Y * dy).collect();
    let o = tam_xuyen_tam(c.hop);
    let js = std::fs::read_to_string(c.goc.join("xuong/_log/dot_1812i/goc_tai/tai_hinh.json")).expect("tai_hinh.json");
    let mut s = format!("O {o:?}, dy {:.3} mm\n", dy * 1e3);
    let mut lech = 0.0f64;
    for (ten, d, t) in [("A", &a, &c.dm_m.tam), ("B", &c.nv.dinh, &c.nv.tam)] {
        for dau in [1.0f32, -1.0] {
            let t0 = Instant::now();
            let r = tim_tai(d, t, o, dau);
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            let khoa = format!("{ten}{:+}", dau as i32);
            let py = ["y_duoi", "y_tren", "z_sau", "z_truoc"].map(|k| json_so(&js, &khoa, k));
            let rs = r.hop.map(|v| v * 1e3);
            let l = (0..4).map(|i| (rs[i] - py[i]).abs()).fold(0.0, f64::max);
            lech = lech.max(l);
            s += &format!("{khoa}: {} mm² (py {}), hộp y {:.1}..{:.1} z {:.1}..{:.1} (py y {:.1}..{:.1} z {:.1}..{:.1}), lệch {l:.1} mm, {} tam giác, {ms:.0} ms\n",
                r.dien_tich, json_so(&js, &khoa, "dien_tich_mm2"), rs[0], rs[1], rs[2], rs[3], py[0], py[1], py[2], py[3], r.tg.len());
        }
    }
    println!("{s}");
    ghi("tai_that.txt", &s);
    assert!(lech <= 2.0, "hộp tai lệch {lech:.1} mm > 2 mm");
}

/// cat_A (Python, gđ g, tổng hai bên) theo id.
fn cat_a(c: &Chung) -> HashMap<String, usize> {
    let s = std::fs::read_to_string(c.goc.join("xuong/_log/dot_1812i/goc_tai/cat.tsv")).expect("cat.tsv");
    let mut m = HashMap::new();
    for l in s.lines().skip(1) {
        let f: Vec<&str> = l.split('\t').collect();
        if f[1] == "g" { *m.entry(f[0].to_string()).or_insert(0) += f[4].parse::<usize>().unwrap() }
    }
    m
}

/// Lip(u) trên cạnh (duy nhất) dài > 0,2 mm ở `g2`, u = `pe` − `g2`: tất cả tỉ số.
fn lip(g2: &[Vec3], pe: &[Vec3], tam: &[[u32; 3]], out: &mut Vec<f32>) -> f32 {
    let mut e: Vec<(u32, u32)> = tam.iter().flat_map(|t| (0..3).map(move |k| (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3])))).collect();
    e.sort_unstable();
    e.dedup();
    let mut m = 0.0f32;
    for (i, j) in e.into_iter().map(|(i, j)| (i as usize, j as usize)) {
        let l = g2[i].distance(g2[j]);
        if l > 2e-4 {
            let r = ((pe[i] - g2[i]) - (pe[j] - g2[j])).length() / l;
            m = m.max(r);
            out.push(r);
        }
    }
    m
}

#[test]
#[ignore = "dữ liệu thật; G-11 (b) (c) (e) trên 67 kiểu"]
fn khop_tai_67() {
    let c = super::chung::chuan_bi();
    let (mut k, chi) = kho(&c);
    let dy = dy(&c, &mut k);
    let o = tam_xuyen_tam(c.hop);
    let mat_z = chi.iter().map(|&i| c.nv.dinh[i as usize].z).sum::<f32>() / chi.len() as f32;
    let dm = the_tu_nhom(&xuong_glb::kieu::doc_tep(&c.goc.join(c.b.toc.iter().find_map(|t| t.dau_mau.clone()).unwrap())).unwrap().nhan_vat, |_| true).luoi;
    let bang0 = bang_dau_mau(&dm, c.m, dy, c.hop, &c.kc, &ThamSoXt::default());
    let mut bang1 = bang_dau_mau(&dm, c.m, dy, c.hop, &c.kc, &ThamSoXt::default());
    let a: Vec<Vec3> = c.dm_m.dinh.iter().map(|p| *p + Vec3::Y * dy).collect();
    let mut ms_dung = Vec::new();
    for _ in 0..3 {
        let e = dung_khop_tai((&a, &c.dm_m.tam), (&c.nv.dinh, &c.nv.tam), o, mat_z, Some(&bang1));
        ms_dung.push(e.ms_dung);
        bang1.tai = Some(e);
    }
    let e = bang1.tai.as_ref().unwrap();
    let tb = [0, 1].map(|i| tai_dem(&c.nv.dinh, &c.nv.tam, &e.tai[1][i]));
    let ca = cat_a(&c);
    let mut s = format!("KHOP_TAI = {KHOP_TAI}; mat_z {mat_z:.4}; dựng E {ms_dung:.0?} ms; S +x {:?} -x {:?}\n", e.s[0], e.s[1]);
    for (i, b) in ["+x", "-x"].iter().enumerate() {
        let (ta, tbb) = (&e.tai[0][i], &e.tai[1][i]);
        s += &format!("tai {b}: A {} mm² hộp {:.1?}, B {} mm² hộp {:.1?}\n", ta.dien_tich, ta.hop.map(|v| v * 1e3), tbb.dien_tich, tbb.hop.map(|v| v * 1e3));
    }
    let mut tsv = String::from("id\tcat_A\ttruoc_px\ttruoc_mx\ttruoc\tsau_px\tsau_mx\tsau\tvuot_truoc\tvuot_sau\tE_dinh\tE_max_mm\tlip_ER\tlat_truoc\tlat_sau\ttran_doi\tms_ap\tkho_trung_test\n");
    let (mut tong, mut lips, mut ms_ap, mut dong) = ([0usize; 6], Vec::new(), Vec::new(), Vec::new());
    for t in c.b.toc.iter().filter(|t| t.dau_mau.is_some()) {
        let raw = the_tu_nhom(&xuong_glb::kieu::doc_tep(&c.goc.join(&t.tep)).unwrap().nhan_vat, |_| true);
        let g = ap_ma_tran(&raw.luoi, c.m);
        let g2: Vec<Vec3> = g.dinh.iter().map(|q| *q + Vec3::Y * dy).collect();
        let (t0, ..) = dat_xuyen_tam(&raw.luoi, c.m, dy, &bang0, &c.kc, 1e-3);
        let (t1, _, xt1, _) = dat_xuyen_tam(&raw.luoi, c.m, dy, &bang1, &c.kc, 1e-3);
        k.dung(&t.id, &c.nv).expect("dựng");
        let that = k.da_dat(&t.id).expect("da_dat");
        let trung = that.dinh == t1.dinh;
        let anh = k.anh(&t.id);
        let dc = dac(&g.tam, &raw.uv, anh.as_ref().map(|a| &a.anh));
        let dem = |p: &[Vec3]| tb.each_ref().map(|tai| cat_dac(p, &g.tam, &dc, tai));
        let (n0, n1) = (dem(&t0.dinh), dem(&that.dinh));
        let mut pre = g2.clone();
        bang1.ap(&mut pre);
        let mut pe = pre.clone();
        e.ap(&mut pe);
        let tran = (0..pre.len()).filter(|&i| pre[i].z >= mat_z - 0.030 && pre[i] != pe[i]).count();
        let l = lip(&g2, &pe, &g.tam, &mut lips);
        let (l0, l1) = (bien_dang(&g.dinh, &t0.dinh, &g.tam).0, bien_dang(&g.dinh, &that.dinh, &g.tam).0);
        let cat_a = *ca.get(&t.id).unwrap_or(&0);
        let vuot = |n: usize| n as f64 > cat_a as f64 + (0.1 * cat_a as f64).max(5.0);
        let (s0, s1) = (n0[0] + n0[1], n1[0] + n1[1]);
        tong = [tong[0] + s0, tong[1] + s1, tong[2] + usize::from(vuot(s0)), tong[3] + usize::from(vuot(s1)), tong[4] + l0, tong[5] + l1];
        ms_ap.push(xt1.tai.ms as f64);
        tsv += &format!("{}\t{cat_a}\t{}\t{}\t{s0}\t{}\t{}\t{s1}\t{}\t{}\t{}\t{:.2}\t{l:.3}\t{l0}\t{l1}\t{tran}\t{:.2}\t{}\n", t.id, n0[0], n0[1], n1[0], n1[1], u8::from(vuot(s0)), u8::from(vuot(s1)), xt1.tai.so_dinh_doi, xt1.tai.doi_max * 1e3, xt1.tai.ms, u8::from(trung));
        dong.push((t.id.clone(), s0, s1, l, tran, trung, cat_a));
        println!("{}: cắt {s0} -> {s1}, Lip {l:.3}, trán đổi {tran}, kho = test {trung}", t.id);
    }
    ghi("bang_tai.tsv", &tsv);
    lips.sort_by(f32::total_cmp);
    let lip_max = lips.last().copied().unwrap_or(0.0);
    let lip99 = lips.get(((lips.len() as f32 - 1.0) * 0.99) as usize).copied().unwrap_or(0.0);
    ms_ap.sort_by(f64::total_cmp);
    let ap_tv = ms_ap[ms_ap.len() / 2];
    let n3 = |f: &dyn Fn(&(String, usize, usize, f32, usize, bool, usize)) -> usize| dong.iter().filter(|d| f(d) >= 3).count();
    let tran: usize = dong.iter().map(|d| d.4).sum();
    let khong_trung: Vec<&str> = dong.iter().filter(|d| !d.5).map(|d| d.0.as_str()).collect();
    let mut doi: Vec<_> = dong.iter().map(|d| (d.0.as_str(), d.1 as i64 - d.2 as i64, d.1, d.2)).collect();
    doi.sort_by_key(|d| -d.1.abs());
    s += &format!(
        "{} kieu; cat tai B (dac): truoc {} -> sau {} (moc Python s3 2263, nguong <= 1923,55); kieu >= 3 manh: {} -> {}; vuot A: {} -> {} (nguong < 22)\n\
         Lip(E∘R) max {lip_max:.3} p99 {lip99:.3}; lat truoc {} -> sau {} (nguong <= 3249); dinh tran E doi: {tran}\n\
         dung E tv {:.0} ms; ap trung vi {ap_tv:.2} ms, max {:.2} ms; kho != duong test (bang1): {khong_trung:?}\n10 kieu doi nhieu nhat: {:?}\n",
        dong.len(), tong[0], tong[1], n3(&|d| d.1), n3(&|d| d.2), tong[2], tong[3], tong[4], tong[5], ms_dung[1], ms_ap.last().unwrap(), &doi[..10.min(doi.len())]
    );
    let mut loi = Vec::new();
    let mut cong = |ok: bool, ten: String| { s += &format!("  {} {ten}\n", if ok { "DAT  " } else { "TRUOT" }); if !ok { loi.push(ten) } };
    cong(tong[1] as f64 <= 2263.0 * 0.85, format!("(b) cat tai {} <= 1923,55", tong[1]));
    cong(tong[3] < 22, format!("(b) vuot A {} < 22", tong[3]));
    cong(lip_max < 1.0, format!("(c) Lip(E∘R) {lip_max:.3} < 1"));
    cong(tong[5] <= 3249, format!("(c) lat {} <= 3249", tong[5]));
    cong(tran == 0, format!("(c) dinh tran doi {tran} = 0"));
    cong(ms_dung[1] <= 150.0, format!("(e) dung {:.0} ms <= 150", ms_dung[1]));
    cong(ap_tv <= 5.0, format!("(e) ap trung vi {ap_tv:.2} ms <= 5"));
    println!("{s}");
    ghi(if KHOP_TAI { "tom.txt" } else { "tom_tat_khop.txt" }, &s);
    if bien("KT_CHI_IN").is_none() {
        assert!(loi.is_empty(), "CỔNG TRƯỢT:\n{}", loi.join("\n"));
    }
}
