//! KIỂM ĐỘC LẬP DONG-1.1 (agent kiểm, không phải tác giả). Tự nạp `vang/dong/xoay.npz`, tự dựng khung từ
//! `vao.<k>.khung.*`, tự viết FK f64 riêng (không dùng `fk_thuan`) và so 3 hàm với `ra.<k>.<hàm>.the_gioi.*`;
//! thêm tính chất trên chuỗi 4 xương tự dựng (roll bất kỳ, nghỉ không thẳng hàng).

use glam::Mat4;
use xuong_dong::kieu::*;
use xuong_dong::xoay_tg::{q_dat_delta_thuan, q_the_gioi_thuan, tinh_tien_tg_thuan, KhungD};
use xuong_kieu::dong_hoc::the_gioi_chuyen_dong;
use xuong_kieu::kieu::{LopXuong, Xuong};
use xuong_vang::kieu::Vang;

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn v(&mut self) -> V3 { V3::new(self.u() - 0.5, self.u() - 0.5, self.u() - 0.5) }
    fn q(&mut self, g: f64) -> Q { Q::from_axis_angle(self.v().normalize(), g * (self.u() * 2.0 - 1.0)) }
}

fn m4h(a: &[f64]) -> M4 { M4::from_cols_slice(a).transpose() }
fn m3h(a: &[f64]) -> M3 { M3::from_cols_slice(a).transpose() }
fn rot(m: &M4) -> M3 { M3::from_mat4(*m) }
fn mx3(m: M3) -> f64 { m.abs().to_cols_array().into_iter().fold(0.0, f64::max) }

/// FK f64 riêng của agent kiểm: W_b = W_cha · [R(L0)·R(q) | t(L0) + tt], L0 = nghi_cha⁻¹·nghi_b.
fn fk(cha: &[Option<usize>], nghi: &[M4], xoay: &[Q], tt: &[V3]) -> Vec<M4> {
    let mut w: Vec<M4> = Vec::new();
    for b in 0..nghi.len() {
        let l0 = cha[b].map_or(nghi[b], |c| nghi[c].inverse() * nghi[b]);
        let r = rot(&l0) * M3::from_quat(xoay[b].normalize());
        let l = M4::from_mat3_translation(r, l0.w_axis.truncate() + tt[b]);
        w.push(cha[b].map_or(l, |c| w[c] * l));
    }
    w
}

struct Ca { kd: KhungD, bk: BoKhung, vrm: Vec<(TenVrm, usize)> }

fn dung_khung(v: &Vang, p: &str) -> Ca {
    let cha: Vec<Option<usize>> = v.i64(&format!("{p}.cha")).unwrap().iter().map(|&c| (c >= 0).then_some(c as usize)).collect();
    let nghi: Vec<M4> = v.f64(&format!("{p}.nghi")).unwrap().chunks(16).map(m4h).collect();
    let ten = v.chuoi(&format!("{p}.ten")).unwrap();
    let dai = v.f64(&format!("{p}.dai")).unwrap();
    let vt = v.chuoi(&format!("{p}.vrm_ten")).unwrap();
    let vx = v.i64(&format!("{p}.vrm_xuong")).unwrap();
    let vrm: Vec<(TenVrm, usize)> = vt.iter().zip(&vx).map(|(t, &i)| (TenVrm::tu_ten(t).expect(t), i as usize)).collect();
    let xs = (0..cha.len())
        .map(|i| Xuong { ten: ten[i].clone(), cha: cha[i], nghi: nghi[i].as_mat4(), dai: dai[i] as f32, lop: LopXuong::Chinh })
        .collect();
    Ca { bk: BoKhung::moi(xs, vrm.clone()).unwrap(), kd: KhungD { cha, nghi }, vrm }
}

fn lech_v(a: V3, b: V3) -> f64 { (a - b).abs().max_element() }
fn goc(a: V3, b: V3) -> f64 { a.normalize().dot(b.normalize()).clamp(-1.0, 1.0).acos() }

