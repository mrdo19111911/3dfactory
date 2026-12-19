//! Tiện ích chung cho test DONG-5.2 (`tests/tron.rs`) và DONG-5.3 (`tests/chuyen_tiep.rs`): nạp clip đi bộ golden
//! (`vang/dong/di_bo_*`), khoảng chạm suy từ meta pha, so từng bit, gia tốc trong cửa sổ.
#![allow(dead_code)]

use glam::{Quat, Vec3};
use xuong_dong::gia::khung_tu_nghi;
use xuong_dong_do::gia_toc::{gia_toc_mang, vi_tri_khop};
use xuong_dong_tron::kieu::*;

/// (khung, clip) đi bộ golden `ca` (vd "di_bo_p1_tien_chot_sau"): khung dựng từ `vao.khung.*`, clip từ `ra.cd.*`
/// (lặp kín), meta số ghi lại dạng JSON; `tai_cho` suy từ tên ca.
pub fn nap_di(ca: &str) -> (BoKhung, ChuyenDong) {
    let v = xuong_vang::nap::nap("dong", ca).unwrap().unwrap_or_else(|| panic!("thiếu golden vang/dong/{ca}.npz"));
    let g = |s: &str| format!("vao.khung.{s}");
    let ten = v.chuoi(&g("ten")).unwrap();
    let cha: Vec<Option<usize>> = v.i64(&g("cha")).unwrap().iter().map(|&c| (c >= 0).then(|| c as usize)).collect();
    let a = v.f64(&g("nghi")).unwrap();
    let nghi: Vec<M4> = (0..cha.len()).map(|i| M4::from_cols_slice(&a[16 * i..16 * i + 16]).transpose()).collect();
    let dai = v.f64(&g("dai")).unwrap();
    let vt = v.chuoi(&g("vrm_ten")).unwrap();
    let vx = v.i64(&g("vrm_xuong")).unwrap();
    let tv: Vec<(TenVrm, usize)> = vt.iter().zip(&vx).map(|(t, &i)| (TenVrm::tu_ten(t).unwrap(), i as usize)).collect();
    let k = khung_tu_nghi(&ten, &cha, &nghi, &dai, &tv).unwrap();
    let f = v.i64("ra.so_khung").unwrap()[0] as usize;
    let fps = v.f64("ra.fps").unwrap()[0] as f32;
    let mut cd = ChuyenDong::nghi(&k, f, fps, "di_bo");
    cd.xoay = v.quat("ra.cd.xoay").unwrap();
    cd.tinh_tien = v.vec3("ra.cd.tinh_tien").unwrap();
    cd.lap = true;
    for khoa in ["toc_do", "sai_buoc", "ha_hong", "ti_le_cham", "ti_le_phang", "ti_le_dap_got", "quang_duong_chu_ky"] {
        cd.meta.insert(khoa.into(), format!("{}", v.f64(&format!("ra.meta.{khoa}")).unwrap()[0]));
    }
    cd.meta.insert("tai_cho".into(), ca.contains("tai_cho").to_string());
    (k, cd)
}

/// Đọc số meta.
pub fn so(cd: &ChuyenDong, khoa: &str) -> f64 {
    cd.meta[khoa].parse().unwrap()
}

/// Khoảng chạm theo pha như `do_ban_chan` Python: chân trái t = khung/F, chân phải lệch 0,5; gót chạm khi
/// t ≥ 1 − ti_le_dap_got hoặc t < ti_le_phang; đế (dưới khớp ngón) chạm khi t < ti_le_cham. Một khoảng (có thể vắt
/// qua mối lặp) mỗi điểm × bên.
pub fn cham_theo_pha(cd: &ChuyenDong) -> Vec<KhoangCham> {
    let f = cd.so_khung;
    let (c, ph, d) = (so(cd, "ti_le_cham"), so(cd, "ti_le_phang"), so(cd, "ti_le_dap_got"));
    let mut ra = Vec::new();
    for (ben, lech) in [(Ben::Trai, 0.0), (Ben::Phai, 0.5)] {
        let pha = |k: usize| (k as f64 / f as f64 + lech).rem_euclid(1.0);
        let got = |k: usize| pha(k) >= 1.0 - d - 1e-9 || pha(k) < ph - 1e-9;
        let de = |k: usize| pha(k) < c - 1e-9;
        for (ten, chon) in [(DIEM_GOT, &got as &dyn Fn(usize) -> bool), (DIEM_DE, &de)] {
            let tu = (0..f).find(|&k| chon(k) && !chon((k + f - 1) % f)).unwrap();
            let den = (0..f).map(|i| (tu + i) % f).take_while(|&k| chon(k)).last().unwrap();
            ra.push(KhoangCham { ben, diem: ten, tu, den });
        }
    }
    ra
}

/// So từng bit xoay + tịnh tiến + nút gạt + đầu mục.
pub fn bang_bit(a: &ChuyenDong, b: &ChuyenDong) {
    assert_eq!((a.so_khung, a.so_xuong, a.fps.to_bits(), a.lap), (b.so_khung, b.so_xuong, b.fps.to_bits(), b.lap));
    let bit_q = |q: &Quat| q.to_array().map(f32::to_bits);
    let bit_v = |v: &Vec3| v.to_array().map(f32::to_bits);
    assert!(a.xoay.iter().zip(&b.xoay).all(|(x, y)| bit_q(x) == bit_q(y)), "xoay khác bit");
    assert!(a.tinh_tien.iter().zip(&b.tinh_tien).all(|(x, y)| bit_v(x) == bit_v(y)), "tịnh tiến khác bit");
    assert_eq!(a.hinh, b.hinh);
}

/// Sai lệch lớn nhất (xoay: |q − ±q'|, tịnh tiến: m) giữa khung `fa` của a và khung `fb` của b, mọi xương.
pub fn lech_khung(a: &ChuyenDong, fa: usize, b: &ChuyenDong, fb: usize) -> f64 {
    (0..a.so_xuong.min(b.so_xuong))
        .map(|x| {
            let (qa, qb) = (a.xoay[a.o(fa, x)].as_dquat(), b.xoay[b.o(fb, x)].as_dquat());
            let dq = (qa - qb).length().min((qa + qb).length());
            dq.max((a.tinh_tien[a.o(fa, x)] - b.tinh_tien[b.o(fb, x)]).length() as f64)
        })
        .fold(0.0, f64::max)
}

/// Gia tốc khớp lớn nhất (m/s²) trong các khung [tu, den] của clip KHÔNG lặp (FK f64, sai phân bậc 2).
pub fn gia_toc_cua_so(k: &BoKhung, cd: &ChuyenDong, tu: usize, den: usize) -> f64 {
    let p = vi_tri_khop(k, cd);
    let g = gia_toc_mang(&p, k.so_xuong(), cd.fps as f64, false, V3::ZERO);
    let nb = k.so_xuong();
    (tu.max(g.khung_dau)..=den.min(cd.so_khung - 2))
        .flat_map(|f| g.a[(f - g.khung_dau) * nb..(f - g.khung_dau + 1) * nb].iter().copied())
        .fold(0.0, f64::max)
}
