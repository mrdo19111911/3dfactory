//! Kiểm độc lập DA-1.1 (agent kiểm, không phải tác giả). Tự dựng ống, da CSR, khung; tự tính biến đổi cứng
//! bằng f64 (Rodrigues tự viết, không dùng `gia::dap_so`), gọi `tao(CachGan::Lbs)` → `chuan_bi` → `gan`.
//! Chạy: `cargo test -p xuong-da --test kiem_da_1_1 -- --nocapture` để xem số lệch.

use xuong_da::gia;
use xuong_da::kieu::*;
use xuong_kieu::kieu::{LopXuong, Xuong};

type M3 = [[f64; 3]; 3];

/// Ma trận xoay quanh trục (chuẩn hoá) góc `g` (rad), công thức Rodrigues, f64.
fn xoay(truc: [f64; 3], g: f64) -> M3 {
    let n = (truc[0] * truc[0] + truc[1] * truc[1] + truc[2] * truc[2]).sqrt();
    let (x, y, z) = (truc[0] / n, truc[1] / n, truc[2] / n);
    let (c, s, t) = (g.cos(), g.sin(), 1.0 - g.cos());
    [
        [t * x * x + c, t * x * y - s * z, t * x * z + s * y],
        [t * x * y + s * z, t * y * y + c, t * y * z - s * x],
        [t * x * z - s * y, t * y * z + s * x, t * z * z + c],
    ]
}

fn nhan(a: &M3, b: &M3) -> M3 {
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    r
}

fn chuyen_vi(a: &M3) -> M3 {
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = a[j][i];
        }
    }
    r
}

fn ap(a: &M3, p: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| a[i][0] * p[0] + a[i][1] * p[1] + a[i][2] * p[2])
}

/// Biến đổi cứng f64: p ↦ R·p + t.
#[derive(Clone, Copy)]
struct Cung {
    r: M3,
    t: [f64; 3],
}

impl Cung {
    fn ap(&self, p: [f64; 3]) -> [f64; 3] {
        let q = ap(&self.r, p);
        [q[0] + self.t[0], q[1] + self.t[1], q[2] + self.t[2]]
    }
    /// Ma trận glam f32 (cột chính) từ f64.
    fn mat4(&self) -> Mat4 {
        let r = &self.r;
        Mat4::from_cols_array(&[
            r[0][0] as f32, r[1][0] as f32, r[2][0] as f32, 0.0,
            r[0][1] as f32, r[1][1] as f32, r[2][1] as f32, 0.0,
            r[0][2] as f32, r[1][2] as f32, r[2][2] as f32, 0.0,
            self.t[0] as f32, self.t[1] as f32, self.t[2] as f32, 1.0,
        ])
    }
    /// Ma trận da M = W_mới · nghi⁻¹ (f64).
    fn da(moi: &Cung, nghi: &Cung) -> Cung {
        let rt = chuyen_vi(&nghi.r);
        let r = nhan(&moi.r, &rt);
        let q = ap(&r, nghi.t);
        Cung { r, t: [moi.t[0] - q[0], moi.t[1] - q[1], moi.t[2] - q[2]] }
    }
}

/// Số giả ngẫu nhiên tất định trong [0, 1).
struct Lcg(u64);
impl Lcg {
    fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(2862933555777941757).wrapping_add(3037000493);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn cung(&mut self, goc_max: f64, doi_max: f64) -> Cung {
        let truc = [self.f() - 0.5, self.f() - 0.5, self.f() - 0.5 + 1e-3];
        let g = (self.f() * 2.0 - 1.0) * goc_max;
        let t = [0, 1, 2].map(|_| (self.f() * 2.0 - 1.0) * doi_max);
        Cung { r: xoay(truc, g), t }
    }
}

const NX: usize = 4;
const VONG: usize = 8;
const TANG: usize = 21;

