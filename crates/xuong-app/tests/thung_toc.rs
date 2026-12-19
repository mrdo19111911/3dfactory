//! Điều tra "đốm da lộ xuyên tóc ở đỉnh đầu" (18/12, CHỈ ĐO): `cargo test --offline --profile thu -p xuong-app --test thung_toc -- --ignored --nocapture`.
//! Mỗi kiểu một dòng TSV (ghi `THUNG_RA`, mặc định `_log/dot_1812g/thung_dinh/do.tsv`). `THUNG_KIEU` = lọc id (chứa chuỗi, cách dấu phẩy).
//! Phép đo "da hở": từ điểm da đầu (trọng tâm tam giác da ở 40 mm trên đỉnh đầu) bắn tia theo pháp tuyến da ra 30 mm; "thấy da" =
//! không tam giác tóc nào trên tia mà alpha ảnh ≥ 0,5 tại uv chỗ trúng (bộ vẽ không cull, discard alpha < 0,5). Tách nguyên nhân:
//! không giao (H1/H2) / chỉ trúng chỗ trong suốt (H5) / trúng quá sát < 1 mm (H3). Cột `dm_*` = cùng phép đo với tóc thô đặt thẳng lên đầu mẫu (H2).
use std::collections::HashMap;
use xuong_app::ghep::toc_tep;
use xuong_app::ghep::toc_that::{hop_dau, KhoTocThat};
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::{AnhRgba8, TuyChonDung, Vec2, Vec3};
use xuong_toc::nguon_toc::the_tu_nhom;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;
use xuong_toc::can_dau_mau::ma_tran_dau_mau;

const O: f32 = 0.004;

pub struct Toc {
    p: Vec<Vec3>,
    uv: Vec<Vec2>,
    tam: Vec<[u32; 3]>,
    luoi: HashMap<[i32; 3], Vec<u32>>,
}

fn o(p: Vec3) -> [i32; 3] {
    [(p.x / O).floor() as i32, (p.y / O).floor() as i32, (p.z / O).floor() as i32]
}

impl Toc {
    /// Chỉ giữ tam giác có hộp bao chạm vùng y ≥ `y_min` (tiết kiệm).
    pub fn moi(p: Vec<Vec3>, uv: Vec<Vec2>, tam: Vec<[u32; 3]>, y_min: f32) -> Toc {
        let mut luoi: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
        for (i, t) in tam.iter().enumerate() {
            let v = t.map(|k| p[k as usize]);
            let (lo, hi) = (v[0].min(v[1]).min(v[2]), v[0].max(v[1]).max(v[2]));
            if hi.y < y_min || (hi - lo).max_element() > 0.3 {
                continue;
            }
            let (a, b) = (o(lo), o(hi));
            for x in a[0]..=b[0] { for y in a[1]..=b[1] { for z in a[2]..=b[2] { luoi.entry([x, y, z]).or_default().push(i as u32); } } }
        }
        Toc { p, uv, tam, luoi }
    }
    /// Mọi giao điểm (t, tam giác, u, v) của tia `a + t·d`, t ∈ (0, tmax].
    fn tia(&self, a: Vec3, d: Vec3, tmax: f32) -> Vec<(f32, usize, f32, f32)> {
        let mut ung: Vec<u32> = Vec::new();
        let mut t = 0.0;
        while t <= tmax + O {
            if let Some(v) = self.luoi.get(&o(a + d * t)) { ung.extend(v) }
            t += O * 0.5;
        }
        ung.sort_unstable();
        ung.dedup();
        let mut kq = Vec::new();
        for i in ung {
            let [p0, p1, p2] = self.tam[i as usize].map(|k| self.p[k as usize]);
            let (e1, e2) = (p1 - p0, p2 - p0);
            let h = d.cross(e2);
            let det = e1.dot(h);
            if det.abs() < 1e-14 { continue }
            let (s, inv) = (a - p0, 1.0 / det);
            let u = s.dot(h) * inv;
            let q = s.cross(e1);
            let v = d.dot(q) * inv;
            let t = e2.dot(q) * inv;
            if (0.0..=1.0).contains(&u) && v >= 0.0 && u + v <= 1.0 && t > 0.0 && t <= tmax { kq.push((t, i as usize, u, v)) }
        }
        kq
    }
    fn alpha(&self, anh: Option<&AnhRgba8>, i: usize, u: f32, v: f32) -> f32 {
        let (Some(a), true) = (anh, !self.uv.is_empty()) else { return 1.0 };
        let [a0, a1, a2] = self.tam[i].map(|k| self.uv[k as usize]);
        let q = a0 * (1.0 - u - v) + a1 * u + a2 * v;
        let (x, y) = ((q.x.rem_euclid(1.0) * a.rong as f32) as usize % a.rong as usize, (q.y.rem_euclid(1.0) * a.cao as f32) as usize % a.cao as usize);
        a.dl[(y * a.rong as usize + x) * 4 + 3] as f32 / 255.0
    }
}

