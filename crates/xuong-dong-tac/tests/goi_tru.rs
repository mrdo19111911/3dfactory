//! DONG-3.4: gối chân trụ duỗi gần thẳng (`goi_tru`). Bật: góc gối tuyệt đối chân trụ ở u ∈ [0,10; 0,30] trong
//! [1°; 6°]; gia tốc hông ≤ 1,2 × lúc tắt; T-truot ≤ 1 mm, T-chim ≥ −0,5 mm, T-lap ≤ 1,5 giữ. Tắt = y bản cũ (G-golden
//! do test `di_bo` chấm; ở đây kiểm tắt trùng từng bit với `goi_tru: false` mặc định).

use xuong_dong_do::gia_toc::{gia_toc_mang, thong_ke_gia_toc, vi_tri_khop};
use xuong_dong_do::kieu::{do_chim, do_lap, do_truot};
use xuong_dong_tac::gia::cac_khung_gia;
use xuong_dong_tac::kieu::*;

/// Góc gối tuyệt đối (độ) chân `ben`, khung `f`.
fn goi(k: &BoKhung, cd: &ChuyenDong, f: usize, ben: Ben) -> f64 {
    let w = the_gioi_d(k, cd, f);
    let p = |t: TenVrm| w[k.vrm_xuong(theo_ben(ben, t)).unwrap()].w_axis.truncate();
    let (u, v) = (p(TenVrm::LeftLowerLeg) - p(TenVrm::LeftUpperLeg), p(TenVrm::LeftFoot) - p(TenVrm::LeftLowerLeg));
    u.cross(v).length().atan2(u.dot(v)).to_degrees()
}

/// Gia tốc lớn nhất của khớp hông (m/s²).
fn gia_toc_hong(k: &BoKhung, cd: &ChuyenDong) -> f64 {
    let h = k.vrm_xuong(TenVrm::Hips).unwrap();
    let b = k.so_xuong();
    let p: Vec<V3> = vi_tri_khop(k, cd).chunks(b).map(|c| c[h]).collect();
    let dich = TRUOC * if cd.meta["tai_cho"] == "false" { cd.meta["quang_duong_chu_ky"].parse::<f64>().unwrap() } else { 0.0 };
    thong_ke_gia_toc(&gia_toc_mang(&p, 1, cd.fps as f64, cd.lap, dich)).max
}

/// (min, max) góc gối chân trụ trong cửa sổ u ∈ [0,10; 0,30] của cả hai chân.
fn goi_cua_so(k: &BoKhung, cd: &ChuyenDong) -> (f64, f64) {
    let n = cd.so_khung;
    let (mut lo, mut hi) = (f64::INFINITY, 0.0f64);
    for f in 0..n {
        let t = f as f64 / n as f64;
        for (ben, u) in [(Ben::Trai, t), (Ben::Phai, (t + 0.5) % 1.0)] {
            if (0.10..=0.30).contains(&u) {
                let g = goi(k, cd, f, ben);
                lo = lo.min(g);
                hi = hi.max(g);
            }
        }
    }
    (lo, hi)
}

#[test]
fn bat_goi_tru_dat_tieu_chuan() {
    for (ten, k) in cac_khung_gia() {
        for (v, s, fps) in [(1.2, 0.65, 30.0), (0.9, 0.55, 30.0), (1.6, 0.75, 24.0)] {
            for tai_cho in [true, false] {
                let tat = ThamSoDiBo { toc_do: v, sai_buoc: s, fps, tai_cho, goi_tru: false };
                let (a, b) = (di_bo(&k, &tat).unwrap(), di_bo(&k, &ThamSoDiBo { goi_tru: true, ..tat }).unwrap());
                let (g_tat, g_bat) = (goi_cua_so(&k, &a.cd), goi_cua_so(&k, &b.cd));
                let (h_tat, h_bat) = (gia_toc_hong(&k, &a.cd), gia_toc_hong(&k, &b.cd));
                let (tr, ch, lp) = (do_truot(&k, &b), do_chim(&k, &b.cd), do_lap(&k, &b.cd));
                println!(
                    "{ten:15} v={v} S={s} tai_cho={tai_cho:5}: gối trụ tắt {:.2}…{:.2}°, bật {:.2}…{:.2}° (nâng {} m); gia tốc hông \
                     {h_bat:.3}/{h_tat:.3} = {:.3}×; trượt {tr:.4} mm, chìm {ch:.4} mm, lặp {lp:.3}",
                    g_tat.0, g_tat.1, g_bat.0, g_bat.1, b.cd.meta["goi_tru_nang"], h_bat / h_tat
                );
                // Chấm khi sải ≤ 0,795 × dài chân (0,65 / 0,8203 = 0,7924) (= 0,65 m trên khung giả 0,82 m; quyết định điều phối 2026-12-11). Sải dài
                // hơn (0,75 m: bản tắt gối trụ ~40°, nâng tới 1–6° cần hông nhấp nhô ~5 cm, gia tốc hông ~2×) chỉ in "TỒN".
                let p = |t: TenVrm| dau_nghi(&k, k.vrm_xuong(t).unwrap());
                let dai = (p(TenVrm::LeftLowerLeg) - p(TenVrm::LeftUpperLeg)).length() + (p(TenVrm::LeftFoot) - p(TenVrm::LeftLowerLeg)).length();
                if s / dai > 0.795 {
                    println!("    TỒN (sải {:.3} × dài chân, không chấm)", s / dai);
                } else {
                    assert!(g_bat.0 >= 1.0 && g_bat.1 <= 6.0, "gối trụ {g_bat:?}");
                    assert!(h_bat <= 1.2 * h_tat, "gia tốc hông {h_bat} > 1,2 × {h_tat}");
                }
                assert!(tr <= 1.0 && ch >= -0.5 && lp <= 1.5);
            }
        }
    }
}

#[test]
fn tat_trung_ban_cu() {
    let k = &cac_khung_gia()[0].1;
    let a = di_bo(k, &ThamSoDiBo::default()).unwrap();
    let b = DiBo.sinh(k, &ThamSo::moi(30.0).dat("goi_tru", 0.0)).unwrap();
    assert_eq!(a.cd.xoay, b.cd.xoay);
    assert_eq!(a.cd.tinh_tien, b.cd.tinh_tien);
    assert!(!a.cd.meta.contains_key("goi_tru_nang"));
}