/// Ống tự dựng dọc trục z (dài 0,8 m, r = 0,05), mỗi xương có khung nghỉ xoay lệch (không đơn vị).
fn ong_tu_dung(da: Da) -> (NhanVat, Vec<Cung>) {
    let mut dinh = Vec::new();
    for t in 0..TANG {
        for j in 0..VONG {
            let a = std::f32::consts::TAU * j as f32 / VONG as f32;
            dinh.push(Vec3::new(0.3 + 0.05 * a.cos(), 0.9 + 0.05 * a.sin(), 0.8 * t as f32 / (TANG - 1) as f32));
        }
    }
    let nghi: Vec<Cung> = (0..NX)
        .map(|b| Cung { r: xoay([1.0, 0.3, -0.2], 0.4 + b as f64 * 0.3), t: [0.3, 0.9, 0.2 * b as f64] })
        .collect();
    let xs = nghi
        .iter()
        .enumerate()
        .map(|(b, c)| Xuong { ten: format!("x{b}"), cha: b.checked_sub(1), nghi: c.mat4(), dai: 0.2, lop: LopXuong::Chinh })
        .collect();
    let khung = BoKhung::moi(xs, Vec::new()).unwrap();
    (NhanVat { ten: "ong_kiem".into(), dinh, khung, da: Some(da), ..Default::default() }, nghi)
}

fn da_tu_hang(hang: &[Vec<(u32, f32)>]) -> Da {
    let mut d = Da { con_tro: vec![0], xuong: vec![], trong_so: vec![] };
    for h in hang {
        for &(b, w) in h {
            d.xuong.push(b);
            d.trong_so.push(w);
        }
        d.con_tro.push(d.xuong.len() as u32);
    }
    d
}

