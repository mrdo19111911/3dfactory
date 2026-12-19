//! CỔNG G-9 trên MÃ THẬT (GIAO_DIEN_TOC_TEP.md G-9, cổng (b)–(g)). Đường thật = `KhoTocThat::dung` sau `dat_dinh_mat`;
//! so sánh G-5b = `ma_tran_dau_mau` + `dat_theo_dau_mau`, đo trong cùng bài. Còn so với bản thử cũ "s8 lưới 3" (`xuyen_tam_thu`).
//! `... --test om_dau_thu -- --ignored --nocapture cong_g9` → `_log/dot_1812h/om_dau/cong_g9.tsv` + `cong_g9_tom.txt`.
//! (g) thân khác: `OM_THAN="Head big=1" OM_NHAN=dau_to OM_CHI_IN=1` (chỉ in, không assert) → `cong_g9_<nhãn>.tsv`.
use std::time::Instant;
use xuong_app::ghep::toc_that::KhoTocThat;
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::Vec3;
use xuong_toc::can_dau_mau::{bang_dau_mau, dat_theo_dau_mau, dat_xuyen_tam, tam_xuyen_tam};
use xuong_toc::do_can::day_va_do;
use xuong_toc::nguon_toc::{ap_ma_tran, the_tu_nhom};
use xuong_toc::xuyen_tam::{BangXuyenTam, ThamSoXt};
use xuong_va_cham::kieu::TruongKc;

use crate::chung::{bien, Chung};
use crate::do67::bien_dang;
use crate::do_f::{self, Moc};
use crate::do_ho_fit::{diem_mau, ho_fit, TocFit};
use crate::{ghi, xuyen_tam_thu};

const COT: &str = "id\tn_dinh\tms_dung\tms_ap\ttrung_bit\tlech_thu_mm\tlat5\tlat9\tlat_that5\tlat_that9\ta5\tb5\tc5\ta9\tb9\tc9\tlip9\tho_mau_a%\tfit5_a%\tfit9_a%\tfit5_b%\tfit9_b%\txt_so\txt_tv_mm\txt_max_mm";

#[derive(Default, Clone)]
struct Dong {
    id: String,
    n: usize,
    ms_dung: f64,
    ms_ap: f64,
    trung_bit: bool,
    lech_thu: f32,
    lat: [usize; 2],
    lat_that: [usize; 2],
    /// đẩy loại [a, b, c] cho [G-5b, G-9]
    loai: [[usize; 3]; 2],
    lip: f32,
    ho_mau: f32,
    fit_a: [f32; 2],
    fit_b: [f32; 2],
    xt: (usize, f32, f32),
    /// (đỉnh khác nhau trước/sau day_mat, so_dinh_nang của day_mat)
    nang: (usize, usize),
}

fn bit(v: &[Vec3]) -> Vec<[u32; 3]> {
    v.iter().map(|p| p.to_array().map(f32::to_bits)).collect()
}

/// Đẩy loại a / b / c theo khoảng cách tới đầu mẫu `dm` của đỉnh bị `day_va_do` dời (pre ≠ p).
fn loai(dm: &[f32], pre: &[Vec3], p: &[Vec3]) -> [usize; 3] {
    let mut r = [0; 3];
    for i in (0..p.len()).filter(|&i| p[i] != pre[i]) {
        r[if dm[i] > 0.040 { 2 } else if dm[i] >= 0.001 { 0 } else { 1 }] += 1;
    }
    r
}

/// Lip(u) lớn nhất trên cạnh tam giác (cạnh ≥ 0,01 mm), u = pre − g2, độ dài theo `g`.
fn lip(g: &[Vec3], g2: &[Vec3], pre: &[Vec3], tam: &[[u32; 3]]) -> f32 {
    let mut m = 0.0f32;
    for t in tam {
        for k in 0..3 {
            let (i, j) = (t[k] as usize, t[(k + 1) % 3] as usize);
            let l = g[i].distance(g[j]);
            if l >= 1e-5 {
                m = m.max(((pre[i] - g2[i]) - (pre[j] - g2[j])).length() / l);
            }
        }
    }
    m
}

