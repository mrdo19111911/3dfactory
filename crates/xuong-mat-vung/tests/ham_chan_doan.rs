//! CHẨN ĐOÁN (không chấm) xuyên răng/lưỡi của vùng hàm: chỉ tam giác trong miệng (răng trên/dưới, lưỡi, nối),
//! khối theo hàm (răng dưới + lưỡi) dời CỨNG theo biến đổi tự dựng; in vị trí cặp sâu và độ hạ hàm tối thiểu để
//! hết cặp mới > 0,1 mm. Chạy: `cargo test -p xuong-mat-vung --release --test ham_chan_doan -- --nocapture --ignored`.

#[allow(dead_code)]
mod do_vung;
#[allow(dead_code)]
mod nap_ham;
#[path = "nap_moi/mod.rs"]
mod nap_moi;

use std::collections::HashSet;
use xuong_kieu::kieu::Vec3;
use xuong_mat::kieu::{Muc, Quat, VaoVung};
use xuong_mat_vung::ham::dung_hinh_ham;
use xuong_mat_vung::ham_kieu::ThamSoHam;

const LOAI: [&str; 5] = ["?", "dưới", "trên", "lưỡi", "nối"];

struct Ca {
    nen: Vec<Vec3>,
    tam: Vec<[u32; 3]>,
    loai: Vec<u8>,
    theo: Vec<bool>,
    nghi: HashSet<(usize, usize)>,
    bl: Vec3,
    lc: [Vec3; 2],
}

impl Ca {
    /// Cặp mới sâu > 0,1 mm khi khối theo hàm biến đổi bằng `f`: (số, sâu max mm, danh sách (a, b, sâu)).
    fn cap(&self, f: &dyn Fn(Vec3) -> Vec3) -> (usize, f32, Vec<(usize, usize, f32)>) {
        let bien: Vec<Vec3> = self.nen.iter().zip(&self.theo).map(|(p, &t)| if t { f(*p) } else { *p }).collect();
        let moi = do_vung::cap_cat(&bien, &self.tam, &self.theo);
        let mut ds: Vec<(usize, usize, f32)> = moi.difference(&self.nghi).map(|&(a, b)| (a, b, do_vung::do_sau(&bien, self.tam[a], self.tam[b]) * 1e3)).filter(|x| x.2 > 0.1).collect();
        ds.sort_by(|a, b| b.2.total_cmp(&a.2));
        (ds.len(), ds.first().map_or(0.0, |x| x.2), ds)
    }
    fn tam_giac(&self, k: usize) -> Vec3 {
        self.tam[k].iter().map(|&i| self.nen[i as usize]).sum::<Vec3>() / 3.0 * 1e3
    }
    fn in_cap(&self, ten: &str, f: &dyn Fn(Vec3) -> Vec3) {
        let (n, s, ds) = self.cap(f);
        let mut dem = std::collections::BTreeMap::<String, usize>::new();
        for &(a, b, _) in &ds {
            let (x, y) = (self.loai[a].min(self.loai[b]), self.loai[a].max(self.loai[b]));
            *dem.entry(format!("{}–{}", LOAI[x as usize], LOAI[y as usize])).or_default() += 1;
        }
        println!("{ten}: {n} cặp, sâu {s:.3} mm; {dem:?}");
        for &(a, b, d) in ds.iter().take(4) {
            println!("    {:.3} mm: {} {:.1?} × {} {:.1?} (nghỉ, mm)", d, LOAI[self.loai[a] as usize], self.tam_giac(a), LOAI[self.loai[b] as usize], self.tam_giac(b));
        }
    }
    /// Độ hạ tối thiểu (m, chia đôi) để hết cặp mới > 0,1 mm với biến đổi `f` rồi hạ −y.
    fn ha_toi_thieu(&self, f: &dyn Fn(Vec3) -> Vec3, chi_rang: bool) -> f32 {
        let ok = |h: f32| self.cap(&|p| f(p) - Vec3::Y * h).2.iter().all(|c| chi_rang && (self.loai[c.0] > 2 || self.loai[c.1] > 2));
        if ok(0.0) {
            return 0.0;
        }
        let (mut a, mut b) = (0.0f32, 0.012f32);
        if !ok(b) {
            return f32::INFINITY;
        }
        for _ in 0..12 {
            let m = 0.5 * (a + b);
            if ok(m) { b = m } else { a = m }
        }
        b
    }
}