#[derive(Default, Clone, Copy)]
pub struct Ket { pub n: [usize; 2], pub ho: [usize; 2], pub cam: [usize; 2], duoi: usize, canh: f32, khong_giao: usize, trong: usize, mong: usize, mong_toi: usize }

/// Đo da hở trên da (`dp`, `dt`), tóc `toc`, ảnh `anh`. Vùng: độ sâu dưới đỉnh đầu < 25 mm (đỉnh) / 25–40 mm (trên; sâu hơn dính chân tóc trán).
pub fn do_da_ho(dp: &[Vec3], dt: &[[u32; 3]], y_dinh: f32, toc: &Toc, anh: Option<&AnhRgba8>, buoc: usize) -> Ket {
    let mut k = Ket::default();
    for (j, t) in dt.iter().enumerate() {
        if j % buoc != 0 { continue }
        let [a, b, c] = t.map(|i| dp[i as usize]);
        let (cen, dh) = ((a + b + c) / 3.0, y_dinh - (a.y + b.y + c.y) / 3.0);
        if dh >= 0.04 { continue }
        let mut n = (b - a).cross(c - a).normalize_or_zero();
        if n.y < 0.0 { n = -n }
        if n.y < 0.2 { continue }
        let z = usize::from(dh >= 0.025);
        k.n[z] += 1;
        let hits = toc.tia(cen, n, 0.15);
        // nhìn từ máy ảnh phía trước hơi cao (như ảnh chụp): hướng từ da tới máy
        let cd = Vec3::new(0.0, 0.35, 1.0).normalize();
        let che = toc.tia(cen, cd, 0.15).iter().any(|h| toc.alpha(anh, h.1, h.2, h.3) >= 0.5);
        k.cam[z] += usize::from(!che && n.dot(cd) > 0.0);
        let thay: Vec<f32> = hits.iter().filter(|h| toc.alpha(anh, h.1, h.2, h.3) >= 0.5).map(|h| h.0).collect();
        if let Some(&m) = thay.iter().min_by(|a, b| a.total_cmp(b)) {
            k.mong += usize::from(m < 0.001);
            k.mong_toi += usize::from(m < 0.0003);
        } else {
            k.ho[z] += 1;
            // có tam giác tóc NGAY DƯỚI da (≤ 5 mm) không, và cạnh dài nhất của nó
            if let Some(h) = toc.tia(cen, -n, 0.005).first() {
                k.duoi += 1;
                let [a, b, c] = toc.tam[h.1].map(|i| toc.p[i as usize]);
                k.canh += (a - b).length().max((b - c).length()).max((c - a).length());
            }
            if std::env::var("THUNG_CT").is_ok() { println!("  hở x={:.0} z={:.0} dh={:.0} mm, {} giao, {} trong", cen.x * 1e3, cen.z * 1e3, dh * 1e3, hits.len(), hits.len() - thay.len()) }
            if hits.is_empty() { k.khong_giao += 1 } else { k.trong += 1 }
        }
    }
    k
}

