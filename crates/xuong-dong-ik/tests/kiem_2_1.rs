//! Kiểm ĐỘC LẬP DONG-2.1 (agent kiểm, không phải tác giả mục): `ik_hai_doan`
//! (1) so đủ 1000 ca golden cho d1, d2, giua, mut, cach_dich theo từng `loai`;
//! (2) 10⁴ ca ngẫu nhiên xorshift (không có trong golden) kiểm tính chất hình học;
//! (3) đầu vào suy biến không ra NaN; (4) liên tục khi đích đi qua biên tầm với.

use std::collections::BTreeMap;

use xuong_dong_ik::kieu::*;

fn v3s(v: &xuong_vang::kieu::Vang, k: &str) -> Vec<V3> {
    v.f64(k).unwrap_or_else(|e| panic!("khoá {k}: {e:?}")).chunks(3).map(|c| V3::new(c[0], c[1], c[2])).collect()
}

/// (d1, d2, giữa, mút, thiếu) theo cách tính của bên kiểm.
fn chay(goc: V3, dich: V3, a: f64, b: f64, hg: V3) -> (V3, V3, V3, V3, f64) {
    let (d1, d2, t) = ik_hai_doan(goc, dich, a, b, hg);
    let giua = goc + a * d1;
    (d1, d2, giua, giua + b * d2, t)
}

#[test]
fn kiem_golden_1000_ca_tung_khoa() {
    let v = xuong_vang::nap::nap("dong", "ik_hai_doan").unwrap().expect("thiếu vang/dong/ik_hai_doan.npz");
    assert_eq!(v.truc(), "gltf");
    let (goc, dich, hg) = (v3s(&v, "vao.goc"), v3s(&v, "vao.dich"), v3s(&v, "vao.huong_gap"));
    let (a, b) = (v.f64("vao.dai1").unwrap(), v.f64("vao.dai2").unwrap());
    let ten = v.chuoi("vao.ten_loai").unwrap();
    let loai = v.i64("vao.loai").unwrap();
    let ra: Vec<Vec<V3>> = ["ra.d1", "ra.d2", "ra.giua", "ra.mut"].iter().map(|k| v3s(&v, k)).collect();
    let cach = v.f64("ra.cach_dich").unwrap();
    assert_eq!(goc.len(), 1000);
    // Golden glTF phải đúng bằng C · bản Python: (x, y, z) → (x, z, −y).
    for (kg, kp) in [("ra.d1", "ra.py.d1"), ("ra.d2", "ra.py.d2"), ("vao.dich", "vao.py.dich")] {
        let (g, p) = (v3s(&v, kg), v3s(&v, kp));
        let l = g.iter().zip(&p).map(|(g, p)| (*g - V3::new(p.x, p.z, -p.y)).abs().max_element()).fold(0.0, f64::max);
        assert!(l < 1e-12, "{kg} không bằng C·{kp} (lệch {l:e})");
    }
    // loại → [số ca, lệch d1, d2, giua, mut, cach_dich]
    let mut bang: BTreeMap<String, [f64; 6]> = BTreeMap::new();
    for i in 0..goc.len() {
        let (d1, d2, gi, mu, t) = chay(goc[i], dich[i], a[i], b[i], hg[i]);
        let o = bang.entry(ten[loai[i] as usize].clone()).or_insert([0.0; 6]);
        o[0] += 1.0;
        for (j, (r, g)) in [d1, d2, gi, mu].iter().zip(&ra).enumerate() {
            let l = (*r - g[i]).abs().max_element();
            o[j + 1] = o[j + 1].max(if l.is_nan() { f64::INFINITY } else { l });
        }
        let l = (t - cach[i]).abs();
        o[5] = o[5].max(if l.is_nan() { f64::INFINITY } else { l });
    }
    let mut lon_nhat: f64 = 0.0;
    println!("loại            n    d1        d2        giua      mut       cach_dich");
    for (k, o) in &bang {
        println!("{k:<14} {:>4} {:.2e} {:.2e} {:.2e} {:.2e} {:.2e}", o[0], o[1], o[2], o[3], o[4], o[5]);
        lon_nhat = o[1..].iter().fold(lon_nhat, |m, x| m.max(*x));
    }
    println!("lệch lớn nhất toàn bộ: {lon_nhat:.3e}");
    assert!(lon_nhat < 1e-9, "golden lệch {lon_nhat:e} ≥ 1e-9");
}

