//! DONG-1.3: bàn tay (`co_ngon`, `dau_ben`, `q_giua`, `q_ha_tay`, `nam_tay`) — so golden `vang/dong/tay.npz`
//! (thuần f64 < 1e-9; qua cd f32: vị trí ≤ 2e-5 m, xoay ≤ 1e-4) + khung thiếu ngón không panic.

use xuong_dong::gia::{khung_gia, khung_tu_nghi};
use xuong_dong::kieu::*;
use xuong_dong::tay::{nam_tay_thuan, q_ha_tay_thuan, GOC_NAM_CAI, GOC_NAM_THUONG, GOC_NGOAI_MAC_DINH};
use xuong_dong::xoay_tg::{fk_thuan, KhungD};
use xuong_vang::kieu::Vang;

struct KhungV {
    kd: KhungD,
    bk: BoKhung,
    dai: Vec<f64>,
    tv: Vec<(TenVrm, usize)>,
}

impl KhungV {
    fn tra(&self, t: TenVrm) -> Option<usize> {
        self.tv.iter().find(|(x, _)| *x == t).map(|(_, i)| *i)
    }
    fn dau(&self, t: TenVrm) -> V3 {
        self.kd.nghi[self.tra(t).unwrap()].w_axis.truncate()
    }
}

fn nap() -> Vang {
    xuong_vang::nap::nap("dong", "tay").unwrap().expect("thiếu golden vang/dong/tay.npz")
}

fn khung_vang(v: &Vang, ca: &str) -> KhungV {
    let g = |s: &str| format!("vao.{ca}.khung.{s}");
    let ten = v.chuoi(&g("ten")).unwrap();
    let cha: Vec<Option<usize>> = v.i64(&g("cha")).unwrap().iter().map(|&c| (c >= 0).then(|| c as usize)).collect();
    let a = v.f64(&g("nghi")).unwrap();
    let nghi: Vec<M4> = (0..cha.len()).map(|i| M4::from_cols_slice(&a[16 * i..16 * i + 16]).transpose()).collect();
    let dai = v.f64(&g("dai")).unwrap();
    let vt = v.chuoi(&g("vrm_ten")).unwrap();
    let vx = v.i64(&g("vrm_xuong")).unwrap();
    let tv: Vec<(TenVrm, usize)> = vt.iter().zip(&vx).map(|(t, &i)| (TenVrm::tu_ten(t).unwrap(), i as usize)).collect();
    let bk = khung_tu_nghi(&ten, &cha, &nghi, &dai, &tv).unwrap();
    KhungV { kd: KhungD { cha, nghi }, bk, dai, tv }
}

fn q_mang(v: &Vang, k: &str) -> Vec<Q> {
    v.f64(k).unwrap().chunks(4).map(|c| Q::from_xyzw(c[0], c[1], c[2], c[3])).collect()
}

fn lech_q(a: Q, b: Q) -> f64 {
    glam::DVec4::from(a - b).abs().max_element()
}

fn m3(a: &[f64]) -> M3 {
    M3::from_cols_slice(&a[..9]).transpose()
}

/// Lệch (vị trí đầu/đuôi, ma trận xoay) giữa thế giới `w` và `<k>.the_gioi.*` khung `f`.
fn so_tg(v: &Vang, k: &str, f: usize, w: &[M4], dai: &[f64]) -> (f64, f64) {
    let dau = v.f64(&format!("{k}.the_gioi.dau")).unwrap();
    let duoi = v.f64(&format!("{k}.the_gioi.duoi")).unwrap();
    let xo = v.f64(&format!("{k}.the_gioi.xoay")).unwrap();
    let n = w.len();
    let (mut lp, mut lr): (f64, f64) = (0.0, 0.0);
    for (b, m) in w.iter().enumerate() {
        let o = f * n + b;
        let p = m.w_axis.truncate();
        lp = lp.max((p - V3::from_slice(&dau[3 * o..])).abs().max_element());
        lp = lp.max((p + m.y_axis.truncate() * dai[b] - V3::from_slice(&duoi[3 * o..])).abs().max_element());
        let r = M3::from_mat4(*m) - m3(&xo[9 * o..]);
        lr = lr.max(r.to_cols_array().iter().fold(0.0f64, |s, x| s.max(x.abs())));
    }
    (lp, lr)
}