fn tv_max(mut v: Vec<f64>) -> (f64, f64) {
    v.sort_by(f64::total_cmp);
    (v.get(v.len() / 2).copied().unwrap_or(f64::NAN), v.last().copied().unwrap_or(f64::NAN))
}

/// Kho thật đã nạp danh mục + đỉnh cầu mắt (như `toc_g9.rs::that_antonia_g9`).
fn kho(c: &Chung) -> KhoTocThat {
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&c.goc)).expect("nạp Antonia");
    let mat = xuong_nguon::doc_mat::nap(&xuong_nguon::kieu::NguonMat::mac_dinh(&c.goc), &ncm).expect("dữ liệu mặt");
    let pm = xuong_app::ghep::mat_mi::nap(&c.goc, &ncm, &mat.khop).expect("chia mặt");
    let mut k = KhoTocThat::moi(c.goc.clone());
    *k.tep().unwrap().write().unwrap() = c.b.clone();
    k.dat_dinh_mat(pm.tam[1].iter().flatten().copied().collect());
    k
}

struct Ctx<'a> {
    c: &'a Chung,
    mc: &'a Moc,
    dy: f32,
    bang: &'a BangXuyenTam,
    thu: &'a xuyen_tam_thu::BangXuyenTam,
    ds: &'a [(Vec3, Vec3, f32, bool)],
}

/// Một kiểu: dựng bằng kho thật, rồi đo G-9 (kho) và G-5b trên cùng lưới thô.
fn do_kieu(x: &Ctx, k: &mut KhoTocThat, id: &str, tep: &str) -> Dong {
    let c = x.c;
    let t0 = Instant::now();
    k.dung(id, &c.nv).expect("dựng");
    let ms_dung = t0.elapsed().as_secs_f64() * 1e3;
    let that = k.da_dat(id).expect("da_dat");
    let anh = k.anh(id);
    let a = anh.as_ref().map(|a| &a.anh);
    let raw = the_tu_nhom(&xuong_glb::kieu::doc_tep(&c.goc.join(tep)).unwrap().nhan_vat, |_| true);
    let g = ap_ma_tran(&raw.luoi, c.m);
    let (t9, _, xt, cha) = dat_xuyen_tam(&raw.luoi, c.m, x.dy, x.bang, &c.kc, 1e-3);
    let g2: Vec<Vec3> = g.dinh.iter().map(|q| *q + Vec3::Y * x.dy).collect();
    let mut pre = g2.clone();
    let t1 = Instant::now();
    x.bang.ap(&mut pre);
    if let Some(e) = &x.bang.tai { e.ap(&mut pre); }
    let ms_ap = t1.elapsed().as_secs_f64() * 1e3;
    let p9 = &that.dinh;
    // G-10: "đẩy" của G-9 đo ở kết quả `day_va_do` (trước `day_mat`); `day_mat` đo riêng bằng so_dinh_nang
    let mut p_day = pre.clone();
    day_va_do(&mut p_day, &c.kc, 1e-3);
    // R7: lưới đã chia ⇒ nối dài hình trước nâng bằng trung điểm theo `cha` rồi mới so (đỉnh thêm chưa nâng = trung điểm)
    let mut p_moc = p_day.clone();
    for &[a, b] in &cha {
        p_moc.push((p_moc[a as usize] + p_moc[b as usize]) * 0.5);
    }
    assert_eq!(p_moc.len(), p9.len(), "{id}: số đỉnh sau chia");
    let nang = p_moc.iter().zip(p9.iter()).filter(|(a, b)| a != b).count();
    let (t5, _) = dat_theo_dau_mau(&raw.luoi, c.m, &c.kc, 1e-3);
    let mut pt = g2.clone();
    x.thu.ap(&mut pt);
    day_va_do(&mut pt, &c.kc, 1e-3);
    let lech_thu = pt.iter().zip(p9.iter()).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
    let dm: Vec<f32> = g.dinh.iter().map(|q| c.kc_m.kc(*q).0).collect();
    let (b5, b9) = (bien_dang(&g.dinh, &t5.dinh, &g.tam), bien_dang(&g.dinh, p9, &g.tam));
    // lộ da theo thước ho_fit (như bài do_ho_fit)
    let y_min = x.mc.cam.1 - 0.05;
    let toc_m = TocFit::moi(&g.dinh, &raw.uv, &g.tam, y_min);
    let che: Vec<bool> = x.ds.iter().map(|(p, n, _, _)| toc_m.che(*p, *n, a)).collect();
    let f9 = |p: Vec3| { let mut v = [p + Vec3::Y * x.dy]; x.bang.ap(&mut v); if let Some(e) = &x.bang.tai { e.ap(&mut v); } v[0] };
    let id_f = |p: Vec3| p;
    let r5 = ho_fit(x.ds, &che, &c.kc, &id_f, &TocFit::moi(&t5.dinh, &raw.uv, &g.tam, y_min - 0.05), a);
    let r9 = ho_fit(x.ds, &che, &c.kc, &f9, &TocFit::moi(p9, &raw.uv, &g.tam, y_min - 0.05), a);
    Dong {
        id: id.into(),
        n: g.dinh.len(),
        ms_dung,
        ms_ap,
        trung_bit: bit(&t9.dinh) == bit(p9) && t9.tam == that.tam,
        lech_thu,
        lat: [b5.0, b9.0],
        lat_that: [b5.4, b9.4],
        loai: [loai(&dm, &g.dinh, &t5.dinh), loai(&dm, &pre, &p_day)],
        lip: lip(&g.dinh, &g2, &pre, &g.tam),
        ho_mau: r9.ho_mau,
        fit_a: [r5.fit_a, r9.fit_a],
        fit_b: [r5.fit_b, r9.fit_b],
        xt: (xt.so_dinh, xt.trung_vi * 1e3, xt.lon_nhat * 1e3),
        nang: (nang, xt.mat.so_dinh_nang),
    }
}

