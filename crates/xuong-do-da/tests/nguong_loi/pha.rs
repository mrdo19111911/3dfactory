//! (2ii) số đo lệch pháp tuyến 17 tư thế (app + mốc) · (3) phá thử cấy phồng/lõm theo pháp tuyến · tác động lớp (ii) lên mốc.
use super::de_xuat::p_moi;
use super::phap::*;
use super::phap::phap_tuyen;
use super::sv::*;
use std::collections::HashMap;
use std::fmt::Write;
use xuong_do_da::cong::{ban_kinh_vung::{ban_kinh, ti_le_co}, chuan_bi_vung_o, do_mot_o_voi, gan_tu_the, VungDo};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::{la_tam_theo_cha, nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nguong_p_o, nhan_mm, BangP};
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_kieu::kieu::*;

type Tham = HashMap<String, (Vec<Vec3>, Vec<Vec3>)>;

fn la_goc_chi(vrm: &str) -> bool {
    vrm.ends_with("UpperLeg") || vrm.ends_with("UpperArm")
}

fn moi_ten(a: &[String], b: &[String]) -> bool {
    a.iter().any(|x| !b.contains(x))
}

/// Tham chiếu: da LBS thuần (B_LBS) mọi tư thế: (lưới, pháp tuyến).
fn tham_chieu(goc: &Doi) -> Tham {
    let nvk = cat(&goc.nv);
    let (g, phu) = (gan_lbs(&nvk), phu_cua(goc.phu));
    bo_17(&nvk).expect("17").iter().map(|t| {
        let d = gan_tu_the(&nvk, g.as_ref(), &phu, t).expect("gắn").0;
        let n = phap_tuyen(&d, &nvk.tam);
        (t.ten.clone(), (d, n))
    }).collect()
}

/// Nền lớp (ii) của app theo (tư thế, vùng VRM) + bảng đo cho mọi đối tượng.
fn nen_phap(doi: &[Doi], tham: &Tham, wmax: f32, md: &mut String) -> HashMap<(String, String), Phap> {
    let mut nen = HashMap::new();
    let _ = writeln!(md, "\n## Lớp (ii): lệch pháp tuyến da phía thân (mm; tham chiếu = LBS thuần); N = nền APP ×1,05 (+0,1; đếm theo luật N)\n\n| mốc | ô | tập | max\\|d\\| | lún | phồng | #>5mm | N max ≤ | N đếm ≤ | trượt N |\n|---|---|---|---|---|---|---|---|---|---|");
    for d in doi {
        let nvk = cat(&d.nv);
        let (g, phu, s) = (gan_lbs(&nvk), phu_cua(d.phu), ti_le_co(&nvk.dinh));
        for t in &bo_17(&nvk).expect("17") {
            let cac: Vec<_> = t.vung.iter().filter(|v| la_goc_chi(&vrm_ten(&nvk, v.xuong))).collect();
            if cac.is_empty() {
                continue;
            }
            let pose = gan_tu_the(&nvk, g.as_ref(), &phu, t).expect("gắn").0;
            let (rd, rn) = &tham[&t.ten];
            for v in cac {
                let vrm = vrm_ten(&nvk, v.xuong);
                let (than, _) = hai_tap(&nvk, v.xuong, s, wmax);
                let p = do_phap(&than, &pose, rd, rn, s);
                let k = (t.ten.clone(), vrm.clone());
                if d.ma == "APP" {
                    nen.insert(k.clone(), p);
                }
                let (nm, nd) = nguong_n(nen[&k]);
                let truot = p.max_abs > nm || p.dem > nd;
                let _ = writeln!(md, "| {} | {}/{vrm} | {} | {:.2} | {:.2} | {:.2} | {} | {nm:.2} | {nd} | {} |", d.ma, t.ten, than.len(), p.max_abs, p.lun, p.phong, p.dem, if truot { "TRƯỢT" } else { "" });
            }
        }
    }
    nen
}

pub fn vrm_ten(nvk: &NhanVat, x: usize) -> String {
    nvk.khung.vrm_cua(x).map(|t| t.ten().to_string()).unwrap_or_default()
}