/// Chia mỗi cạnh dài hơn `lmax` (chỉ tam giác có đỉnh y ≥ `y_min`) tại trung điểm, lặp tới khi hết (≤ 6 vòng); uv nội suy.
fn chia_canh(p: &mut Vec<Vec3>, uv: &mut Vec<Vec2>, tam: &mut Vec<[u32; 3]>, lmax: f32, y_min: f32) {
    for _ in 0..6 {
        let mut gua: HashMap<(u32, u32), u32> = HashMap::new();
        let mut moi = Vec::with_capacity(tam.len());
        let mut doi = false;
        for t in tam.iter() {
            if t.iter().all(|&i| p[i as usize].y < y_min) { moi.push(*t); continue }
            let mut da = Vec::new();
            for e in 0..3 {
                let (a, b) = (t[e], t[(e + 1) % 3]);
                da.push(a);
                if (p[a as usize] - p[b as usize]).length() > lmax {
                    let k = (a.min(b), a.max(b));
                    let n = *gua.entry(k).or_insert_with(|| {
                        p.push((p[a as usize] + p[b as usize]) * 0.5);
                        if !uv.is_empty() { uv.push((uv[a as usize] + uv[b as usize]) * 0.5) }
                        doi = true;
                        p.len() as u32 - 1
                    });
                    da.push(n);
                }
            }
            match da.len() {
                3 => moi.push(*t),
                4 => { let (a, b, c, d) = (da[0], da[1], da[2], da[3]); moi.extend([[a, b, c], [a, c, d]]) }
                5 => moi.extend((1..4).map(|k| [da[0], da[k], da[k + 1]])),
                _ => moi.extend([[da[0], da[1], da[5]], [da[1], da[2], da[3]], [da[5], da[3], da[4]], [da[1], da[3], da[5]]]),
            }
        }
        *tam = moi;
        if !doi { break }
    }
}

fn pct(a: usize, b: usize) -> f32 { 100.0 * a as f32 / b.max(1) as f32 }

/// H1: mẫu trong tam giác tóc (trọng tâm + 3 trung điểm cạnh) ở 40 mm trên đỉnh và cách da < 8 mm: % kc < 0 và < 1 mm.
fn h1(toc: &Toc, kc: &KcHop, y_dinh: f32) -> (f32, f32, usize, f32, f32) {
    let (mut n, mut am, mut mong) = (0, 0, 0);
    let (mut dn, mut dm_, mut p10) = (0, 0, Vec::new());
    for p in toc.p.iter().filter(|p| y_dinh - p.y < 0.04 && y_dinh - p.y > -0.1) {
        let d = kc.kc(*p).0;
        if d > 0.008 { continue }
        dn += 1;
        dm_ += usize::from(d < 0.001 - 1e-5);
    }
    for t in &toc.tam {
        let [a, b, c] = t.map(|k| toc.p[k as usize]);
        if y_dinh - (a.y + b.y + c.y) / 3.0 > 0.04 || (a - b).length().max((a - c).length()) > 0.05 { continue }
        for q in [(a + b + c) / 3.0, (a + b) / 2.0, (b + c) / 2.0, (a + c) / 2.0] {
            let d = kc.kc(q).0;
            if d > 0.008 || y_dinh - q.y > 0.04 { continue }
            n += 1;
            p10.push(d);
            am += usize::from(d < 0.0);
            mong += usize::from(d < 0.001 - 1e-5);
        }
    }
    p10.sort_by(f32::total_cmp);
    (pct(am, n), pct(mong, n), n, pct(dm_, dn), p10.get(p10.len() / 10).copied().unwrap_or(f32::NAN) * 1e3)
}