fn chuan_bi() -> Option<(Ca, f32)> {
    let dl = nap_ham::nap()?;
    let nen = dl.du.nv.dinh.clone();
    let vao = VaoVung { luoi: &dl.du.nv, nen_goc: &nen, l3: &[], nhom: &dl.du.nhom, khop: &dl.du.khop, muc: Muc::Phim };
    let h = dung_hinh_ham(&vao, &ThamSoHam::default()).expect("hình hàm");
    let mut manh = vec![0u8; nen.len()];
    for (k, ds) in [(1u8, &dl.duoi), (2, &dl.tren), (3, &dl.luoi)] {
        ds.iter().for_each(|&i| manh[i as usize] = k);
    }
    let tam: Vec<[u32; 3]> = dl.du.nv.tam[dl.so_da..].to_vec();
    let loai = tam.iter().map(|t| if t.iter().all(|&i| manh[i as usize] == manh[t[0] as usize]) { manh[t[0] as usize] } else { 4 }).collect();
    let theo = manh.iter().map(|&m| m == 1 || m == 3).collect();
    let nghi = do_vung::cap_cat(&nen, &tam, &vec![true; nen.len()]);
    println!("tam giác trong miệng {}, cặp nghỉ {}", tam.len(), nghi.len());
    Some((Ca { nen, tam, loai, theo, nghi, bl: h.ban_le, lc: h.loi_cau }, h.goc_mo))
}

#[test]
#[ignore = "chẩn đoán in số, không chấm; chạy tay bằng --release --test ham_chan_doan -- --ignored"]
fn chan_doan_ham() {
    let Some((ca, goc)) = chuan_bi() else { return };
    let bl = ca.bl;
    let quay = |q: Quat| move |p: Vec3| bl + q * (p - bl);
    for w in [0.1f32, 0.25, 0.5, 1.0] {
        ca.in_cap(&format!("jawOpen {w}"), &quay(Quat::from_rotation_x(goc * w)));
    }
    for w in [0.25f32, 1.0] {
        ca.in_cap(&format!("jawForward {w}"), &|p| p + Vec3::Z * 0.006 * w);
        ca.in_cap(&format!("jawLeft {w}"), &quay(Quat::from_rotation_y(7f32.to_radians() * w)));
    }
    // jawOpen: dời thêm (dy, dz) nhỏ nhất (lưới 0,5 mm trong ±4 mm) làm hết cặp mới; tâm quay tương đương lệch bao nhiêu.
    for w in [0.25f32, 0.5, 1.0] {
        let q = Quat::from_rotation_x(goc * w);
        let mut tot: Option<(f32, f32, f32)> = None;
        let mut it_nhat = (usize::MAX, 0.0f32, 0.0f32);
        for a in -8..=8 {
            for b in -8..=8 {
                let (dy, dz) = (a as f32 * 5e-4, b as f32 * 5e-4);
                let n = ca.cap(&|p| bl + q * (p - bl) + Vec3::new(0.0, dy, dz)).0;
                if n < it_nhat.0 {
                    it_nhat = (n, dy, dz);
                }
                if n == 0 && tot.is_none_or(|t| dy.hypot(dz) < t.0) {
                    tot = Some((dy.hypot(dz), dy, dz));
                }
            }
        }
        let doi_tam = |t: f32| t / (2.0 * (0.5 * goc * w).sin()) * 1e3;
        match tot {
            Some((r, dy, dz)) => println!("jawOpen {w}: dời thêm nhỏ nhất ({:.1}, {:.1}) mm → tâm quay dời ~{:.1} mm", dy * 1e3, dz * 1e3, doi_tam(r)),
            None => println!("jawOpen {w}: không dời (±4 mm) nào hết cặp; ít nhất {} cặp ở ({:.1}, {:.1}) mm", it_nhat.0, it_nhat.1 * 1e3, it_nhat.2 * 1e3),
        }
    }
    for w in [0.1f32, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0] {
        for chi in [false, true] {
            let hf = ca.ha_toi_thieu(&|p| p + Vec3::Z * 0.006 * w, chi);
            let hl = ca.ha_toi_thieu(&quay(Quat::from_rotation_y(7f32.to_radians() * w)), chi);
            let hr = ca.ha_toi_thieu(&quay(Quat::from_rotation_y(-7f32.to_radians() * w)), chi);
            println!("w {w:.1}{}: hạ tối thiểu Forward {:.2} mm (tỉ {:.2}), Left {:.2}, Right {:.2} mm", if chi { " CHỈ răng–răng" } else { "" }, hf * 1e3, hf / (0.006 * w), hl * 1e3, hr * 1e3);
        }
    }
}

