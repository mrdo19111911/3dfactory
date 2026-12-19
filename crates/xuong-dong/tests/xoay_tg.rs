//! DONG-1.1: xoay thế giới — tính chất, FK f64 = FK lõi, bất biến roll (10 hạt), so golden `vang/dong/xoay.npz`.

use xuong_dong::gia::khung_gia;
use xuong_dong::kieu::*;
use xuong_dong::xoay_tg::*;
use xuong_kieu::kieu::{LopXuong, Mat4, Xuong};
use xuong_vang::kieu::Vang;

/// xorshift64* → số trong [0, 1).
struct Ngau(u64);
impl Ngau {
    fn so(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn q(&mut self, goc_max: f64) -> Q {
        let v = V3::new(self.so() - 0.5, self.so() - 0.5, self.so() - 0.5);
        q_truc(v + V3::splat(1e-3), goc_max * self.so())
    }
}

fn m3(a: &[f64]) -> M3 {
    M3::from_cols_slice(a).transpose()
}

/// BoKhung f32 từ KhungD (ép kiểu).
fn bo_khung(kd: &KhungD, mau: Option<&BoKhung>) -> BoKhung {
    let xuong = (0..kd.nghi.len())
        .map(|i| Xuong { ten: format!("x{i}"), cha: kd.cha[i], nghi: kd.nghi[i].as_mat4(), dai: 0.1, lop: LopXuong::Chinh })
        .collect();
    BoKhung::moi(xuong, mau.map(|k| k.ten_vrm.clone()).unwrap_or_default()).unwrap()
}

/// Đổi roll ngẫu nhiên: xoay mỗi xương quanh trục Y CỤC BỘ của nó (đầu, hướng xương giữ nguyên).
fn cuon(kd: &KhungD, hat: u64) -> KhungD {
    let mut r = Ngau(0x9E37_79B9_7F4A_7C15 ^ (hat + 1).wrapping_mul(0x2545_F491_4F6C_DD1D));
    let nghi = kd.nghi.iter().map(|m| *m * M4::from_rotation_y(6.283185307179586 * r.so())).collect();
    KhungD { cha: kd.cha.clone(), nghi }
}

/// Đầu + đuôi (dài 0,1) thế giới của mọi xương.
fn dau_duoi(w: &[M4]) -> Vec<V3> {
    w.iter().flat_map(|m| [m.w_axis.truncate(), m.w_axis.truncate() + m.y_axis.truncate() * 0.1]).collect()
}
/// Phần tử |·| lớn nhất của ma trận 3×3.
fn mx(m: M3) -> f64 {
    m.abs().to_cols_array().into_iter().fold(0.0, f64::max)
}
fn lech_vec(a: &[V3], b: &[V3]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (*x - *y).abs().max_element()).fold(0.0, f64::max)
}

/// Chuỗi lệnh thế giới cố định (không phụ thuộc roll) trên một khung: trả trạng thái thuần f64 + cd f32.
fn chay_lenh(kd: &KhungD, bk: &BoKhung) -> (Vec<V3>, Vec<V3>) {
    let n = kd.nghi.len();
    let mut r = Ngau(12345);
    let (mut xoay, mut tt) = (vec![Q::IDENTITY; n], vec![V3::ZERO; n]);
    let mut cd = ChuyenDong::nghi(bk, 1, 30.0, "thu");
    for b in 0..n {
        let q = r.q(1.2);
        xoay[b] = q_the_gioi_thuan(kd.r0(b), q);
        xoay_the_gioi(bk, &mut cd, 0, b, q);
    }
    for b in (1..n).step_by(7) {
        let d = M3::from_quat(r.q(2.5));
        xoay[b] = q_dat_delta_thuan(kd, &xoay, b, d);
        dat_delta(bk, &mut cd, 0, b, d);
    }
    let v = V3::new(0.03, -0.02, 0.05);
    tt[0] += tinh_tien_tg_thuan(kd, 0, v);
    dat_tinh_tien_tg(bk, &mut cd, 0, 0, v);
    (dau_duoi(&fk_thuan(kd, &xoay, &tt)), dau_duoi(&the_gioi_d(bk, &cd, 0)))
}

