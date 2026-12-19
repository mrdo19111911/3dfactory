//! DA-5.2 đợt 13 "da quanh xương đòn ở vai 150°" — CHẨN ĐOÁN (chỉ in, `DO` mỗi dòng một ô).
//! Quét mức nhịp đòn (0 = tư thế cổng cũ, theo `xuong_don.rs`, 20/25/30, 2:1) với tổng nâng 150°, cho #14, #16, #18+#16:
//! mọi chỉ số P của ô `vai_150` L/R + lật/xuyên; rồi TÁCH chỗ hỏng theo vùng dọc xương đòn
//! (s = chiếu lên đoạn đầu đòn (ức–đòn) → đầu cánh tay (ổ chảo), 0 = khớp ức–đòn, 1 = tâm vai): "uc" s < 0,5 (đòn–ức/gốc cổ),
//! "vai" s ≥ 0,5 (vai/nách quanh ổ chảo); và theo loại trọng số trội: tay (cây cánh tay), phu_vai (xương phụ khớp vai),
//! don (xương đòn), phu_don (xương phụ khớp ức–đòn nếu có), than.
//! Chạy: `cargo test -p xuong-do-da --release --test uc_don_cd -- --ignored --nocapture --test-threads=1`.
mod chung_cong;
mod chung_uc_don;

use chung_cong::antonia;
use chung_uc_don::{do_vai, dong, muc_nhip, tu_the_muc, OVai};
use std::collections::BTreeMap;
use xuong_do_da::cong::cat::cat_nhan_vat;
use xuong_do_da::gian::chi_tiet_gian;
use xuong_do_da::lat::mat_na_lat;
use xuong_do_da::the_tich::the_tich_kin;
use xuong_do_da::vung::tam_doan;
use xuong_do_da::xuyen::{cap_tu_xuyen, tam_cham};
use xuong_kieu::kieu::*;

const LOAI: [&str; 5] = ["tay", "phu_vai", "don", "phu_don", "than"];

/// Hình một bên: đầu đòn (ức–đòn), tâm vai, hướng đòn, dài đòn, hướng cánh tay; loại xương.
struct Hinh { sc: DVec3, gh: DVec3, u: DVec3, dai: f64, a: DVec3, loai: Vec<usize>, i_tay: usize }

impl Hinh {
    fn moi(k: &BoKhung, phai: bool) -> Hinh {
        let b = |t: TenVrm| k.vrm_xuong(if phai { t.doi_ben() } else { t }).unwrap();
        let (don, tay, cang) = (b(TenVrm::LeftShoulder), b(TenVrm::LeftUpperArm), b(TenVrm::LeftLowerArm));
        let (sc, gh) = (k.dau(don).as_dvec3(), k.dau(tay).as_dvec3());
        let mut cay = vec![false; k.so_xuong()];
        cay[tay] = true;
        for j in tay + 1..k.so_xuong() {
            cay[j] = k.xuong[j].cha.is_some_and(|c| cay[c]);
        }
        let cha_don = k.xuong[don].cha;
        let loai = (0..k.so_xuong()).map(|j| {
            let x = &k.xuong[j];
            if cay[j] { 0 } else if x.lop != LopXuong::Chinh && x.cha == Some(don) { 1 } else if j == don { 2 }
            else if x.lop != LopXuong::Chinh && x.cha == cha_don && x.ten.starts_with(&k.xuong[don].ten) { 3 } else { 4 }
        }).collect();
        Hinh { sc, gh, u: (gh - sc).normalize(), dai: (gh - sc).length(), a: (k.dau(cang).as_dvec3() - gh).normalize(), loai, i_tay: tay }
    }
    /// (s dọc đòn, t mm dọc cánh tay từ tâm vai).
    fn vi_tri(&self, p: DVec3) -> (f64, f64) {
        ((p - self.sc).dot(self.u) / self.dai, (p - self.gh).dot(self.a) * 1000.0)
    }
    fn loai_tam(&self, nv: &NhanVat, t: &[u32; 3]) -> usize {
        let da = nv.da.as_ref().unwrap();
        let mut s = [0f64; 5];
        for &v in t {
            let (x, w) = da.hang(v as usize);
            x.iter().zip(w).for_each(|(&b, &w)| s[self.loai[b as usize]] += w as f64);
        }
        (0..5).max_by(|&a, &b| s[a].total_cmp(&s[b])).unwrap()
    }
}