pub struct O<'a> {
    nvk: &'a NhanVat,
    ten: String,
    vrm: String,
    vd: VungDo,
    m: Vec<Mat4>,
    tg: Vec<Mat4>,
    base: Vec<Vec3>,
    nb: Vec<Vec3>,
    ref_d: &'a [Vec3],
    ref_n: &'a [Vec3],
    than: Vec<u32>,
    chi: Vec<u32>,
    s: f32,
    p0: Nguong,
    n0: Nguong,
    p1: Nguong,
    base_p: Vec<String>,
    base_n: Vec<String>,
    thr: (f32, u32),
}

#[derive(Clone, Copy, Default)]
pub struct Bat {
    p: bool,
    n: bool,
    i: bool,
    ii: bool,
    loi: f32,
    lom: f32,
    pm: Phap,
}

impl O<'_> {
    fn thu(&self, moi: &[Vec3], trong_than: bool) -> Bat {
        let cs = do_mot_o_voi(self.nvk, &self.vd, &self.m, &self.tg, moi, la_tam_theo_cha(&self.ten, &self.vrm));
        let (kp, kn, k1) = (kiem(&cs, &self.p0), kiem(&cs, &self.n0), kiem(&cs, &self.p1));
        let ll = |l: &[String]| l.iter().filter(|x| *x == "loi" || *x == "lom").cloned().collect::<Vec<_>>();
        let pm = do_phap(&self.than, moi, self.ref_d, self.ref_n, self.s);
        Bat { p: moi_ten(&kp, &self.base_p), n: moi_ten(&kn, &self.base_n), i: moi_ten(&ll(&k1), &[]),
              ii: trong_than && (pm.max_abs > self.thr.0 || pm.dem > self.thr.1), loi: cs.loi_mm, lom: cs.lom_mm, pm }
    }
}

fn dung<'a>(nvk: &'a NhanVat, gan: &dyn GanDa, phu: &[Box<dyn xuong_phu::kieu::XuongPhu>], tham: &'a Tham, nen: &HashMap<(String, String), Phap>, wmax: f32, tt: &str, vrm: &str) -> O<'a> {
    let t = bo_17(nvk).expect("17").into_iter().find(|t| t.ten == tt).expect("tư thế");
    let v = t.vung.iter().find(|v| vrm_ten(nvk, v.xuong) == vrm).expect("vùng").clone();
    let (base, tg, m) = gan_tu_the(nvk, gan, phu, &t).expect("gắn");
    let s = ti_le_co(&nvk.dinh);
    let (ref_d, ref_n) = { let r = &tham[tt]; (&r.0[..], &r.1[..]) };
    let (than, chi) = hai_tap(nvk, v.xuong, s, wmax);
    let vd = chuan_bi_vung_o(nvk, &v, tt);
    let mut o = O { nvk, ten: tt.into(), vrm: vrm.into(), vd, m, tg, nb: phap_tuyen(&base, &nvk.tam), base, ref_d, ref_n, than, chi, s,
        p0: nhan_mm(&nguong_p_o(BangP::Moi, tt, vrm), s), n0: nhan_mm(&nguong_o_voi(BoNen::V6, tt, vrm, CapCong::N), s), p1: nhan_mm(&p_moi(tt, vrm), s),
        base_p: vec![], base_n: vec![], thr: nguong_n(nen[&(tt.to_string(), vrm.to_string())]) };
    let cs = do_mot_o_voi(nvk, &o.vd, &o.m, &o.tg, &o.base, la_tam_theo_cha(tt, vrm));
    (o.base_p, o.base_n) = (kiem(&cs, &o.p0), kiem(&cs, &o.n0));
    o
}

fn cay(o: &O, ma: &[(u32, f32)], mm: f32) -> Vec<Vec3> {
    let mut r = o.base.clone();
    for &(v, w) in ma {
        r[v as usize] += o.nb[v as usize] * (mm / 1000.0 * o.s * w);
    }
    r
}