struct Xs(u64);
impl Xs {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn k(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.u()
    }
    fn huong(&mut self) -> V3 {
        loop {
            let p = V3::new(self.k(-1.0, 1.0), self.k(-1.0, 1.0), self.k(-1.0, 1.0));
            if p.length() > 0.1 && p.length() <= 1.0 {
                return p.normalize();
            }
        }
    }
}

/// Kiểm tính chất một ca; `tl` = sai số cho phép tuyệt đối của vị trí (m). Trả loại: 0 trong, 1 xa, 2 gần.
fn kiem_mot(goc: V3, dich: V3, a: f64, b: f64, hg: V3, tl: f64) -> usize {
    let (d1, d2, gi, mu, t) = chay(goc, dich, a, b, hg);
    let ten = format!("goc={goc} dich={dich} a={a} b={b} hg={hg}");
    assert!(d1.is_finite() && d2.is_finite() && t.is_finite(), "NaN/vô hạn: {ten}");
    assert!((d1.length() - 1.0).abs() <= 1e-12 && (d2.length() - 1.0).abs() <= 1e-12, "|d| ≠ 1: {ten}");
    let v = dich - goc;
    let kc = v.length();
    let thap = (a - b).abs() + DU * (a + b);
    let cao = (a + b) * (1.0 - DU);
    // Thiếu luôn = khoảng cách thật đầu mút–đích.
    assert!((t - (mu - dich).length()).abs() <= 1e-9, "thiếu ≠ ‖mút − đích‖: {ten}");
    if kc <= 1e-9 {
        return 3;
    }
    let e = v / kc;
    let lop = if kc >= thap && kc <= cao {
        assert!((mu - dich).length() <= 1e-6, "trong tầm: mút cách đích {:e}: {ten}", (mu - dich).length());
        0
    } else {
        // thap > cao chỉ khi một đoạn ≈ 0 (min(a,b) < DU·(a+b)): kẹp vô nghĩa, mút = gốc + (a+b)·e
        // (y Python) nên khoảng thật là |kc − (a+b)| — xem luu_y biên bản.
        let suy_bien = thap > cao;
        let kep = if suy_bien { a + b } else { kc.max(thap).min(cao) };
        assert!((t - (kc - kep).abs()).abs() <= 1e-9 + tl, "thiếu sai {t} vs {}: {ten}", (kc - kep).abs());
        let lech_tia = (mu - goc - e * (mu - goc).dot(e)).length();
        assert!(lech_tia <= 1e-9 + tl && (mu - goc).dot(e) > 0.0, "mút không trên tia gốc→đích ({lech_tia:e}): {ten}");
        if kc > cao && !suy_bien {
            // Kẹp về (a+b)(1 − DU) nên còn gập một góc nhỏ: 1 − cos θ1 ≈ DU·b/a, 1 − cos θ2 ≈ DU·a/b (Python y hệt).
            let (n1, n2) = (1.0 - 1.05 * DU * b / a - 1e-12, 1.0 - 1.05 * DU * a / b - 1e-12);
            assert!(d1.dot(e) >= n1 && d2.dot(e) >= n2, "ngoài tầm không duỗi thẳng: {ten}");
            1
        } else {
            2
        }
    };
    let p = hg - hg.dot(e) * e;
    if p.length() > 1e-6 {
        assert!((gi - goc).dot(p.normalize()) >= -1e-12, "khuỷu ngược phía huong_gap: {ten}");
    }
    lop
}

#[test]
fn kiem_10k_ca_ngau_nhien() {
    let mut r = Xs(0x9E37_79B9_7F4A_7C15);
    let mut dem = [0usize; 4];
    for i in 0..10_000 {
        let goc = V3::new(r.k(-2.0, 2.0), r.k(-0.5, 2.0), r.k(-2.0, 2.0));
        let (a, b) = (r.k(0.05, 1.0), r.k(0.05, 1.0));
        let (thap, cao) = ((a - b).abs() + DU * (a + b), (a + b) * (1.0 - DU));
        let kc = match i % 5 {
            0 | 1 => r.k(thap, cao),
            2 => r.k(cao, 3.0 * (a + b)),
            3 => r.k(0.0, thap),
            _ => [cao, thap, cao * (1.0 + 1e-12), thap * (1.0 - 1e-12), cao - 1e-9][i / 5 % 5],
        };
        let hg = if i % 7 == 0 { V3::ZERO } else { r.huong() * r.k(0.01, 3.0) };
        dem[kiem_mot(goc, goc + r.huong() * kc, a, b, hg, 0.0)] += 1;
    }
    println!("ngẫu nhiên: trong {} xa {} gần {} trùng {}", dem[0], dem[1], dem[2], dem[3]);
    assert!(dem[0] > 3000 && dem[1] > 1500 && dem[2] > 1500);
}