/// Chạy qua `tao(Lbs)`; trả lệch lớn nhất (m) so với đáp số f64 Σ w·M·p (M tính f64, đỉnh nghỉ f32→f64).
fn do_lech(nv: &NhanVat, nghi: &[Cung], moi: &[Cung], hang: &[Vec<(u32, f32)>]) -> f64 {
    let m64: Vec<Cung> = moi.iter().zip(nghi).map(|(w, n)| Cung::da(w, n)).collect();
    let m32: Vec<Mat4> = m64.iter().map(Cung::mat4).collect();
    let mut g = tao(CachGan::Lbs);
    g.chuan_bi(nv);
    let mut ra = vec![Vec3::splat(f32::NAN); nv.dinh.len()];
    g.gan(&m32, &nv.dinh, &mut ra);
    let mut lech = 0f64;
    for (i, p) in nv.dinh.iter().enumerate() {
        let p64 = [p.x as f64, p.y as f64, p.z as f64];
        let mong = if hang[i].is_empty() {
            p64
        } else {
            hang[i].iter().fold([0.0; 3], |s, &(b, w)| {
                let q = m64[b as usize].ap(p64);
                [0, 1, 2].map(|k| s[k] + w as f64 * q[k])
            })
        };
        let d = [ra[i].x as f64 - mong[0], ra[i].y as f64 - mong[1], ra[i].z as f64 - mong[2]];
        lech = lech.max((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt());
    }
    lech
}

fn hang_cung() -> Vec<Vec<(u32, f32)>> {
    (0..TANG * VONG).map(|i| vec![(((i / VONG) * NX / TANG) as u32, 1.0)]).collect()
}

#[test]
fn kiem_cung_1_xuong_moi_dinh() {
    let hang = hang_cung();
    let (nv, nghi) = ong_tu_dung(da_tu_hang(&hang));
    let mut r = Lcg(42);
    let mut max = 0f64;
    for _ in 0..50 {
        let moi: Vec<Cung> = (0..NX).map(|_| r.cung(std::f64::consts::PI, 0.5)).collect();
        max = max.max(do_lech(&nv, &nghi, &moi, &hang));
    }
    println!("KIEM cung: lech_max = {max:e} m");
    assert!(max <= 1e-6, "cứng lệch {max:e}");
}

#[test]
fn kiem_tron_2_xuong() {
    // Mỗi đỉnh nghe xương b và b+1 với w giảm dần, Σw = 1; vài đỉnh 3 xương.
    let hang: Vec<Vec<(u32, f32)>> = (0..TANG * VONG)
        .map(|i| {
            let b = ((i / VONG) * (NX - 1) / TANG) as u32;
            let w = 0.5 + 0.5 * ((i % 7) as f32 / 7.0);
            if i % 11 == 0 {
                vec![(b, 0.5), (b + 1, 0.3), ((b + 2) % NX as u32, 0.2)]
            } else {
                vec![(b, w), (b + 1, 1.0 - w)]
            }
        })
        .collect();
    let (nv, nghi) = ong_tu_dung(da_tu_hang(&hang));
    let mut r = Lcg(7);
    let mut max = 0f64;
    for _ in 0..50 {
        let moi: Vec<Cung> = (0..NX).map(|_| r.cung(std::f64::consts::PI, 0.5)).collect();
        max = max.max(do_lech(&nv, &nghi, &moi, &hang));
    }
    println!("KIEM tron: lech_max = {max:e} m");
    assert!(max <= 2e-6, "trộn lệch {max:e}");
}

#[test]
fn kiem_hang_rong_giu_nguyen() {
    let mut hang = hang_cung();
    for i in (0..hang.len()).step_by(5) {
        hang[i].clear();
    }
    let (nv, nghi) = ong_tu_dung(da_tu_hang(&hang));
    let moi: Vec<Cung> = (0..NX).map(|_| Lcg(3).cung(2.0, 1.0)).collect();
    let max = do_lech(&nv, &nghi, &moi, &hang);
    let mut g = tao(CachGan::Lbs);
    g.chuan_bi(&nv);
    let mut ra = vec![Vec3::ZERO; nv.dinh.len()];
    let m32: Vec<Mat4> = moi.iter().zip(&nghi).map(|(w, n)| Cung::da(w, n).mat4()).collect();
    g.gan(&m32, &nv.dinh, &mut ra);
    let rong_dung = (0..hang.len()).step_by(5).all(|i| ra[i] == nv.dinh[i]);
    println!("KIEM hang_rong: lech_max = {max:e} m, dinh_rong_trung_bit = {rong_dung}");
    assert!(rong_dung && max <= 1e-6);
}

#[test]
fn kiem_gia_xoay_lon_doi_xa() {
    // Dùng ống cứng của gia.rs, xoay 170° + dời 10 m; đáp số tự tính f64 (không dùng gia::dap_so).
    let nv = gia::ong_cung(3);
    let da = nv.da.clone().unwrap();
    let hang: Vec<Vec<(u32, f32)>> =
        (0..da.so_dinh()).map(|i| da.hang(i).0.iter().copied().zip(da.hang(i).1.iter().copied()).collect()).collect();
    let nghi: Vec<Cung> = nv
        .khung
        .xuong
        .iter()
        .map(|x| {
            let c = x.nghi.to_cols_array_2d();
            let r = [0, 1, 2].map(|i| [0, 1, 2].map(|j| c[j][i] as f64));
            Cung { r, t: [c[3][0] as f64, c[3][1] as f64, c[3][2] as f64] }
        })
        .collect();
    let mut max = 0f64;
    for (k, truc) in [[0.0, 0.0, 1.0], [1.0, 1.0, 0.0], [0.3, -0.7, 0.5]].into_iter().enumerate() {
        let moi: Vec<Cung> = (0..3)
            .map(|b| Cung { r: xoay(truc, (170f64 + b as f64).to_radians()), t: [10.0, -10.0 + k as f64, 10.0] })
            .collect();
        max = max.max(do_lech(&nv, &nghi, &moi, &hang));
    }
    println!("KIEM gia 170deg + 10m: lech_max = {max:e} m");
    assert!(max <= 1e-5, "xoay lớn + dời xa lệch {max:e}");
}