fn dong_tsv(d: &Dong) -> String {
    let [l5, l9] = d.loai;
    format!(
        "{}\t{}\t{:.1}\t{:.2}\t{}\t{:.4}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{}\t{:.2}\t{:.2}\n",
        d.id, d.n, d.ms_dung, d.ms_ap, u8::from(d.trung_bit), d.lech_thu * 1e3, d.lat[0], d.lat[1], d.lat_that[0], d.lat_that[1],
        l5[0], l5[1], l5[2], l9[0], l9[1], l9[2], d.lip, d.ho_mau, d.fit_a[0], d.fit_a[1], d.fit_b[0], d.fit_b[1], d.xt.0, d.xt.1, d.xt.2
    )
}

/// (trung vị, p90) của dòng DA_DAU trong kết quả `do_f::d1`.
fn da_dau(s: &str) -> (f32, f32, f32) {
    let v: Vec<f32> = s.lines().find(|l| l.split('\t').nth(1) == Some("DA_DAU")).unwrap().split('\t').skip(4).map(|x| x.parse().unwrap()).collect();
    (v[0], v[1], v[2])
}

#[test]
#[ignore = "dữ liệu thật; cổng G-9 (b)–(g) trên mã thật"]
fn cong_g9() {
    let nhan = bien("OM_NHAN").unwrap_or("goc".into());
    let c = crate::chung::chuan_bi();
    let mc = do_f::moc(&c);
    let mut k = kho(&c);
    let loc = bien("OM_KIEU");
    let ds_t: Vec<_> = c.b.toc.iter().filter(|t| t.dau_mau.is_some() && loc.as_ref().is_none_or(|b| b.split(',').any(|x| t.id.contains(x)))).collect();
    let p_dau = ds_t[0].dau_mau.clone().unwrap();
    assert!(ds_t.iter().all(|t| t.dau_mau.as_ref() == Some(&p_dau)), "bài giả định một đầu mẫu chung");
    // lần dựng đầu: kho dựng bảng; lấy Δy của chính kho
    let t0 = Instant::now();
    k.dung(&ds_t[0].id, &c.nv).expect("dựng");
    let ms_dau = t0.elapsed().as_secs_f64() * 1e3;
    let dy = k.xuyen_tam().dy_gan_nhat.expect("Δy");
    let dm = the_tu_nhom(&xuong_glb::kieu::doc_tep(&c.goc.join(&p_dau)).unwrap().nhan_vat, |_| true).luoi;
    let t1 = Instant::now();
    let bang = bang_dau_mau(&dm, c.m, dy, c.hop, &c.kc, &ThamSoXt::default());
    let ms_bang = t1.elapsed().as_secs_f64() * 1e3;
    let mut bang = bang;
    crate::khop_tai::them_tai(&c, dy, &mut bang); // G-11: đường test có cùng bước khớp tai như kho thật
    let t2 = Instant::now();
    let ts_thu = xuyen_tam_thu::ThamSoXt { sigma_do: 8.0, buoc_do: 3.0, ..xuyen_tam_thu::ThamSoXt::default() };
    let thu = xuyen_tam_thu::BangXuyenTam::dung(&xuyen_tam_thu::Doi(&c.kc_m, Vec3::Y * dy), &c.kc, mc.tam_cau, &ts_thu);
    let ms_thu = t2.elapsed().as_secs_f64() * 1e3;
    let mut s = format!(
        "than {nhan}: dy kho {:+.2} mm (thu json {:+.2}); tam lo {:?} thu {:?}; bang that {ms_bang:.0} ms (nhieu luong) hop le {:?}; bang thu {ms_thu:.0} ms (1 luong) hop le {:?}; dung dau tien {ms_dau:.0} ms\n",
        dy * 1e3, mc.dy * 1e3, tam_xuyen_tam(c.hop), mc.tam_cau, bang.hop_le, thu.hop_le
    );
    let d1 = do_f::d1(&c, &mc, "g9", dy, Some(&bang));
    let (d_tv, d_p90, d_max) = da_dau(&d1);
    s += &d1;
    let top_m = c.dm_m.dinh.iter().fold(f32::MIN, |a, p| a.max(p.y));
    let ds = diem_mau(&c.dm_m.dinh, &c.dm_m.tam, mc.tam_cau, mc.mat_m + 0.5 * (top_m - mc.mat_m), mc.cam.1);
    let x = Ctx { c: &c, mc: &mc, dy, bang: &bang, thu: &thu, ds: &ds };
    let mut tsv = format!("{COT}\n");
    let mut dd = Vec::new();
    for t in &ds_t {
        let d = do_kieu(&x, &mut k, &t.id, &t.tep);
        println!("{} xong: {:.0} ms, lech thu {:.4} mm", d.id, d.ms_dung, d.lech_thu * 1e3);
        tsv += &dong_tsv(&d);
        dd.push(d);
    }
    let duoi = if nhan == "goc" { String::new() } else { format!("_{nhan}") };
    ghi(&format!("cong_g9{duoi}.tsv"), &tsv);
    s += &format!("so lan kho dung bang: {}\n", k.xuyen_tam().so_lan_dung_bang);
    let loi = tong_ket(&mut s, &dd, (d_tv, d_p90, d_max));
    println!("{s}");
    ghi(&format!("cong_g9_tom{duoi}.txt"), &s);
    if bien("OM_CHI_IN").is_none() {
        assert!(loi.is_empty(), "CỔNG TRƯỢT:\n{}", loi.join("\n"));
    }
}