/// So FK (f64 thuần + qua cd f32 / FK lõi) với `ra.<k>.<ham>.the_gioi.*`. Trả (f64 max, vị trí f32, góc f32).
fn so_vang(v: &Vang, ca: &Ca, k: &str, ham: &str, xoay: &[Vec<Q>], tt: &[Vec<V3>], cd: &ChuyenDong) -> (f64, f64, f64) {
    let q = format!("ra.{k}.{ham}.the_gioi");
    let dau = v.f64(&format!("{q}.dau")).unwrap();
    let rr = v.f64(&format!("{q}.xoay")).unwrap();
    let n = ca.kd.nghi.len();
    let mut loi = Vec::new();
    the_gioi_chuyen_dong(&ca.bk, cd, &mut loi);
    let (mut e64, mut ep, mut eg) = (0f64, 0f64, 0f64);
    for f in 0..6 {
        let w = fk(&ca.kd.cha, &ca.kd.nghi, &xoay[f], &tt[f]);
        for b in 0..n {
            let o = f * n + b;
            let d0 = V3::from_slice(&dau[o * 3..o * 3 + 3]);
            let r0 = m3h(&rr[o * 9..o * 9 + 9]);
            e64 = e64.max(lech_v(w[b].w_axis.truncate(), d0)).max(mx3(rot(&w[b]) - r0));
            let wl: Mat4 = loi[o];
            ep = ep.max(lech_v(wl.w_axis.truncate().as_dvec3(), d0));
            eg = eg.max(goc(wl.y_axis.truncate().as_dvec3(), r0.y_axis));
        }
    }
    (e64, ep, eg)
}

fn gop(t: &mut [f64; 3], k: &str, ham: &str, r: (f64, f64, f64)) {
    println!("{k} {ham}: f64 {:e}, f32 vị trí {:e} m, hướng {:e} rad", r.0, r.1, r.2);
    *t = [t[0].max(r.0), t[1].max(r.1), t[2].max(r.2)];
}

fn cd_tu(v: &Vang, bk: &BoKhung, p: &str) -> (Vec<Vec<Q>>, Vec<Vec<V3>>, ChuyenDong) {
    let n = bk.so_xuong();
    let xq = v.f64(&format!("{p}.xoay")).unwrap();
    let xt = v.f64(&format!("{p}.tinh_tien")).unwrap();
    let mut cd = ChuyenDong::nghi(bk, 6, 30.0, "kiem");
    let xoay: Vec<Vec<Q>> = (0..6).map(|f| (0..n).map(|b| Q::from_slice(&xq[(f * n + b) * 4..(f * n + b) * 4 + 4])).collect()).collect();
    let tt: Vec<Vec<V3>> = (0..6).map(|f| (0..n).map(|b| V3::from_slice(&xt[(f * n + b) * 3..(f * n + b) * 3 + 3])).collect()).collect();
    for o in 0..6 * n {
        (cd.xoay[o], cd.tinh_tien[o]) = (q_sang_f(xoay[o / n][o % n]), sang_f(tt[o / n][o % n]));
    }
    (xoay, tt, cd)
}

