//! DONG-1.3: nhịp vai – xương đòn (`goc_don`, `dat_canh_tay`). Tính chất (giơ 150°: hướng cánh tay = q_tg) +
//! so golden TẠM `vang/dong/vai_chot_sau.npz` (test hậu tố `_chot_sau`).

use xuong_dong::gia::{khung_gia, khung_tu_nghi};
use xuong_dong::kieu::*;
use xuong_dong::xoay_tg::{fk_thuan, KhungD};
use xuong_dong::xuong_don::{dat_canh_tay_thuan, DON_TOI_DA, MEM_VAI as MEM, NGUONG_VAI as NG, PHAN_DON as PD};
use xuong_vang::kieu::Vang;

fn nap() -> Vang {
    xuong_vang::nap::nap("dong", "vai_chot_sau").unwrap().expect("thiếu golden vang/dong/vai_chot_sau.npz")
}

#[test]
fn goc_don_tinh_chat() {
    assert_eq!(goc_don(0.3, 0.2), 0.0);
    assert_eq!(goc_don(NG, NG), 0.0);
    assert!(goc_don(2.5, 0.6) > goc_don(2.0, 0.6) && goc_don(2.0, 0.6) > 0.0);
    assert!(goc_don(1e3, 0.0) == DON_TOI_DA);
}

/// Giơ tay 150° (từ buông thẳng, trong mặt phẳng ngang–lên): hướng cánh tay cuối = q_tg·d0 trong 0,01°.
#[test]
fn tay_nang_150_huong_dung() {
    let mut m: f64 = 0.0;
    for hat in 0..5u64 {
        let k = khung_gia(hat, true, &[]);
        let mut cd = ChuyenDong::nghi(&k, 1, 30.0, "t");
        for ben in [Ben::Trai, Ben::Phai] {
            let (i_t, i_k) = (bat(&k, theo_ben(ben, TenVrm::LeftUpperArm)).unwrap(), bat(&k, theo_ben(ben, TenVrm::LeftLowerArm)).unwrap());
            let d0 = huong(dau_nghi(&k, i_t), dau_nghi(&k, i_k));
            let g = 150f64.to_radians();
            let q_tg = q_giua(d0, dau_ben(ben) * g.sin() * TRAI - g.cos() * LEN);
            dat_canh_tay(&k, &mut cd, 0, ben, q_tg).unwrap();
            let w = the_gioi_d(&k, &cd, 0);
            let d = huong(w[i_t].w_axis.truncate(), w[i_k].w_axis.truncate());
            m = m.max(d.angle_between(q_tg * d0).to_degrees());
            // Xương đòn có nâng thật.
            let i_d = bat(&k, theo_ben(ben, TenVrm::LeftShoulder)).unwrap();
            assert!(cd.xoay[cd.o(0, i_d)] != glam::Quat::IDENTITY);
        }
    }
    println!("giơ 150°: hướng cánh tay lệch max = {m:e}°");
    assert!(m <= 0.01);
}

#[test]
fn khung_thieu_shoulder_upperarm() {
    let k = khung_gia(1, false, &[TenVrm::LeftShoulder]);
    let mut cd = ChuyenDong::nghi(&k, 1, 30.0, "t");
    let q = q_truc(TRUOC, 1.0);
    dat_canh_tay(&k, &mut cd, 0, Ben::Trai, q).unwrap();
    let mut cd2 = ChuyenDong::nghi(&k, 1, 30.0, "t");
    xoay_the_gioi(&k, &mut cd2, 0, bat(&k, TenVrm::LeftUpperArm).unwrap(), q);
    assert_eq!(cd, cd2, "không có Shoulder → chỉ xoay_the_gioi cánh tay");
    let k2 = khung_gia(1, false, &[TenVrm::RightUpperArm]);
    let mut cd3 = ChuyenDong::nghi(&k2, 1, 30.0, "t");
    assert_eq!(dat_canh_tay(&k2, &mut cd3, 0, Ben::Phai, q), Err(LoiDong::ThieuXuong(vec![TenVrm::RightUpperArm])));
}

// ---------------- golden TẠM ----------------

#[test]
#[ignore = "chờ Python chốt: vai_chot_sau.npz sinh từ _dong_khop md5 caa76a61 (PHAN_DON 0,4, chưa có goc_lan), bản hiện tại b0c0f3ec"]
fn vang_goc_don_chot_sau() {
    let v = nap();
    assert_eq!((PD, NG, MEM), (v.f64("ra.PHAN_DON").unwrap()[0], v.f64("ra.NGUONG_VAI").unwrap()[0], v.f64("ra.MEM_VAI").unwrap()[0]));
    let (a, b, r) = (v.f64("vao.goc_don.goc_nang").unwrap(), v.f64("vao.goc_don.goc_nang_nghi").unwrap(), v.f64("ra.goc_don.ket_qua").unwrap());
    let m = (0..a.len()).map(|i| (goc_don(a[i], b[i]) - r[i]).abs()).fold(0.0, f64::max);
    println!("goc_don: lệch max = {m:e}");
    assert!(m < 1e-9);
}