#[test]
fn bat_bien_roll_10_hat() {
    let goc0 = KhungD::tu_khung(&khung_gia(0, true, &[])).truc_chuan();
    let (chuan, _) = chay_lenh(&goc0, &bo_khung(&goc0, None));
    let (mut m64, mut m32, mut so_cheo): (f64, f64, usize) = (0.0, 0.0, 0);
    for hat in 0..10u64 {
        let goc = KhungD::tu_khung(&khung_gia(hat, true, &[])).truc_chuan();
        let (ref_h, _) = chay_lenh(&goc, &bo_khung(&goc, None));
        let kd = cuon(&goc, hat);
        assert!(kd.nghi.iter().zip(&goc.nghi).all(|(a, b)| (a.y_axis - b.y_axis).length() < 1e-15));
        let (d64, d32) = chay_lenh(&kd, &bo_khung(&kd, None));
        m64 = m64.max(lech_vec(&d64, &ref_h));
        m32 = m32.max(lech_vec(&d32, &ref_h));
        // So chéo giữa các hạt khi khung gốc của hạt có cùng hình dạng nghỉ với hạt 0.
        let cung = dau_duoi(&goc.nghi);
        if lech_vec(&cung, &dau_duoi(&goc0.nghi)) < 1e-12 {
            m64 = m64.max(lech_vec(&d64, &chuan));
            so_cheo += 1;
        }
    }
    println!("bất biến roll 10 hạt: f64 lệch max = {m64:e} m, qua cd f32 = {m32:e} m, so chéo {so_cheo} hạt");
    assert!(m64 <= 1e-9 && m32 <= 1e-5);
}

#[test]
fn xoay_the_gioi_dua_huong_dung_va_keo_con() {
    let kd = cuon(&KhungD::tu_khung(&khung_gia(3, true, &[])).truc_chuan(), 3);
    let bk = bo_khung(&kd, Some(&khung_gia(3, true, &[])));
    let b = bk.vrm_xuong(TenVrm::LeftUpperArm).unwrap();
    let con = bk.vrm_xuong(TenVrm::LeftLowerArm).unwrap();
    let mut r = Ngau(7);
    let (mut m64, mut m32): (f64, f64) = (0.0, 0.0);
    for _ in 0..20 {
        let q = r.q(3.0);
        let mut xoay = vec![Q::IDENTITY; kd.nghi.len()];
        xoay[b] = q_the_gioi_thuan(kd.r0(b), q);
        let w = fk_thuan(&kd, &xoay, &vec![V3::ZERO; xoay.len()]);
        let y0 = kd.nghi[b].y_axis.truncate();
        m64 = m64.max((w[b].y_axis.truncate() - q * y0).abs().max_element());
        assert!(mx(delta_thuan(&kd, &xoay, b) - M3::from_quat(q)) < 1e-12);
        // Con bị kéo theo: đầu con = đầu b + q·(đầu con nghỉ − đầu b).
        let (p, c) = (kd.nghi[b].w_axis.truncate(), kd.nghi[con].w_axis.truncate());
        m64 = m64.max((w[con].w_axis.truncate() - (p + q * (c - p))).abs().max_element());
        let mut cd = ChuyenDong::nghi(&bk, 1, 30.0, "t");
        xoay_the_gioi(&bk, &mut cd, 0, b, q);
        let w32 = the_gioi_d(&bk, &cd, 0);
        m32 = m32.max((w32[b].y_axis.truncate() - q * y0).abs().max_element());
    }
    println!("xoay_the_gioi: hướng = q·nghỉ lệch f64 {m64:e}, qua f32 {m32:e}");
    assert!(m64 <= 1e-12 && m32 <= 1e-6);
}