#[test]
fn kiem_vang_ba_ham_ba_khung() {
    let Some(v) = xuong_vang::nap::nap("dong", "xoay").unwrap() else { panic!("thiếu golden dong/xoay") };
    let (mut t, mut mq) = ([0f64; 3], 0f64);
    for k in ["h0_ngon", "h1_ngon", "h0_thieu"] {
        let ca = dung_khung(&v, &format!("vao.{k}.khung"));
        let n = ca.kd.nghi.len();
        // xoay_the_gioi trên cd nghỉ, mọi xương.
        let qtg = v.f64(&format!("vao.{k}.xoay_the_gioi.q_tg")).unwrap();
        let mut cd = ChuyenDong::nghi(&ca.bk, 6, 30.0, "kiem");
        let mut xoay = vec![vec![Q::IDENTITY; n]; 6];
        for f in 0..6 {
            for b in 0..n {
                let q = Q::from_slice(&qtg[(f * n + b) * 4..(f * n + b) * 4 + 4]);
                xoay[f][b] = q_the_gioi_thuan(rot(&ca.kd.nghi[b]), q);
                xoay_the_gioi(&ca.bk, &mut cd, f, b, q);
            }
        }
        let r = so_vang(&v, &ca, k, "xoay_the_gioi", &xoay, &vec![vec![V3::ZERO; n]; 6], &cd);
        gop(&mut t, k, "xoay_the_gioi", r);
        mq = cd.xoay.iter().fold(mq, |a, q| a.max((q.length() as f64 - 1.0).abs()));
        // dat_delta tuần tự (cha trước con) từ cd_truoc.
        let (mut xoay, tt, mut cd) = cd_tu(&v, &ca.bk, &format!("vao.{k}.dat_delta.cd_truoc"));
        let ds = v.i64(&format!("vao.{k}.dat_delta.xuong")).unwrap();
        let dd = v.f64(&format!("vao.{k}.dat_delta.D")).unwrap();
        for f in 0..6 {
            for (j, &b) in ds.iter().enumerate() {
                let o = (f * ds.len() + j) * 9;
                let d = m3h(&dd[o..o + 9]);
                xoay[f][b as usize] = q_dat_delta_thuan(&ca.kd, &xoay[f], b as usize, d);
                dat_delta(&ca.bk, &mut cd, f, b as usize, d);
            }
        }
        let r = so_vang(&v, &ca, k, "dat_delta", &xoay, &tt, &cd);
        gop(&mut t, k, "dat_delta", r);
        mq = cd.xoay.iter().fold(mq, |a, q| a.max((q.length() as f64 - 1.0).abs()));
        // dat_tinh_tien_tg trên cd nghỉ.
        let ds = v.i64(&format!("vao.{k}.dat_tinh_tien_tg.xuong")).unwrap();
        let vv = v.f64(&format!("vao.{k}.dat_tinh_tien_tg.v")).unwrap();
        let mut cd = ChuyenDong::nghi(&ca.bk, 6, 30.0, "kiem");
        let mut tt = vec![vec![V3::ZERO; n]; 6];
        for f in 0..6 {
            for (j, &b) in ds.iter().enumerate() {
                let o = (f * ds.len() + j) * 3;
                let x = V3::from_slice(&vv[o..o + 3]);
                tt[f][b as usize] += tinh_tien_tg_thuan(&ca.kd, b as usize, x);
                dat_tinh_tien_tg(&ca.bk, &mut cd, f, b as usize, x);
            }
        }
        let r = so_vang(&v, &ca, k, "dat_tinh_tien_tg", &vec![vec![Q::IDENTITY; n]; 6], &tt, &cd);
        gop(&mut t, k, "dat_tinh_tien_tg", r);
        // the_gioi_d (FK f64 của mục) so FK lõi trên cd vừa dựng.
        let (mut loi, mut e) = (Vec::new(), 0f64);
        the_gioi_chuyen_dong(&ca.bk, &cd, &mut loi);
        for (o, w) in (0..6).flat_map(|f| the_gioi_d(&ca.bk, &cd, f)).enumerate() {
            e = e.max(mx3(rot(&w) - rot(&loi[o].as_dmat4()))).max(lech_v(w.w_axis.truncate(), loi[o].w_axis.truncate().as_dvec3()));
        }
        println!("{k} the_gioi_d vs FK lõi: {e:e}");
        assert!(e <= 1e-5);
    }
    println!("TỔNG golden: f64 {:e}, f32 vị trí {:e} m, hướng {:e} rad, |q|-1 cd max {mq:e}", t[0], t[1], t[2]);
    assert!(t[0] < 1e-9 && t[1] <= 2e-5 && t[2] <= 1e-4 && mq <= 1e-6);
}