/// Cộng tổng, ghi vào `s`, trả danh sách cổng trượt.
fn tong_ket(s: &mut String, dd: &[Dong], (d_tv, d_p90, d_max): (f32, f32, f32)) -> Vec<String> {
    let sum = |f: &dyn Fn(&Dong) -> usize| dd.iter().map(f).sum::<usize>();
    let (lat5, lat9) = (sum(&|d| d.lat[0]), sum(&|d| d.lat[1]));
    let (lt5, lt9) = (sum(&|d| d.lat_that[0]), sum(&|d| d.lat_that[1]));
    let a: [[usize; 3]; 2] = [0, 1].map(|j| [0, 1, 2].map(|i| sum(&|d| d.loai[j][i])));
    let lip = dd.iter().map(|d| d.lip).fold(0.0f32, f32::max);
    let n1 = dd.iter().filter(|d| d.fit_a[1] >= 1.0).count();
    let n3: Vec<&str> = dd.iter().filter(|d| d.fit_a[1] >= 3.0 && d.ho_mau < 3.0).map(|d| d.id.as_str()).collect();
    let n1_5 = dd.iter().filter(|d| d.fit_a[0] >= 1.0).count();
    let n3_5 = dd.iter().filter(|d| d.fit_a[0] >= 3.0 && d.ho_mau < 3.0).count();
    let (ap_tv, ap_max) = tv_max(dd.iter().map(|d| d.ms_ap).collect());
    let (dung_tv, dung_max) = tv_max(dd.iter().map(|d| d.ms_dung).collect());
    let lech = dd.iter().map(|d| d.lech_thu).fold(0.0f32, f32::max);
    let k_bit = dd.iter().filter(|d| d.trung_bit).count();
    let fa = dd.iter().max_by(|x, y| x.fit_a[1].total_cmp(&y.fit_a[1])).map_or(("-", 0.0), |d| (d.id.as_str(), d.fit_a[1]));
    *s += &format!(
        "{} kieu; kho trung bit dat_xuyen_tam: {k_bit}/{}\n(b) da dau tv {d_tv:.2} p90 {d_p90:.2} max {d_max:.2} mm; Lip max {lip:.3}\n(c) lat G-5b {lat5} -> G-9 {lat9} (that {lt5} -> {lt9})\n(d) day a/b/c G-5b {:?} -> G-9 {:?}\n(e) ho_fit a: >=1% G-5b {n1_5} -> G-9 {n1}; >=3% ngoai von ho G-5b {n3_5} -> G-9 {} {n3:?}; lon nhat G-9 {} {:.2}%\n(f) ap tv {ap_tv:.2} max {ap_max:.2} ms; dung tron tv {dung_tv:.1} max {dung_max:.1} ms\nlech ma that - ban thu lon nhat {:.4} mm\n",
        dd.len(), dd.len(), a[0], a[1], n3.len(), fa.0, fa.1, lech * 1e3
    );
    let nang_ok = dd.iter().filter(|d| d.nang.0 == d.nang.1).count();
    *s += &format!("(d') kiem nhat quan so dinh nang day_mat: {nang_ok}/{} kieu; lech: {:?}\n", dd.len(), dd.iter().filter(|d| d.nang.0 != d.nang.1).map(|d| (d.id.as_str(), d.nang)).collect::<Vec<_>>());
    let mut loi = Vec::new();
    let mut cong = |ok: bool, ten: String| { *s += &format!("  {} {ten}\n", if ok { "DAT " } else { "TRUOT" }); if !ok { loi.push(ten) } };
    cong(d_tv <= 1.0 && d_p90 <= 2.0, format!("(b) da dau tv {d_tv:.2} <= 1,0 va p90 {d_p90:.2} <= 2,0 mm"));
    cong(lip < 1.0, format!("(b) Lip max {lip:.3} < 1"));
    cong(lat9 <= lat5, format!("(c) lat {lat9} <= G-5b {lat5}"));
    cong(2 * a[1][0] <= a[0][0], format!("(d) day loai a {} <= nua G-5b {}", a[1][0], a[0][0]));
    cong(nang_ok == dd.len(), format!("(d') so dinh nang day_mat khop {nang_ok}/{}", dd.len()));
    cong(n1 <= 7 && n3.is_empty(), format!("(e) ho_fit >=1% {n1} <= 7, >=3% ngoai von ho {}", n3.len()));
    cong(ap_max <= 30.0, format!("(f) ap max {ap_max:.2} <= 30 ms"));
    loi
}