#[test]
fn dat_delta_khu_hoi_va_tinh_tien() {
    let kd = cuon(&KhungD::tu_khung(&khung_gia(5, true, &[])).truc_chuan(), 5);
    let bk = bo_khung(&kd, None);
    let n = kd.nghi.len();
    let mut r = Ngau(99);
    let xoay: Vec<Q> = (0..n).map(|_| r.q(2.0)).collect();
    let mut m: f64 = 0.0;
    for b in 0..n {
        let d = delta_thuan(&kd, &xoay, b);
        let q = q_dat_delta_thuan(&kd, &xoay, b, d);
        m = m.max(q.dot(xoay[b]).abs().mul_add(-1.0, 1.0).abs());
        let mut x2 = xoay.clone();
        let dm = M3::from_quat(r.q(3.0));
        x2[b] = q_dat_delta_thuan(&kd, &x2, b, dm);
        m = m.max(mx(delta_thuan(&kd, &x2, b) - dm));
        let dc = delta_cha_thuan(&kd, &xoay, b);
        m = m.max(mx(dc * kd.r0(b) * M3::from_quat(xoay[b]) * kd.r0(b).transpose() - d));
    }
    assert!(m < 1e-12, "dat_delta/delta_cha khứ hồi lệch {m:e}");
    // dat_tinh_tien_tg: tổ tiên đứng yên → đầu xương và con cháu dời đúng v thế giới.
    let b = bk.so_xuong() / 2;
    let v = V3::new(0.01, 0.07, -0.04);
    let mut cd = ChuyenDong::nghi(&bk, 1, 30.0, "t");
    dat_tinh_tien_tg(&bk, &mut cd, 0, b, v);
    let w = the_gioi_d(&bk, &cd, 0);
    let mut tt = vec![V3::ZERO; n];
    tt[b] = tinh_tien_tg_thuan(&kd, b, v);
    let w64 = fk_thuan(&kd, &vec![Q::IDENTITY; n], &tt);
    for i in [b].into_iter().chain(bk.con(b)) {
        let dich = kd.nghi[i].w_axis.truncate() + v;
        assert!((w64[i].w_axis.truncate() - dich).abs().max_element() < 1e-12);
        assert!((w[i].w_axis.truncate() - dich).abs().max_element() < 1e-6);
    }
}

#[test]
fn fk_f64_trung_fk_loi() {
    let kd = cuon(&KhungD::tu_khung(&khung_gia(2, true, &[])).truc_chuan(), 2);
    let bk = bo_khung(&kd, None);
    let mut r = Ngau(4242);
    let mut cd = ChuyenDong::nghi(&bk, 3, 30.0, "t");
    for o in 0..cd.xoay.len() {
        cd.xoay[o] = q_sang_f(r.q(2.0));
        cd.tinh_tien[o] = sang_f(V3::new(r.so(), r.so(), r.so()) * 0.02);
    }
    let mut loi: Vec<Mat4> = Vec::new();
    xuong_kieu::kieu::the_gioi_chuyen_dong(&bk, &cd, &mut loi);
    let mut m: f64 = 0.0;
    for f in 0..cd.so_khung {
        for (b, w) in the_gioi_d(&bk, &cd, f).iter().enumerate() {
            let a = loi[cd.o(f, b)].as_dmat4();
            m = m.max((*w - a).to_cols_array().iter().fold(0.0f64, |s, x| s.max(x.abs())));
        }
    }
    println!("the_gioi_d vs FK lõi: lệch max = {m:e}");
    assert!(m <= 1e-5);
}
// ---------------- golden ----------------
fn nap() -> Vang {
    xuong_vang::nap::nap("dong", "xoay").unwrap().expect("thiếu golden vang/dong/xoay.npz")
}