/// Chuỗi 4 xương tự dựng: đầu không thẳng hàng, cột Y = hướng tới đầu kế, roll ngẫu nhiên.
fn chuoi4(r: &mut Rng) -> KhungD {
    let dau = [V3::new(0.0, 1.0, 0.0), V3::new(0.1, 1.3, 0.05), V3::new(0.35, 1.4, -0.1), V3::new(0.5, 1.2, 0.1)];
    let nghi = (0..4).map(|i| {
        let y = if i < 3 { (dau[i + 1] - dau[i]).normalize() } else { V3::new(0.3, -0.5, 0.4).normalize() };
        let z = Q::from_axis_angle(y, 6.283 * r.u()) * y.any_orthonormal_vector();
        M4::from_mat3_translation(M3::from_cols(y.cross(z), y, z), dau[i])
    }).collect();
    KhungD { cha: vec![None, Some(0), Some(1), Some(2)], nghi }
}

#[test]
fn kiem_tinh_chat_chuoi4() {
    let mut r = Rng(0xC0FFEE);
    let (mut e, mut et) = (0f64, 0f64);
    for _ in 0..10 {
        let kd = chuoi4(&mut r);
        let (y, h) = (|w: &M4| w.y_axis.truncate(), |w: &M4| w.w_axis.truncate());
        let w0 = fk(&kd.cha, &kd.nghi, &[Q::IDENTITY; 4], &[V3::ZERO; 4]);
        // Đặt q cho xương giữa (1): hướng = q·nghỉ, cha không đổi, con quay theo quanh đầu xương 1.
        let q = r.q(3.0);
        let mut x = vec![Q::IDENTITY; 4];
        x[1] = q_the_gioi_thuan(rot(&kd.nghi[1]), q);
        e = e.max((x[1].length() - 1.0).abs());
        let w = fk(&kd.cha, &kd.nghi, &x, &[V3::ZERO; 4]);
        e = e.max(lech_v(y(&w[1]), q * y(&w0[1]))).max(mx3(rot(&w[0]) - rot(&w0[0])).max(lech_v(w[0].w_axis.truncate(), w0[0].w_axis.truncate())));
        for c in 2..4 {
            e = e.max(lech_v(h(&w[c]), h(&w0[1]) + q * (h(&w0[c]) - h(&w0[1])))).max(lech_v(y(&w[c]), q * y(&w0[c])));
        }
        // Hai lần liên tiếp cha (1) rồi con (2) bằng xoay_the_gioi: con = qp·qc (mang theo cha).
        let (qp, qc) = (r.q(2.0), r.q(2.0));
        let mut x = vec![Q::IDENTITY; 4];
        x[1] = q_the_gioi_thuan(rot(&kd.nghi[1]), qp);
        x[2] = q_the_gioi_thuan(rot(&kd.nghi[2]), qc);
        let w = fk(&kd.cha, &kd.nghi, &x, &[V3::ZERO; 4]);
        e = e.max(lech_v(y(&w[2]), qp * qc * y(&w0[2])));
        // dat_delta cha rồi con: con đúng D_con tuyệt đối; con rồi cha: con thành D_cha·D_con.
        let (dp, dc) = (M3::from_quat(r.q(2.5)), M3::from_quat(r.q(2.5)));
        let mut x = vec![Q::IDENTITY; 4];
        x[1] = q_dat_delta_thuan(&kd, &x, 1, dp);
        x[2] = q_dat_delta_thuan(&kd, &x, 2, dc);
        e = e.max((x[1].length() - 1.0).abs()).max((x[2].length() - 1.0).abs());
        let w = fk(&kd.cha, &kd.nghi, &x, &[V3::ZERO; 4]);
        e = e.max(mx3(rot(&w[1]) - dp * rot(&w0[1]))).max(mx3(rot(&w[2]) - dc * rot(&w0[2])));
        let mut x2 = vec![Q::IDENTITY; 4];
        x2[2] = q_dat_delta_thuan(&kd, &x2, 2, dc);
        x2[1] = q_dat_delta_thuan(&kd, &x2, 1, dp);
        let w2 = fk(&kd.cha, &kd.nghi, &x2, &[V3::ZERO; 4]);
        e = e.max(mx3(rot(&w2[2]) - dp * dc * rot(&w0[2])));
        // dat_tinh_tien_tg: cha đứng yên → đầu dời đúng v; cha (1) đã xoay D → đầu xương 2 dời D·v (như Python).
        let vt = r.v() * 0.1;
        let mut tt = [V3::ZERO; 4];
        tt[2] = tinh_tien_tg_thuan(&kd, 2, vt);
        let wt = fk(&kd.cha, &kd.nghi, &[Q::IDENTITY; 4], &tt);
        et = et.max(lech_v(h(&wt[2]) - h(&w0[2]), vt));
        et = et.max(lech_v(h(&fk(&kd.cha, &kd.nghi, &x, &tt)[2]) - h(&w[2]), dp * vt));
    }
    println!("chuỗi 4 xương: tính chất xoay lệch max {e:e}, tịnh tiến {et:e}");
    assert!(e <= 1e-12 && et <= 1e-12);
}