/// So dat_canh_tay một ca: thuần f64 (quat cục bộ + thế giới) < 1e-9; qua cd f32 vị trí ≤ 2e-5, xoay ≤ 1e-4.
fn so_dat_canh_tay(ca: &str) {
    let v = nap();
    let g = |s: &str| format!("vao.{ca}.khung.{s}");
    let ten = v.chuoi(&g("ten")).unwrap();
    let cha: Vec<Option<usize>> = v.i64(&g("cha")).unwrap().iter().map(|&c| (c >= 0).then(|| c as usize)).collect();
    let a = v.f64(&g("nghi")).unwrap();
    let nghi: Vec<M4> = (0..cha.len()).map(|i| M4::from_cols_slice(&a[16 * i..16 * i + 16]).transpose()).collect();
    let dai = v.f64(&g("dai")).unwrap();
    let tv: Vec<(TenVrm, usize)> = v.chuoi(&g("vrm_ten")).unwrap().iter().zip(v.i64(&g("vrm_xuong")).unwrap())
        .map(|(t, i)| (TenVrm::tu_ten(t).unwrap(), i as usize)).collect();
    let bk = khung_tu_nghi(&ten, &cha, &nghi, &dai, &tv).unwrap();
    let kd = KhungD { cha, nghi };
    let n = kd.nghi.len();
    let qa: Vec<Q> = v.f64(&format!("vao.{ca}.dat_canh_tay.q_tg")).unwrap().chunks(4).map(|c| Q::from_xyzw(c[0], c[1], c[2], c[3])).collect();
    let ra: Vec<Q> = v.f64(&format!("ra.{ca}.dat_canh_tay.xoay")).unwrap().chunks(4).map(|c| Q::from_xyzw(c[0], c[1], c[2], c[3])).collect();
    let (dau, duoi) = (v.f64(&format!("ra.{ca}.dat_canh_tay.the_gioi.dau")).unwrap(), v.f64(&format!("ra.{ca}.dat_canh_tay.the_gioi.duoi")).unwrap());
    let f_so = qa.len() / 2;
    let mut cd = ChuyenDong::nghi(&bk, f_so, 30.0, "vang");
    let (mut m64, mut m32): (f64, f64) = (0.0, 0.0);
    for f in 0..f_so {
        let mut xoay = vec![Q::IDENTITY; n];
        for (j, ben) in [Ben::Trai, Ben::Phai].into_iter().enumerate() {
            for (b, q) in dat_canh_tay_thuan(&kd, |t| tv.iter().find(|(x, _)| *x == t).map(|(_, i)| *i), ben, qa[2 * f + j]).unwrap() {
                xoay[b] = q;
            }
            dat_canh_tay(&bk, &mut cd, f, ben, qa[2 * f + j]).unwrap();
        }
        for b in 0..n {
            m64 = m64.max(glam::DVec4::from(xoay[b] - ra[f * n + b]).abs().max_element());
        }
        for (w, m) in [(fk_thuan(&kd, &xoay, &vec![V3::ZERO; n]), &mut m64), (the_gioi_d(&bk, &cd, f), &mut m32)] {
            for b in 0..n {
                let o = 3 * (f * n + b);
                let p = w[b].w_axis.truncate();
                *m = m.max((p - V3::from_slice(&dau[o..])).abs().max_element());
                *m = m.max((p + w[b].y_axis.truncate() * dai[b] - V3::from_slice(&duoi[o..])).abs().max_element());
            }
        }
    }
    println!("dat_canh_tay {ca}: thuần f64 lệch max = {m64:e}; qua cd f32 {m32:e} m");
    assert!(m64 < 1e-9 && m32 <= 2e-5, "{ca}: {m64:e} / {m32:e}");
}

/// h0_thieu không có Shoulder → không phụ thuộc phần nhịp vai đang sửa.
#[test]
fn vang_dat_canh_tay_khong_don_chot_sau() {
    so_dat_canh_tay("h0_thieu");
}

#[test]
#[ignore = "chờ Python chốt: vai_chot_sau.npz sinh từ _dong_khop md5 caa76a61 (PHAN_DON 0,4, chưa có goc_lan), bản hiện tại b0c0f3ec"]
fn vang_dat_canh_tay_co_don_chot_sau() {
    so_dat_canh_tay("h0_ngon");
    so_dat_canh_tay("h1_ngon");
}