#[test]
fn vang_q_giua_dau_ben_hang() {
    let v = nap();
    let (d0, d1) = (v.f64("vao.q_giua.d0").unwrap(), v.f64("vao.q_giua.d1").unwrap());
    let q = q_mang(&v, "ra.q_giua.q");
    let mut m: f64 = 0.0;
    for (i, qv) in q.iter().enumerate() {
        m = m.max(lech_q(q_giua(V3::from_slice(&d0[3 * i..]), V3::from_slice(&d1[3 * i..])), *qv));
    }
    println!("q_giua: lệch max = {m:e}");
    assert!(m < 1e-9);
    assert_eq!(dau_ben(Ben::Trai), v.f64("ra.dau_ben.left").unwrap()[0]);
    assert_eq!(dau_ben(Ben::Phai), v.f64("ra.dau_ben.right").unwrap()[0]);
    assert_eq!(GOC_NAM_CAI.to_vec(), v.f64("ra.GOC_NAM_CAI").unwrap());
    assert_eq!(GOC_NAM_THUONG.to_vec(), v.f64("ra.GOC_NAM_THUONG").unwrap());
}

#[test]
fn vang_co_ngon_q_ha_tay_ba_khung() {
    let v = nap();
    let (mut m64, mut m32): (f64, f64) = (0.0, 0.0);
    for ca in ["h0_ngon", "h1_ngon", "h0_thieu"] {
        let kv = khung_vang(&v, ca);
        let co = v.i64(&format!("ra.{ca}.co_ngon")).map(|x| x[0] != 0).unwrap_or_else(|_| v.f64(&format!("ra.{ca}.co_ngon")).unwrap()[0] != 0.0);
        assert_eq!(co_ngon(&kv.bk), co, "co_ngon {ca}");
        let goc = v.f64(&format!("vao.{ca}.q_ha_tay.goc_ngoai")).unwrap();
        for (ben, s) in [(Ben::Trai, "left"), (Ben::Phai, "right")] {
            let (tay, khuyu) = (theo_ben(ben, TenVrm::LeftUpperArm), theo_ben(ben, TenVrm::LeftLowerArm));
            let qv = q_mang(&v, &format!("ra.{ca}.q_ha_tay.{s}"));
            let md = q_mang(&v, &format!("ra.{ca}.q_ha_tay.{s}.mac_dinh"))[0];
            for (g, q) in goc.iter().chain([GOC_NGOAI_MAC_DINH].iter()).zip(qv.iter().chain([md].iter())) {
                m64 = m64.max(lech_q(q_ha_tay_thuan(kv.dau(tay), kv.dau(khuyu), ben, *g), *q));
                m32 = m32.max(q_ha_tay(&kv.bk, ben, *g).unwrap().angle_between(*q));
            }
        }
    }
    println!("q_ha_tay: thuần f64 lệch max = {m64:e}; qua khung f32 góc lệch {m32:e} rad");
    assert!(m64 < 1e-9 && m32 <= 1e-4);
}