fn tam(nv: &NhanVat, t: &[u32; 3]) -> DVec3 {
    t.iter().map(|&v| nv.dinh[v as usize].as_dvec3()).sum::<DVec3>() / 3.0
}

fn vung(s: f64) -> &'static str {
    if s < 0.5 { "uc" } else { "vai" }
}

/// Gom (vùng/loại) → (số, s min, s max, t min, t max).
fn gom(m: &mut BTreeMap<String, (u32, f64, f64, f64, f64)>, k: String, s: f64, t: f64) {
    let e = m.entry(k).or_insert((0, f64::MAX, f64::MIN, f64::MAX, f64::MIN));
    *e = (e.0 + 1, e.1.min(s), e.2.max(s), e.3.min(t), e.4.max(t));
}

fn in_gom(nhan: &str, m: &BTreeMap<String, (u32, f64, f64, f64, f64)>) {
    let s: Vec<String> = m.iter().map(|(k, e)| format!("{k}:{} s[{:.2},{:.2}] t[{:+.0},{:+.0}]", e.0, e.1, e.2, e.3, e.4)).collect();
    println!("   {nhan} {}", s.join(" | "));
}

/// Tách chỗ hỏng của một ô theo vùng × loại trọng số.
fn chi_tiet(nv: &NhanVat, o: &OVai, dinh: &[Vec3], mt: &[Mat4]) {
    let h = Hinh::moi(&nv.khung, o.phai);
    let tn = &o.vd.tam_nhom;
    let nhan = |n: usize| {
        let (s, t) = h.vi_tri(tam(nv, &tn[n]));
        (format!("{}/{}", vung(s), LOAI[h.loai_tam(nv, &tn[n])]), s, t)
    };
    let lat = mat_na_lat(nv, mt, dinh, tn);
    let ct = chi_tiet_gian(&nv.dinh, dinh, tn);
    let (mut ml, mut mb, mut mg, mut mx) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    for n in 0..tn.len() {
        let (k, s, t) = nhan(n);
        if lat[n] { gom(&mut ml, k.clone(), s, t) }
        if ct.mat_na_bep[n] { gom(&mut mb, k.clone(), s, t) }
        if ct.mat_na_gian[n] { gom(&mut mg, k, s, t) }
    }
    let bo = tam_cham(&nv.dinh, tn);
    for (x, y) in cap_tu_xuyen(dinh, tn).into_iter().filter(|&(x, y)| !bo[x as usize] && !bo[y as usize]) {
        let (a, b) = (nhan(x as usize), nhan(y as usize));
        let mut p = [a.0, b.0];
        p.sort();
        gom(&mut mx, p.join(" X "), a.1.min(b.1), a.2.min(b.2));
    }
    in_gom("LAT", &ml);
    in_gom("XUYEN", &mx);
    in_gom("BEP", &mb);
    in_gom("GIAN2", &mg);
    for (ten, lon) in [("cmax", true), ("cmin", false)] {
        let it = ct.ti_le_canh.iter().enumerate().flat_map(|(n, c)| (0..3).map(move |e| (n, c[e])));
        let (n, r) = if lon { it.max_by(|a, b| a.1.total_cmp(&b.1)) } else { it.min_by(|a, b| a.1.total_cmp(&b.1)) }.unwrap();
        let (k, s, t) = nhan(n);
        println!("   {ten} {r:.3} tai {k} s {s:.2} t {t:+.0} mm");
    }
    let lay = |a: f32, b: f32| -> Vec<[u32; 3]> { tam_doan(nv, h.i_tay, a, b).iter().map(|&k| nv.tam[k as usize]).collect() };
    let v: Vec<String> = [(-0.4f32, -0.2f32), (-0.2, 0.0), (0.0, 0.2), (0.2, 0.4)].iter().map(|&(a, b)| {
        let t = lay(a, b);
        format!("[{a:+.1},{b:+.1}] {:.3}", the_tich_kin(dinh, &t) / the_tich_kin(&nv.dinh, &t).max(1e-30))
    }).collect();
    println!("   V lat: {}", v.join(" | "));
}