#[test]
fn kiem_bat_bien_roll_va_thieu_xuong() {
    let Some(v) = xuong_vang::nap::nap("dong", "xoay").unwrap() else { panic!("thiếu golden") };
    let goc = dung_khung(&v, "vao.h0_ngon.khung").kd;
    let n = goc.nghi.len();
    let chay = |kd: &KhungD| {
        let mut r = Rng(777);
        let (mut x, mut tt) = (vec![Q::IDENTITY; n], vec![V3::ZERO; n]);
        (0..n).for_each(|b| x[b] = q_the_gioi_thuan(rot(&kd.nghi[b]), r.q(1.5)));
        for b in (2..n).step_by(5) {
            x[b] = q_dat_delta_thuan(kd, &x, b, M3::from_quat(r.q(2.5)));
        }
        [0, 1, 7].into_iter().for_each(|b| tt[b] += tinh_tien_tg_thuan(kd, b, r.v() * 0.1));
        fk(&kd.cha, &kd.nghi, &x, &tt).iter().flat_map(|w| [w.w_axis.truncate(), w.y_axis.truncate()]).collect::<Vec<_>>()
    };
    let chuan = chay(&goc);
    let mut e = 0f64;
    for hat in 0..12u64 {
        let mut r = Rng(hat * 31 + 5);
        let kd = KhungD { cha: goc.cha.clone(), nghi: goc.nghi.iter().map(|m| *m * M4::from_rotation_y(6.283 * r.u())).collect() };
        e = chay(&kd).iter().zip(&chuan).fold(e, |a, (p, q)| a.max(lech_v(*p, *q)));
    }
    println!("bất biến roll 12 hạt (khung h0_ngon, lệnh của agent kiểm): {e:e}");
    assert!(e <= 1e-9);
    // Thiếu xương bắt buộc (khung h0_thieu, danh sách bỏ trong `khung.bo`).
    let ca = dung_khung(&v, "vao.h0_thieu.khung");
    let bo: Vec<TenVrm> = v.chuoi("vao.h0_thieu.khung.bo").unwrap()[0].split(',').filter(|s| !s.is_empty()).map(|s| TenVrm::tu_ten(s).unwrap()).collect();
    let bat_buoc: Vec<TenVrm> = bo.iter().copied().filter(|t| t.bat_buoc()).collect();
    println!("h0_thieu bỏ {} tên, trong đó bắt buộc: {:?}", bo.len(), bat_buoc);
    assert!(ca.vrm.iter().all(|(t, _)| !bo.contains(t)));
    assert_eq!(can(&ca.bk, &[&[TenVrm::Hips][..], &bo].concat(), "x"), Err(LoiDong::ThieuXuong(bo.clone())));
    for t in &bo {
        assert_eq!(bat(&ca.bk, *t), Err(LoiDong::ThieuXuong(vec![*t])));
        assert_eq!(chi_so(&ca.bk, *t, false), Ok(None));
    }
    assert_eq!(TRUOC, V3::Z);
    assert_eq!((TRAI, LEN), (V3::X, V3::Y));
}