#[test]
fn kiem_suy_bien_khong_nan() {
    let g = V3::new(0.1, 0.9, 0.05);
    let mut ca: Vec<(V3, V3, f64, f64, V3, f64)> = vec![
        (g, g, 0.42, 0.40, V3::Z, 0.0),                       // đích trùng gốc
        (g, g, 0.40, 0.40, V3::Z, 0.0),                       // trùng gốc, hai đoạn bằng nhau
        (g, g + V3::new(0.0, -0.5, 0.0), 0.0, 0.4, V3::Z, 0.0), // dai1 = 0
        (g, g + V3::new(0.0, -0.5, 0.0), 0.4, 0.0, V3::Z, 0.0), // dai2 = 0
        (g, g + V3::new(0.0, -0.1, 0.0), 0.0, 0.4, V3::Z, 0.0),
        (g, g + V3::new(0.0, -0.6, 0.0), 0.42, 0.40, V3::ZERO, 0.0), // huong_gap = 0
        (g, g + V3::new(0.0, -0.6, 0.0), 0.42, 0.40, V3::NEG_Y * 2.0, 0.0), // song song trục
        (g, g + V3::new(0.6, 0.0, 0.0), 0.42, 0.40, V3::X, 0.0), // song song, |e.x| ≥ 0,9
        (g, g + V3::new(0.0, -0.6, 0.0), 0.42, 0.40, V3::new(0.0, -1.0, 1e-12), 0.0),
        (g, g + V3::new(0.0, -1e-10, 0.0), 0.42, 0.40, V3::Z, 0.0), // sát gốc dưới 1e-9
    ];
    let lon = V3::new(1e6, -1e6, 1e6);
    ca.push((lon, lon + V3::new(0.0, -0.6, 0.1), 0.42, 0.40, V3::Z, 2e-9));
    ca.push((lon, -lon, 0.42, 0.40, V3::Z, 2e-9));
    ca.push((V3::ZERO, lon, 1e6, 1e6, V3::Z, 2e-9));
    ca.push((lon, lon + V3::new(3e5, -1e6, 0.0), 6e5, 7e5, V3::X, 1e-9));
    let nho = V3::splat(1e-9);
    ca.push((nho, nho * 2.0, 0.42, 0.40, V3::Z, 0.0));
    ca.push((nho, V3::new(1e-9, -1e-9, 3e-9), 1e-9, 1.5e-9, V3::Z, 0.0));
    ca.push((V3::ZERO, V3::new(0.0, -2e-9, 0.0), 1e-9, 1.5e-9, V3::new(0.0, 0.0, 1e-9), 0.0));
    for (goc, dich, a, b, hg, tl) in ca {
        kiem_mot(goc, dich, a, b, hg, tl);
    }
    // Cả hai đoạn = 0: kc kẹp về 0 → a = 0/0. Python cũng NaN (ngoài tiêu chuẩn) — chỉ ghi nhận.
    let (d1, _, _) = ik_hai_doan(g, g + V3::Y, 0.0, 0.0, V3::Z);
    println!("dai1 = dai2 = 0 → d1 = {d1} (Python cũng chia 0/0)");
}

#[test]
fn kiem_lien_tuc_qua_bien_tam() {
    let (g, a, b) = (V3::new(0.0, 1.0, 0.0), 0.42, 0.40);
    let (thap, cao) = ((a - b) + DU * (a + b), (a + b) * (1.0 - DU));
    let mut r = Xs(12345);
    for k in 0..40 {
        let e = r.huong();
        let hg = if k % 4 == 0 { e } else { r.huong() };
        for bien in [cao, thap] {
            let mut truoc: Option<(V3, V3, f64)> = None;
            for s in -200..=200 {
                let kc = bien + s as f64 * 1e-7;
                let ra = ik_hai_doan(g, g + e * kc, a, b, hg);
                if let Some(p) = truoc {
                    let doi = (ra.0 - p.0).length().max((ra.1 - p.1).length()).max((ra.2 - p.2).abs());
                    assert!(doi <= 1e-3, "nhảy {doi:e} tại kc={kc} (biên {bien})");
                }
                truoc = Some(ra);
            }
        }
    }
}