fn tsv(k: &Ket) -> String {
    let ho = k.ho[0] + k.ho[1];
    format!("{:.0}\t{:.1}\t", pct(k.duoi, ho), k.canh * 1e3 / k.duoi.max(1) as f32) + &format!("{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{}\t{:.1}\t{:.1}", pct(k.ho[0], k.n[0]), pct(k.ho[1], k.n[1]), pct(k.khong_giao, k.n[0] + k.n[1]), pct(k.trong, k.n[0] + k.n[1]), pct(k.mong, k.n[0] + k.n[1]), pct(k.mong_toi, k.n[0] + k.n[1]), k.n[0] + k.n[1], pct(k.cam[0], k.n[0]), pct(k.cam[1], k.n[1]))
}

#[test]
#[ignore = "cần Antonia + danh mục tóc thật, chỉ đo"]
fn thung_toc() {
    let goc = xuong_app::ghep::goc_du_an();
    let (b, _) = toc_tep::doc_tep(&toc_tep::duong(&goc).expect("danh mục"));
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()).expect("dựng").nv;
    let hop = hop_dau(&nv).unwrap();
    println!("hộp đầu {:?} – {:?}", hop.0, hop.1);
    let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let y_dinh = nv.dinh.iter().filter(|p| p.y > hop.0.y && p.x.abs() < 0.12).fold(f32::MIN, |a, p| a.max(p.y));
    let (dp, dt): (Vec<Vec3>, Vec<[u32; 3]>) = (nv.dinh.clone(), nv.tam.iter().copied().filter(|t| t.iter().all(|&i| nv.dinh[i as usize].y > y_dinh - 0.08)).collect());
    let dm_luoi = b.toc.iter().find_map(|t| t.dau_mau.clone()).map(|p| the_tu_nhom(&xuong_glb::kieu::doc_tep(&goc.join(p)).unwrap().nhan_vat, |_| true).luoi);
    let dm10 = dm_luoi.as_ref().map(|l| l.dinh.iter().map(|p| *p * 0.1).collect::<Vec<_>>());
    let dm_y = dm10.as_ref().map_or(0.0, |d| d.iter().fold(f32::MIN, |a, p| a.max(p.y)));
    println!("đỉnh đầu nv y = {y_dinh:.4} m, đầu mẫu y = {dm_y:.4} m; da đầu nv {} tam giác", dt.len());
    let mut k = KhoTocThat::moi(goc.clone());
    *k.tep().unwrap().write().unwrap() = b.clone();
    let loc = std::env::var("THUNG_KIEU").ok();
    let cot = "hởDướiDa%\tcạnhDướiMm\tđỉnh%hở\ttrên%hở\tkhôngGiao%\ttrongSuốt%\tmỏng<1mm%\tmỏng<0,3mm%\tnMẫu\tcam_đỉnh%\tcam_trên%";
    let mut ra = format!("id\t{cot}\tH1:kc<0%\tH1:kc<1mm%\tH1:nMẫu\tH1:đỉnh kc<1mm%\tH1:p10 kc mm\t{}\tH1dm:kc<0%\tH1dm:kc<1mm%\tH1dm:đỉnh kc<1mm%\tH1dm:p10 kc mm\tlệchX_dm‰\tlệchX_matran‰\tlệchX_nv‰\n", cot.split('\t').map(|c| format!("dm_{c}")).collect::<Vec<_>>().join("\t"));
    let tuy = |n: &str| std::env::var(n).ok().map(|s| s.parse::<f32>().unwrap());
    let (khe, chia) = (tuy("THUNG_KHE"), tuy("THUNG_CHIA"));
    let dm_m = dm_luoi.as_ref().map(|d| ma_tran_dau_mau(d, hop, &kc).0);
    let ids: Vec<String> = k.danh_muc().into_iter().map(|m| m.id).filter(|i| !i.starts_with("sinh_")).filter(|i| loc.as_ref().is_none_or(|b| b.split(',').any(|x| i.contains(x)))).collect();
    for id in &ids {
        let l = k.dung(id, &nv).expect("dựng");
        let anh = k.anh(id);
        let a = anh.as_ref().map(|a| &a.anh);
        let tp_app = l[0].vi_tri.clone();
        let (mut tp, mut tuv, mut tt) = (l[0].vi_tri.clone(), l[0].uv.clone().unwrap_or_default(), l[0].tam.clone());
        if let (true, Some(t), Some(m)) = (khe.is_some() || chia.is_some(), b.tim(id), dm_m) {
            // đặt lại theo tuỳ chọn: áp ma trận, (chia cạnh dài ở vùng đỉnh đầu), rồi đẩy đỉnh ra ≥ khe mm
            let raw = the_tu_nhom(&xuong_glb::kieu::doc_tep(&goc.join(&t.tep)).unwrap().nhan_vat, |_| true);
            let g = xuong_toc::nguon_toc::ap_ma_tran(&raw.luoi, m);
            (tp, tuv, tt) = (g.dinh, raw.uv.clone(), g.tam);
            if let Some(c) = chia { chia_canh(&mut tp, &mut tuv, &mut tt, c * 1e-3, y_dinh - 0.1) }
            xuong_toc::do_can::day_va_do(&mut tp, &kc, khe.unwrap_or(1.0) * 1e-3);
        }
        let toc = Toc::moi(tp, tuv, tt, y_dinh - 0.1);
        let kq = do_da_ho(&dp, &dt, y_dinh, &toc, a, 1);
        let (h_am, h_mong, h_n, h_dinh, h_p10) = h1(&toc, &kc, y_dinh);
        // lệch ngang = trung bình x của đỉnh tóc / bề rộng ĐẦU tương ứng (‰): đầu mẫu (dm), sau ma trận (trước đẩy), sau đẩy (nv)
        let rong = |p: &[Vec3]| { let (lo, hi) = p.iter().fold((f32::MAX, f32::MIN), |a, q| (a.0.min(q.x), a.1.max(q.x))); (hi - lo).max(1e-6) };
        let lech = |p: &[Vec3], w: f32| 1000.0 * (p.iter().map(|q| q.x).sum::<f32>() / p.len() as f32) / w;
        let mut dong = format!("{id}\t{}\t{:.1}\t{:.1}\t{h_n}\t{h_dinh:.1}\t{h_p10:.2}\t", tsv(&kq), h_am, h_mong);
        match (b.tim(id), dm10.as_ref(), dm_luoi.as_ref()) {
            (Some(t), Some(d10), Some(dml)) => {
                let raw = the_tu_nhom(&xuong_glb::kieu::doc_tep(&goc.join(&t.tep)).unwrap().nhan_vat, |_| true);
                let p10: Vec<Vec3> = raw.luoi.dinh.iter().map(|p| *p * 0.1).collect();
                let tc = Toc::moi(p10.clone(), raw.uv.clone(), raw.luoi.tam.clone(), dm_y - 0.1);
                let dkc = KcHop::moi(d10, &dml.tam, 1e-6);
                let dk = do_da_ho(d10, &dml.tam.iter().copied().filter(|t| t.iter().all(|&i| d10[i as usize].y > dm_y - 0.08)).collect::<Vec<_>>(), dm_y, &tc, a, 1);
                let (ha, hm, _, hd, hp) = h1(&tc, &dkc, dm_y);
                let sau_mt = xuong_toc::nguon_toc::ap_ma_tran(&raw.luoi, dm_m.unwrap()).dinh;
                dong += &format!("{}\t{ha:.1}\t{hm:.1}\t{hd:.1}\t{hp:.2}\t{:.0}\t{:.0}\t{:.0}", tsv(&dk), lech(&p10, rong(d10)), lech(&sau_mt, hop.1.x - hop.0.x), lech(&tp_app, hop.1.x - hop.0.x));
            }
            _ => dong += &"-\t".repeat(17).trim_end_matches('\t'),
        }
        println!("{dong}");
        ra += &(dong + "\n");
    }
    let p = std::env::var("THUNG_RA").unwrap_or_else(|_| goc.join("xuong/_log/dot_1812g/thung_dinh/do.tsv").to_string_lossy().into());
    std::fs::write(p, ra).unwrap();
}