/// Đo tác động của việc `xoay_nghi` trực chuẩn hoá R0 f32: so với R0 f32 thô và với golden (f64 nghi gốc).
#[test]
fn kiem_truc_chuan_xoay_nghi() {
    let Some(v) = xuong_vang::nap::nap("dong", "xoay").unwrap() else { panic!("thiếu golden") };
    let ca = dung_khung(&v, "vao.h1_ngon.khung");
    let n = ca.kd.nghi.len();
    let tho = KhungD::tu_khung(&ca.bk);
    let qtg = v.f64("vao.h1_ngon.xoay_the_gioi.q_tg").unwrap();
    let (mut dr, mut ec, mut et, mut nt) = (0f64, 0f64, 0f64, 0f64);
    (0..n).for_each(|b| dr = dr.max(mx3(xoay_nghi(&ca.bk, b) - tho.r0(b))));
    for f in 0..6 {
        let q = |b: usize| Q::from_slice(&qtg[(f * n + b) * 4..(f * n + b) * 4 + 4]);
        let xc: Vec<Q> = (0..n).map(|b| q_the_gioi_thuan(xoay_nghi(&ca.bk, b), q(b))).collect();
        let xt: Vec<Q> = (0..n).map(|b| q_the_gioi_thuan(tho.r0(b), q(b))).collect();
        nt = xt.iter().fold(nt, |a, x| a.max((x.length() - 1.0).abs()));
        let w0 = fk(&ca.kd.cha, &ca.kd.nghi, &(0..n).map(|b| q_the_gioi_thuan(rot(&ca.kd.nghi[b]), q(b))).collect::<Vec<_>>(), &vec![V3::ZERO; n]);
        let wc = fk(&tho.cha, &tho.nghi, &xc, &vec![V3::ZERO; n]);
        let wt = fk(&tho.cha, &tho.nghi, &xt, &vec![V3::ZERO; n]);
        for b in 0..n {
            ec = ec.max(lech_v(wc[b].w_axis.truncate(), w0[b].w_axis.truncate())).max(goc(wc[b].y_axis.truncate(), w0[b].y_axis.truncate()));
            et = et.max(lech_v(wt[b].w_axis.truncate(), w0[b].w_axis.truncate())).max(goc(wt[b].y_axis.truncate(), w0[b].y_axis.truncate()));
        }
    }
    println!("trực chuẩn: |R0_chuan − R0_f32| max {dr:e}; lệch golden với R0 chuẩn {ec:e}, với R0 thô {et:e}; |q|−1 nếu R0 thô {nt:e}");
    assert!(dr < 1e-6 && ec < 1e-5);
    // Thiếu xương BẮT BUỘC: bỏ hips khỏi bảng VRM → ThieuXuong([Hips]).
    let vrm: Vec<_> = ca.vrm.iter().copied().filter(|(t, _)| *t != TenVrm::Hips).collect();
    let bk = BoKhung::moi(ca.bk.xuong.clone(), vrm).unwrap();
    assert_eq!(bat(&bk, TenVrm::Hips), Err(LoiDong::ThieuXuong(vec![TenVrm::Hips])));
    assert_eq!(can(&bk, &[TenVrm::Spine, TenVrm::Hips], "x"), Err(LoiDong::ThieuXuong(vec![TenVrm::Hips])));
}