/// 12 hạt giống rải đều (FPS) trên (thân ∪ chi) cách tâm 0,25–0,9 R; nhãn = tập + hướng trội so với tâm.
fn hat_giong(o: &O) -> Vec<(u32, String)> {
    let c0 = o.nvk.khung.dau(o.vd.vung.xuong);
    let r = ban_kinh(&o.nvk.khung, o.vd.vung.xuong, o.s).0;
    let ben = if c0.x >= 0.0 { 1.0 } else { -1.0 };
    let cand: Vec<u32> = o.than.iter().chain(&o.chi).copied().filter(|&v| { let d = o.nvk.dinh[v as usize].distance(c0); d > 0.25 * r && d < 0.9 * r }).collect();
    let mut ra: Vec<u32> = Vec::new();
    let mut dmin = vec![f32::MAX; cand.len()];
    let mut cur = cand.iter().position(|&v| o.nvk.dinh[v as usize].z == cand.iter().map(|&q| o.nvk.dinh[q as usize].z).fold(f32::MIN, f32::max)).unwrap_or(0);
    while ra.len() < 12 && !cand.is_empty() {
        ra.push(cand[cur]);
        let p = o.nvk.dinh[cand[cur] as usize];
        for (i, &q) in cand.iter().enumerate() {
            dmin[i] = dmin[i].min(o.nvk.dinh[q as usize].distance(p));
        }
        cur = (0..cand.len()).max_by(|&a, &b| dmin[a].total_cmp(&dmin[b])).unwrap();
    }
    ra.into_iter().map(|v| {
        let rel = o.nvk.dinh[v as usize] - c0;
        let hu = [(rel.z, "+z"), (-rel.z, "-z"), (rel.x * ben, "ngoài"), (-rel.x * ben, "trong"), (rel.y, "trên"), (-rel.y, "dưới")];
        let h = hu.iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
        (v, format!("{}-{h}", if o.than.contains(&v) { "thân" } else { "chi" }))
    }).collect()
}

fn mask(n: usize, l: &[u32]) -> Vec<bool> {
    let mut m = vec![false; n];
    l.iter().for_each(|&v| m[v as usize] = true);
    m
}

pub fn chay() -> String {
    let doi = cac_doi(false);
    let mut md = String::new();
    let (tg, ta) = (tham_chieu(&doi[4]), tham_chieu(&doi[0]));
    for (ten, tham, wmax) in [("R1 tham chiếu LBS thuần, tập thân w<0,5", &tg, 0.5f32), ("R3 LBS thuần, tập thân THUẦN w<0,1", &tg, 0.1), ("R2 ảnh chụp nền APP (da app mặc định đã chốt), w<0,5", &ta, 0.5)] {
        let _ = writeln!(md, "\n# ===== {ten} =====");
        md += &mot_bien(&doi, tham, wmax);
    }
    md
}