#[test]
fn vang_nam_tay_hai_khung_ngon() {
    let v = nap();
    // acc = [thuần f64 (quat cục bộ + thế giới), vị trí qua f32, xoay qua f32]
    let mut acc = [0.0f64; 3];
    for ca in ["h0_ngon", "h1_ngon"] {
        let kv = khung_vang(&v, ca);
        let n = kv.kd.nghi.len();
        let muc = v.f64(&format!("vao.{ca}.nam_tay.muc")).unwrap();
        let f_so = muc.len();
        let ra = q_mang(&v, &format!("ra.{ca}.nam_tay.xoay"));
        let k_tg = format!("ra.{ca}.nam_tay");
        let mut cd = ChuyenDong::nghi(&kv.bk, f_so, 30.0, "vang");
        for f in 0..f_so {
            // left: muc; right: muc đảo ngược; sau đó left khung 3 đặt lại muc = 0,5.
            let ds = [(Ben::Trai, muc[f]), (Ben::Phai, muc[f_so - 1 - f])];
            let ds: Vec<(Ben, f64)> = ds.into_iter().chain((f == 3).then_some((Ben::Trai, 0.5))).collect();
            let mut xoay = vec![Q::IDENTITY; n];
            for (ben, m) in ds {
                for (b, q) in nam_tay_thuan(&kv.kd, |t| kv.tra(t), ben, m).unwrap() {
                    xoay[b] = q;
                }
                nam_tay(&kv.bk, &mut cd, f, ben, m);
            }
            for b in 0..n {
                acc[0] = acc[0].max(lech_q(xoay[b], ra[f * n + b]));
            }
            let w64 = fk_thuan(&kv.kd, &xoay, &vec![V3::ZERO; n]);
            let (a, b) = so_tg(&v, &k_tg, f, &w64, &kv.dai);
            acc[0] = acc[0].max(a).max(b);
            let (a, b) = so_tg(&v, &k_tg, f, &the_gioi_d(&kv.bk, &cd, f), &kv.dai);
            acc[1] = acc[1].max(a);
            acc[2] = acc[2].max(b);
        }
    }
    let [d64, p32, r32] = acc;
    println!("nam_tay: thuần f64 lệch max = {d64:e}; qua cd f32: vị trí {p32:e} m, xoay {r32:e}");
    assert!(d64 < 1e-9, "f64 lệch {d64:e}");
    assert!(p32 <= 2e-5 && r32 <= 1e-4, "f32 lệch {p32:e} / {r32:e}");
}

#[test]
fn khung_thieu_ngon_khong_panic() {
    let k = khung_gia(4, false, &[]);
    assert!(!co_ngon(&k));
    let mut cd = ChuyenDong::nghi(&k, 2, 30.0, "t");
    nam_tay(&k, &mut cd, 1, Ben::Trai, 1.0);
    assert!(cd.xoay.iter().all(|q| *q == glam::Quat::IDENTITY), "không có ngón → không đổi gì");
    // Thiếu Hand: nam_tay không làm gì; q_ha_tay vẫn chạy; thiếu LowerArm → ThieuXuong.
    let k2 = khung_gia(4, true, &[TenVrm::RightHand]);
    let mut cd2 = ChuyenDong::nghi(&k2, 1, 30.0, "t");
    nam_tay(&k2, &mut cd2, 0, Ben::Phai, 1.0);
    assert!(cd2.xoay.iter().all(|q| *q == glam::Quat::IDENTITY));
    assert!(q_ha_tay(&k2, Ben::Phai, 0.1).is_ok());
    let k3 = khung_gia(4, false, &[TenVrm::LeftLowerArm]);
    assert_eq!(q_ha_tay(&k3, Ben::Trai, 0.1), Err(LoiDong::ThieuXuong(vec![TenVrm::LeftLowerArm])));
    // Có ngón: nắm tay đổi đúng 15 đốt bên trái, bên phải giữ nguyên.
    let k4 = khung_gia(4, true, &[]);
    let mut cd4 = ChuyenDong::nghi(&k4, 1, 30.0, "t");
    nam_tay(&k4, &mut cd4, 0, Ben::Trai, 1.0);
    assert_eq!(cd4.xoay.iter().filter(|q| **q != glam::Quat::IDENTITY).count(), 15);
    assert!(q_giua(V3::X, V3::X * 2.0) == Q::IDENTITY);
}