/// Khung golden f64 + BoKhung f32 + độ dài.
fn khung_vang(v: &Vang, ca: &str) -> (KhungD, BoKhung, Vec<f64>) {
    let g = |s: &str| format!("vao.{ca}.khung.{s}");
    let cha: Vec<Option<usize>> = v.i64(&g("cha")).unwrap().iter().map(|&c| (c >= 0).then(|| c as usize)).collect();
    let a = v.f64(&g("nghi")).unwrap();
    let nghi = (0..cha.len()).map(|i| M4::from_cols_slice(&a[16 * i..16 * i + 16]).transpose()).collect();
    let kd = KhungD { cha, nghi };
    (kd.clone(), bo_khung(&kd, None), v.f64(&g("dai")).unwrap())
}

/// Lệch (vị trí đầu/đuôi, ma trận xoay) giữa thế giới tính được và `ra.<ca>.<ham>.the_gioi.*` khung `f`.
fn so_tg(v: &Vang, k: &str, f: usize, w: &[M4], dai: &[f64]) -> (f64, f64) {
    let (dau, duoi, xo) = (v.f64(&format!("{k}.the_gioi.dau")).unwrap(), v.f64(&format!("{k}.the_gioi.duoi")).unwrap(), v.f64(&format!("{k}.the_gioi.xoay")).unwrap());
    let n = w.len();
    let (mut lp, mut lr): (f64, f64) = (0.0, 0.0);
    for (b, m) in w.iter().enumerate() {
        let o = f * n + b;
        let p = m.w_axis.truncate();
        let q = p + m.y_axis.truncate() * dai[b];
        lp = lp.max((p - V3::from_slice(&dau[3 * o..])).abs().max_element());
        lp = lp.max((q - V3::from_slice(&duoi[3 * o..])).abs().max_element());
        let r = M3::from_mat4(*m) - m3(&xo[9 * o..]);
        lr = lr.max(r.to_cols_array().iter().fold(0.0f64, |s, x| s.max(x.abs())));
    }
    (lp, lr)
}

/// Cộng dồn lệch thế giới của một khung vào `acc`.
fn tung(acc: &mut [f64; 3], v: &Vang, dai: &[f64], k: &str, f: usize, w64: &[M4], w32: &[M4]) {
    let (a, b) = so_tg(v, k, f, w64, dai);
    acc[0] = acc[0].max(a).max(b);
    let (a, b) = so_tg(v, k, f, w32, dai);
    acc[1] = acc[1].max(a);
    acc[2] = acc[2].max(b);
}

fn q_mang(v: &Vang, k: &str) -> Vec<Q> {
    v.f64(k).unwrap().chunks(4).map(|c| Q::from_xyzw(c[0], c[1], c[2], c[3])).collect()
}