fn mot_bien(doi: &[Doi], tham: &Tham, wmax: f32) -> String {
    let mut md = String::new();
    let nen = nen_phap(doi, tham, wmax, &mut md);
    let (nvk, phu) = (cat(&doi[0].nv), phu_cua(true));
    let gan = gan_lbs(&nvk);
    let ke_d = ke(nvk.dinh.len(), &nvk.tam);
    let _ = writeln!(md, "\n## Phá thử phồng/lõm theo pháp tuyến (mảng ~150 đỉnh, 12 vị trí/ô, ô trái, app mặc định). Số = bị bắt/tổng; cột: P hiện (bảng mới A), N hiện (nền v6), P+lớp(i), N+lớp(ii) (chỉ vị trí phía thân)\n");
    let mut bung = String::new();
    for (tt, vrm) in [("hang_90", "leftUpperLeg"), ("ngoi_xom", "leftUpperLeg"), ("vai_150", "leftUpperArm")] {
        let o = dung(&nvk, gan.as_ref(), &phu, tham, &nen, wmax, tt, vrm);
        let seeds = hat_giong(&o);
        let _ = writeln!(md, "### {tt}/{vrm} (thân {} đỉnh, chi {} đỉnh; N lớp ii: max ≤ {:.2} mm, đếm ≤ {})\n\n| tập | dấu·mm | P hiện | N hiện | P+(i) | N+(ii) | P+(i) hoặc N+(ii) | ghi |\n|---|---|---|---|---|---|---|---|", o.than.len(), o.chi.len(), o.thr.0, o.thr.1);
        let cho = mask(nvk.dinh.len(), &[o.than.clone(), o.chi.clone()].concat());
        let mut dem: HashMap<(bool, i32), [u32; 6]> = HashMap::new();
        for (sd, _) in &seeds {
            let tr = o.than.contains(sd);
            let ma = mang(&ke_d, &cho, *sd, 150);
            for mm in [5.0f32, 10.0, 25.0] {
                for dau in [1.0f32, -1.0] {
                    let b = o.thu(&cay(&o, &ma, dau * mm), tr);
                    let e = dem.entry((tr, (dau * mm) as i32)).or_default();
                    e[0] += 1;
                    e[1] += b.p as u32;
                    e[2] += b.n as u32;
                    e[3] += b.i as u32;
                    e[4] += b.ii as u32;
                    e[5] += (b.i || b.ii) as u32;
                }
            }
        }
        let mut ks: Vec<_> = dem.keys().copied().collect();
        ks.sort();
        for k in ks {
            let e = dem[&k];
            let _ = writeln!(md, "| {} | {:+} | {}/{} | {}/{} | {}/{} | {} | {}/{} | |", if k.0 { "thân" } else { "chi" }, k.1, e[1], e[0], e[2], e[0], e[3], e[0], if k.0 { format!("{}/{}", e[4], e[0]) } else { "–".into() }, e[5], e[0]);
        }
        md += &format!("\nVị trí: {:?}\n\n", seeds.iter().map(|s| s.1.as_str()).collect::<Vec<_>>());
        bung += &bung_duoi(&o, &ke_d, &mask(nvk.dinh.len(), &o.than));
    }
    md + "\n## Cấy lún/phồng vào mảng da phía thân (bụng dưới / ngực) 500 đỉnh và 30 đỉnh\n\n" + &bung
}

/// Mảng ở phía thân trước (+z, trên tâm với háng): 500/30 đỉnh, lún/phồng 5/10/20/35 mm; in số đo thật.
fn bung_duoi(o: &O, ke_d: &[Vec<u32>], cho: &[bool]) -> String {
    let c0 = o.nvk.khung.dau(o.vd.vung.xuong);
    let r = ban_kinh(&o.nvk.khung, o.vd.vung.xuong, o.s).0;
    let la_chan = o.vrm.ends_with("UpperLeg");
    let sd = *o.than.iter().filter(|&&v| { let d = o.nvk.dinh[v as usize].distance(c0); d > 0.3 * r && d < 0.8 * r })
        .max_by(|&&a, &&b| { let f = |v: u32| { let p = o.nvk.dinh[v as usize] - c0; p.z + if la_chan { p.y } else { 0.0 } }; f(a).total_cmp(&f(b)) }).unwrap();
    let mut s = format!("### {}/{} (hạt giống {sd}, cách tâm {:.0} mm)\n\n| mảng | dấu·mm | lồi/lõm thước cũ | max\\|d\\| | #>5 | P hiện | N hiện | P+(i) | N+(ii) |\n|---|---|---|---|---|---|---|---|---|\n", o.ten, o.vrm, o.nvk.dinh[sd as usize].distance(c0) * 1000.0);
    for n in [500usize, 30] {
        let ma = mang(ke_d, cho, sd, n);
        for dau in [-1.0f32, 1.0] {
            for mm in [5.0f32, 10.0, 20.0, 35.0] {
                let b = o.thu(&cay(o, &ma, dau * mm), true);
                let _ = writeln!(s, "| {} đỉnh | {:+} | {:.1}/{:.1} | {:.1} | {} | {} | {} | {} | {} |", ma.len(), dau * mm, b.loi, b.lom, b.pm.max_abs, b.pm.dem, b.p as u8, b.n as u8, b.i as u8, b.ii as u8);
            }
        }
    }
    s + "\n"
}
