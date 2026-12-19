//! Funnel × Close × jawOpen qua `BoTron` (vùng hàm thật + vùng môi, CÓ RĂNG, lưới nghỉ đã gỡ cài — `do_moi::ca`),
//! mouthClose theo ARKit (đổi biến `tron_doi`). Mẫu NGẪU NHIÊN 320 điểm như kiểm đợt 18 (1/4 jaw = 0, 1/4 jaw < 0,1,
//! 1/3 có Press, 1/5 có Funnel), so ba nghĩa: MỚI (đổi biến) / CŨ (C thô) / KHÔNG Close. Chấm: cặp cắt THÊM (không
//! có ở lưới nghỉ và ở dáng chỉ jawOpen), có nhãn ∪ không nhãn (`do_cat`), sâu > 0,1 mm. In dòng `DO …`.
//!
//! `cargo test -p xuong-mat-vung --release --test funnel_close_that -- --nocapture --test-threads 1`.

mod do_cat;
#[allow(dead_code)]
mod do_moi;
mod nap_moi;

use do_cat::{Cap, DoCat};
use do_moi::ca::{dung, Ca};
use std::collections::HashMap;
use xuong_kieu::kieu::Vec3;
use xuong_mat::kieu::NutArkit::{self, *};
use xuong_mat::kieu::{RaVung, VungMat};
use xuong_mat::tron_bo::BoTron;
use xuong_mat::tron_doi::{doi_bien_mac_dinh, ti_so_khep, J0_CLOSE};
use xuong_mat_vung::ham::VungHam;
use xuong_mat_vung::moi::VungMoi;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 40) as f32) / (1u64 << 24) as f32
    }
}

fn dang(bt: &mut BoTron, n: usize, ws: &[(NutArkit, f32)]) -> Vec<Vec3> {
    let mut w = [0.0f32; 52];
    ws.iter().for_each(|(k, v)| w[k.chi_so()] += *v);
    let mut out = vec![Vec3::ZERO; n];
    bt.chay(&w, &mut out).expect("chạy BoTron");
    out
}

fn cat_het(dc: &DoCat, p: &[Vec3]) -> HashMap<Cap, f32> {
    let mut m = dc.cat(p);
    m.extend(dc.tu_cat(p));
    m
}

/// Sâu nhất (m) của cặp cắt THÊM (không có ở `nghi`, không có ở `base`).
fn them(dc: &DoCat, nghi: &HashMap<Cap, f32>, base: &HashMap<Cap, f32>, p: &[Vec3]) -> f32 {
    cat_het(dc, p).into_iter().filter(|(k, _)| !nghi.contains_key(k) && !base.contains_key(k)).fold(0.0, |a, (_, d)| a.max(d))
}

/// Mẫu thứ k (dùng chung bộ sinh `r`): trọng số + có Funnel không.
fn mau(k: usize, r: &mut Rng) -> (Vec<(NutArkit, f32)>, bool) {
    let j = match k % 4 {
        0 => 0.0,
        1 => r.next() * 0.1,
        _ => r.next(),
    };
    let c = r.next();
    let mut w = vec![(JawOpen, j), (MouthClose, c)];
    if k % 3 == 0 {
        let pw = 0.3 + 0.7 * r.next();
        w.push((MouthPressLeft, pw));
        w.push((MouthPressRight, pw));
    }
    let f = k % 5 == 0;
    if f {
        w.push((MouthFunnel, r.next()));
    }
    (w, f)
}

#[derive(Default)]
struct Dem {
    n: usize,
    nf: usize,
    sau: f32,
}

impl Dem {
    fn cong(&mut self, d: f32, f: bool) {
        if d > 1e-4 {
            self.n += 1;
            self.nf += usize::from(f);
        }
        self.sau = self.sau.max(d);
    }
    fn dong(&self) -> String {
        format!("{} ca (Funnel {}), sâu {:.3} mm", self.n, self.nf, self.sau * 1e3)
    }
}

fn bo(ca: &Ca) -> Option<(DoCat, HashMap<Cap, f32>)> {
    let dc = DoCat::moi(ca.nen(), &ca.tam_da, ca.h.khoe, [ca.h.giua_tren, ca.h.giua_duoi]);
    let nghi = cat_het(&dc, ca.nen());
    Some((dc, nghi))
}