/// Núm trượt L/R: quỹ đạo thử (tâm xoay, dời ngang thêm, hạ, dời trước) → cặp mới KHÔNG tính lưỡi, theo loại.
#[test]
#[ignore = "chẩn đoán in số, không chấm; chạy tay bằng --release --test ham_chan_doan -- --ignored"]
fn chan_doan_truot() {
    let Some((ca, _)) = chuan_bi() else { return };
    let rang_cua = (0..ca.nen.len()).filter(|&i| ca.theo[i]).max_by(|&a, &b| ca.nen[a].z.total_cmp(&ca.nen[b].z)).unwrap_or(0);
    for (ten, tam) in [("giữa", ca.bl), ("lồi cầu 0", ca.lc[0]), ("lồi cầu 1", ca.lc[1])] {
        for h in [4.8f32, 6.0, 8.0] {
            for sx in [0.0f32, 1.5, 3.0] {
                for sz in [-2.0f32, 0.0, 2.0] {
                    let mut dong = String::new();
                    for w in [0.75f32, 1.0] {
                        let q = Quat::from_rotation_y(7f32.to_radians() * w);
                        let ha = (w / 0.04).min(1.0);
                        let f = |p: Vec3| tam + q * (p - tam) + Vec3::new(sx * w, -h * ha, sz * w) * 1e-3;
                        let (_, _, ds) = ca.cap(&f);
                        let mut dem = std::collections::BTreeMap::<String, usize>::new();
                        let mut sau = 0.0f32;
                        for &(a, b, d) in ds.iter().filter(|c| ca.loai[c.0] != 3 && ca.loai[c.1] != 3) {
                            let (x, y) = (ca.loai[a].min(ca.loai[b]), ca.loai[a].max(ca.loai[b]));
                            *dem.entry(format!("{}–{}", LOAI[x as usize], LOAI[y as usize])).or_default() += 1;
                            sau = sau.max(d);
                        }
                        let dx = (f(ca.nen[rang_cua]) - ca.nen[rang_cua]).x * 1e3;
                        dong += &format!(" | w {w}: {dem:?} sâu {sau:.2} dx {dx:.2} tỉ {:.3}", h / dx.abs());
                    }
                    println!("{ten} hạ {h} ngang {sx} trước {sz}{dong}");
                }
            }
        }
    }
}
/// jawLeft = 1, cả lưới (VungHam): cặp da–răng trên mới > 0,1 mm: vị trí, trọng số hàm các đỉnh da, khoảng cách tới răng trên/dưới.
#[test]
#[ignore = "chẩn đoán in số, không chấm; chạy tay bằng --release --test ham_chan_doan -- --ignored"]
fn chan_doan_da_tren() {
    use xuong_mat::tron::tron;
    use xuong_mat_vung::ham::{dung_ham, VungHam};
    let Some(dl) = nap_ham::nap() else { return };
    let nen = dl.du.nv.dinh.clone();
    let vao = VaoVung { luoi: &dl.du.nv, nen_goc: &nen, l3: &[], nhom: &dl.du.nhom, khop: &dl.du.khop, muc: Muc::Phim };
    let (ra, h) = dung_ham(&vao, &ThamSoHam::default()).expect("hàm");
    let tam = &dl.du.nv.tam;
    let nghi = do_vung::cap_cat(&nen, tam, &vec![true; nen.len()]);
    let mut la_tren = vec![false; nen.len()];
    dl.tren.iter().for_each(|&i| la_tren[i as usize] = true);
    for nut in [xuong_mat::kieu::NutArkit::JawLeft, xuong_mat::kieu::NutArkit::JawRight] {
        let mut w = [0.0f32; 52];
        w[nut.chi_so()] = 1.0;
        let mut b = vec![Vec3::ZERO; nen.len()];
        tron(&[&VungHam], std::slice::from_ref(&ra), &w, &nen, &mut b);
        let dong: Vec<bool> = b.iter().zip(&nen).map(|(a, c)| a.distance(*c) > 1e-7).collect();
        for &(x, y) in do_vung::cap_cat(&b, tam, &dong).difference(&nghi) {
            let (da, rg) = if x < dl.so_da { (x, y) } else { (y, x) };
            if !(da < dl.so_da && rg >= dl.so_da && tam[rg].iter().all(|&i| la_tren[i as usize])) {
                continue;
            }
            let s = do_vung::do_sau(&b, tam[x], tam[y]) * 1e3;
            if s <= 0.1 {
                continue;
            }
            let c = tam[da].iter().map(|&i| nen[i as usize]).sum::<Vec3>() / 3.0;
            let gan = |ds: &[u32]| ds.iter().map(|&j| nen[j as usize].distance(c)).fold(f32::MAX, f32::min) * 1e3;
            println!("{nut:?} da–trên sâu {s:.3}: da {:.1?} mm, w {:?}, cách răng trên {:.2} dưới {:.2} mm", c * 1e3, tam[da].map(|i| h.w[i as usize]), gan(&dl.tren), gan(&dl.duoi));
        }
    }
}