#[test]
fn vang_xoay_tg_ba_khung() {
    let v = nap();
    // acc = [thuần f64, vị trí qua f32, xoay qua f32]
    let mut acc = [0.0f64; 3];
    for ca in ["h0_ngon", "h1_ngon", "h0_thieu"] {
        let (kd, bk, dai) = khung_vang(&v, ca);
        let n = kd.nghi.len();
        let (pv, pr) = (format!("vao.{ca}."), format!("ra.{ca}."));
        let qtg = q_mang(&v, &format!("{pv}xoay_the_gioi.q_tg"));
        let f_so = qtg.len() / n;
        let mut cd = ChuyenDong::nghi(&bk, f_so, 30.0, "vang");
        let dc = v.f64(&format!("{pr}delta_cha.D")).unwrap();
        let qra = q_mang(&v, &format!("{pr}xoay_the_gioi.xoay"));
        // xoay_the_gioi + delta_cha
        for f in 0..f_so {
            let xoay: Vec<Q> = (0..n).map(|b| q_the_gioi_thuan(kd.r0(b), qtg[f * n + b])).collect();
            for b in 0..n {
                xoay_the_gioi(&bk, &mut cd, f, b, qtg[f * n + b]);
                acc[0] = acc[0].max(1.0 - xoay[b].dot(qra[f * n + b]).abs());
                let o = f * n + b;
                acc[0] = acc[0].max(mx(delta_cha_thuan(&kd, &xoay, b) - m3(&dc[9 * o..])));
                acc[2] = acc[2].max(mx(delta_cha(&bk, &cd, f, b) - m3(&dc[9 * o..])));
            }
            tung(&mut acc, &v, &dai, &format!("{pr}xoay_the_gioi"), f, &fk_thuan(&kd, &xoay, &vec![V3::ZERO; n]), &the_gioi_d(&bk, &cd, f));
        }
        // dat_delta: bắt đầu từ cd_truoc (golden), đặt lần lượt các xương.
        let q0 = q_mang(&v, &format!("{pv}dat_delta.cd_truoc.xoay"));
        let t0 = v.f64(&format!("{pv}dat_delta.cd_truoc.tinh_tien")).unwrap();
        let ds = v.i64(&format!("{pv}dat_delta.xuong")).unwrap();
        let dm = v.f64(&format!("{pv}dat_delta.D")).unwrap();
        let mut cd = ChuyenDong::nghi(&bk, f_so, 30.0, "vang");
        for f in 0..f_so {
            let mut xoay: Vec<Q> = q0[f * n..(f + 1) * n].to_vec();
            let tt: Vec<V3> = (0..n).map(|b| V3::from_slice(&t0[3 * (f * n + b)..])).collect();
            for b in 0..n {
                let o = cd.o(f, b);
                (cd.xoay[o], cd.tinh_tien[o]) = (q_sang_f(xoay[b]), sang_f(tt[b]));
            }
            for (j, &b) in ds.iter().enumerate() {
                let d = m3(&dm[9 * (f * ds.len() + j)..]);
                xoay[b as usize] = q_dat_delta_thuan(&kd, &xoay, b as usize, d);
                dat_delta(&bk, &mut cd, f, b as usize, d);
            }
            tung(&mut acc, &v, &dai, &format!("{pr}dat_delta"), f, &fk_thuan(&kd, &xoay, &tt), &the_gioi_d(&bk, &cd, f));
        }
        // dat_tinh_tien_tg: trên nghỉ.
        let ds = v.i64(&format!("{pv}dat_tinh_tien_tg.xuong")).unwrap();
        let vv = v.f64(&format!("{pv}dat_tinh_tien_tg.v")).unwrap();
        let tra = v.f64(&format!("{pr}dat_tinh_tien_tg.tinh_tien")).unwrap();
        let mut cd = ChuyenDong::nghi(&bk, f_so, 30.0, "vang");
        for f in 0..f_so {
            let mut tt = vec![V3::ZERO; n];
            for (j, &b) in ds.iter().enumerate() {
                let vec = V3::from_slice(&vv[3 * (f * ds.len() + j)..]);
                tt[b as usize] += tinh_tien_tg_thuan(&kd, b as usize, vec);
                dat_tinh_tien_tg(&bk, &mut cd, f, b as usize, vec);
            }
            let lt = (0..n).map(|b| (tt[b] - V3::from_slice(&tra[3 * (f * n + b)..])).abs().max_element());
            acc[0] = acc[0].max(lt.fold(0.0, f64::max));
            tung(&mut acc, &v, &dai, &format!("{pr}dat_tinh_tien_tg"), f, &fk_thuan(&kd, &vec![Q::IDENTITY; n], &tt), &the_gioi_d(&bk, &cd, f));
        }
    }
    let [d64, p32, r32] = acc;
    println!("golden xoay.npz: thuần f64 lệch max = {d64:e}; qua cd f32: vị trí {p32:e} m, xoay {r32:e}");
    assert!(d64 < 1e-9, "f64 lệch {d64:e}");
    assert!(p32 <= 2e-5 && r32 <= 1e-4, "f32 lệch {p32:e} / {r32:e}");
}