/// Ngẫu nhiên 320 điểm: số ca môi–môi THÊM > 0,1 mm theo ba nghĩa. MỚI không được tệ hơn CŨ (số ca, sâu nhất).
#[test]
fn ngau_nhien_ba_nghia() {
    let Some(ca) = dung(1.0, Vec3::ZERO) else { return };
    let Some((dc, nghi)) = bo(&ca) else { return };
    let vung: [&dyn VungMat; 2] = [&VungHam, &VungMoi];
    let ras: [RaVung; 2] = [ca.ra_ham.clone(), ca.ra.clone()];
    let mut bt = BoTron::moi(&vung, &ras, ca.nen()).expect("BoTron");
    let n = ca.nen().len();
    let mut r = Rng(0xA0761D6478BD642F);
    let (mut moi, mut cu, mut kc) = (Dem::default(), Dem::default(), Dem::default());
    for k in 0..320 {
        let (w, f) = mau(k, &mut r);
        let j = w[0].1;
        let base = cat_het(&dc, &dang(&mut bt, n, &[(JawOpen, j)]));
        bt.dat_doi_bien(doi_bien_mac_dinh());
        let d1 = them(&dc, &nghi, &base, &dang(&mut bt, n, &w));
        bt.dat_doi_bien(&[]);
        let d2 = them(&dc, &nghi, &base, &dang(&mut bt, n, &w));
        let wk: Vec<_> = w.iter().copied().filter(|x| x.0 != MouthClose).collect();
        let d3 = them(&dc, &nghi, &base, &dang(&mut bt, n, &wk));
        if d1 > 1e-4 {
            println!("  MỚI hỏng k{k}: sâu {:.3} (cũ {:.3}, không Close {:.3}) chd {:.3} {:?}", d1 * 1e3, d2 * 1e3, d3 * 1e3, ti_so_khep(w[1].1, j, J0_CLOSE), w.iter().map(|x| (x.0.ten(), x.1)).collect::<Vec<_>>());
        }
        moi.cong(d1, f);
        cu.cong(d2, f);
        kc.cong(d3, f);
    }
    println!("DO ngau_320: MỚI {} | CŨ {} | KHÔNG Close {}", moi.dong(), cu.dong(), kc.dong());
    assert!(moi.n <= cu.n && moi.sau <= cu.sau + 1e-5, "nghĩa mới tệ hơn nghĩa cũ");
    // Close (khép) không được làm môi xuyên THÊM so với cùng dáng bỏ Close (Funnel/Press × Close bớt phần khép trùng).
    assert!(moi.n <= kc.n && moi.sau <= kc.sau + 1e-5, "Close làm xuyên thêm so với không Close");
    // Hợp phần khép Press/Funnel/Close (`moi_khep_hop`): không còn ca nào.
    assert_eq!(moi.n + kc.n, 0, "ngẫu nhiên: môi–môi THÊM > 0,1 mm");
}

/// Lưới Funnel × Close × jaw (nghĩa mới): số ô hỏng, sâu nhất — chẩn đoán cặp Funnel + Close.
#[test]
fn luoi_funnel_close() {
    let Some(ca) = dung(1.0, Vec3::ZERO) else { return };
    let Some((dc, nghi)) = bo(&ca) else { return };
    let vung: [&dyn VungMat; 2] = [&VungHam, &VungMoi];
    let ras: [RaVung; 2] = [ca.ra_ham.clone(), ca.ra.clone()];
    let mut bt = BoTron::moi(&vung, &ras, ca.nen()).expect("BoTron");
    let n = ca.nen().len();
    let (mut hong, mut sau, mut tong) = (0usize, 0.0f32, 0usize);
    for j in [0.0f32, 0.01, 0.03, 0.06, 0.1, 0.2, 0.35, 0.5, 0.75, 1.0] {
        let base = cat_het(&dc, &dang(&mut bt, n, &[(JawOpen, j)]));
        let mut s = format!("jaw {j:.2}:");
        for f in [0.25f32, 0.5, 1.0] {
            for c in [0.1f32, 0.3, 0.6, 1.0] {
                let d = them(&dc, &nghi, &base, &dang(&mut bt, n, &[(JawOpen, j), (MouthClose, c), (MouthFunnel, f)]));
                tong += 1;
                hong += usize::from(d > 1e-4);
                sau = sau.max(d);
                s += &format!(" F{f}C{c}:{:.2}", d * 1e3);
            }
        }
        println!("  {s}");
    }
    println!("DO luoi_funnel_close: {hong}/{tong} ô hỏng, sâu nhất {:.3} mm", sau * 1e3);
    assert_eq!(hong, 0, "Funnel × Close × jaw xuyên THÊM > 0,1 mm");
}

/// Lưới Press (hai bên / một bên) × Funnel × jaw × Close {0; 1} (nghĩa mới): hợp phần khép không khép hai lần.
#[test]
fn luoi_press_funnel() {
    let Some(ca) = dung(1.0, Vec3::ZERO) else { return };
    let Some((dc, nghi)) = bo(&ca) else { return };
    let vung: [&dyn VungMat; 2] = [&VungHam, &VungMoi];
    let ras: [RaVung; 2] = [ca.ra_ham.clone(), ca.ra.clone()];
    let mut bt = BoTron::moi(&vung, &ras, ca.nen()).expect("BoTron");
    let n = ca.nen().len();
    let (mut hong, mut sau, mut tong) = (0usize, 0.0f32, 0usize);
    for j in [0.0f32, 0.02, 0.06, 0.2, 0.5, 1.0] {
        let base = cat_het(&dc, &dang(&mut bt, n, &[(JawOpen, j)]));
        let mut s = format!("jaw {j:.2}:");
        for c in [0.0f32, 1.0] {
            for (ten, pl, pr) in [("LR", 1.0f32, 1.0f32), ("L", 1.0, 0.0), ("R", 0.0, 1.0), ("LR.5", 0.5, 0.5)] {
                for f in [0.5f32, 1.0] {
                    let ws = [(JawOpen, j), (MouthClose, c), (MouthPressLeft, pl), (MouthPressRight, pr), (MouthFunnel, f)];
                    let d = them(&dc, &nghi, &base, &dang(&mut bt, n, &ws));
                    tong += 1;
                    hong += usize::from(d > 1e-4);
                    sau = sau.max(d);
                    s += &format!(" C{c}P{ten}F{f}:{:.2}", d * 1e3);
                }
            }
        }
        println!("  {s}");
    }
    println!("DO luoi_press_funnel: {hong}/{tong} ô hỏng, sâu nhất {:.3} mm", sau * 1e3);
    assert_eq!(hong, 0, "Press × Funnel (× Close) xuyên THÊM > 0,1 mm");
}