/// (#14, #16, #18+#16), đã cắt k = 6.
fn cau_hinh(goc: &NhanVat) -> Vec<(&'static str, NhanVat)> {
    use xuong_phu::cau_hinh_18::{them_theo_18, CauHinhPhu18, DE_XUAT_18};
    let c18 = CauHinhPhu18 { k_doan_chi: true, ..DE_XUAT_18 };
    vec![("#14", xuong_phu::cau_hinh::them_mac_dinh(goc).unwrap()),
         ("#16", xuong_phu::cau_hinh_16::them_theo_16(goc, &xuong_phu::cau_hinh_16::DE_XUAT_16).unwrap()),
         ("#18+#16", them_theo_18(goc, &c18).unwrap())]
        .into_iter().map(|(t, nv)| (t, cat_nhan_vat(&nv, 6))).collect()
}

/// Quét ứng viên #19 trên #18+#16 (chỉ ô `vai_150`): `UC19_RONG="2.5,3,…"` (dải khớp vai) × gốc đai tắt/bật, ở mọi mức.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn uc_don_19_quet() {
    use xuong_phu::cau_hinh_19::{them_theo_19, CauHinhPhu19, DE_XUAT_19};
    let goc = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let ds = std::env::var("UC19_RONG").unwrap_or_else(|_| "0,2.5,3,3.5,4".into());
    for r in ds.split(',').filter_map(|x| x.trim().parse::<f64>().ok()) {
        for goc_dai in [false, true] {
            let vong_dai = std::env::var("UC19_VONG").ok().and_then(|x| x.parse().ok());
            let ch = CauHinhPhu19 { rong_dai: (r > 0.0).then_some(r), vong_dai, goc_dai, ..DE_XUAT_19 };
            let nv = cat_nhan_vat(&them_theo_19(&goc, &ch).unwrap(), 6);
            for (mt, don) in muc_nhip(&nv.khung) {
                let ((dinh, _, ma), o) = do_vai(&nv, &phu, &tu_the_muc(&nv, don));
                for x in &o {
                    println!("{}", dong(&format!("#19 dai {r} goc {} muc {mt:14}", goc_dai as u8), x));
                    if std::env::var("UC19_CHI_TIET").is_ok() { chi_tiet(&nv, x, &dinh, &ma) }
                }
            }
        }
    }
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn uc_don_quet() {
    let goc = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let k = &goc.khung;
    for phai in [false, true] {
        let h = Hinh::moi(k, phai);
        let don = k.vrm_xuong(if phai { TenVrm::RightShoulder } else { TenVrm::LeftShoulder }).unwrap();
        let cha = k.xuong[don].cha.map(|c| k.xuong[c].ten.clone());
        println!("KHUNG {} don {} cha {cha:?} | dau don -> tam vai {:.1} mm | con chinh cua don {}", if phai { "R" } else { "L" },
                 k.xuong[don].ten, h.dai * 1000.0, k.con(don).filter(|&j| k.xuong[j].lop == LopXuong::Chinh).count());
    }
    for (ten, nv) in cau_hinh(&goc) {
        for (mt, don) in muc_nhip(&nv.khung) {
            let ((dinh, _, ma), o) = do_vai(&nv, &phu, &tu_the_muc(&nv, don));
            for x in &o {
                println!("{}", dong(&format!("{ten:8} muc {mt:14}"), x));
                chi_tiet(&nv, x, &dinh, &ma);
            }
        }
    }
}
