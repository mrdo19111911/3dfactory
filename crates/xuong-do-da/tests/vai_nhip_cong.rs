//! Đợt 13: tư thế ỨNG VIÊN `vai_150` có nhịp vai–cánh tay 2:1 (`tu_the_chuan::vai_nhip`, cổng CHƯA dùng).
//! Test thường (Antonia golden): góc đòn/cánh tay trong bảng giới hạn (định nghĩa chép từ `xuong-dong`), nâng tổng
//! 150° ± 0,5°, đối xứng gương, capsule đòn/cánh tay/thân không xuyên (cặp hở lúc nghỉ phải còn hở).
//! Test `#[ignore]` `vai_nhip_o_cong`: ô `vai_150` L/R, tư thế CŨ vs ỨNG VIÊN, cho #14/#16/#17 — mọi chỉ số theo thước
//! cổng (k = 6, LBS), ngưỡng P của ô; mức N chỉ để tham khảo (nền v5 đo ở tư thế cũ). Mỗi `DO` một dòng.
//! Chạy: `cargo test -p xuong-do-da --release --test vai_nhip_cong -- --include-ignored --nocapture --test-threads=1`.

mod chung_cong;

use chung_cong::{antonia, lbs};
use xuong_do_da::cong::ban_kinh_vung::ti_le_co;
use xuong_do_da::cong::cat::cat_nhan_vat;
use xuong_do_da::cong::{chuan_bi_vung, do_mot_o, gan_tu_the};
use xuong_do_da::kieu::{CapCong, VungKhop};
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nhan_mm};
use xuong_do_da::tu_the_chuan::vai_nhip::{do_goc_vai, vai_nhip, vai_nhip_nv, GocVai};
use xuong_do_da::tu_the_chuan::{tu_the, CachVai, TuTheChuan};
use xuong_kieu::kieu::*;
use TenVrm as V;

fn goc(nv: &NhanVat, tt: &TuTheChuan) -> [GocVai; 2] {
    [false, true].map(|p| do_goc_vai(&nv.khung, tt, p).unwrap())
}

fn cu(nv: &NhanVat, ten: &str) -> TuTheChuan {
    let mut t = tu_the(&nv.khung, ten, CachVai::KhongChiaDon).unwrap();
    t.tu_the.hinh = vec![0.0; nv.hinh.len()];
    t
}

#[test]
fn goc_trong_gioi_han_va_nang_150() {
    let nv = antonia();
    for (ten, tt) in [("cu vai_150", cu(&nv, "vai_150")), ("cu vai_90", cu(&nv, "vai_90")), ("nhip 150", vai_nhip(&nv.khung, 150.0).unwrap()),
                      ("nhip 90 (chi in)", vai_nhip(&nv.khung, 90.0).unwrap())] {
        for (p, g) in goc(&nv, &tt).iter().enumerate() {
            println!("GOC {ten:16} {} | nang {:.2} | don [xoan gap dang] {:.1?} | tay {:.1?} | vuot bang {:.2}", ["L", "R"][p], g.nang_do, g.don, g.tay, g.vuot_do(p == 1));
        }
    }
    let tt = vai_nhip(&nv.khung, 150.0).unwrap();
    for (p, g) in goc(&nv, &tt).iter().enumerate() {
        assert!((g.nang_do - 150.0).abs() <= 0.5, "nâng {}", g.nang_do);
        assert_eq!(g.vuot_do(p == 1), 0.0, "vượt bảng {g:?}");
        // cánh tay quay quanh trục ⟂ hướng của nó: xoắn ≈ 0, độ lớn swing = 150 − E0 − phần đòn.
        assert!(g.tay[0].abs() < 1.0 && ((g.tay[1].hypot(g.tay[2])) - 75.4).abs() < 1.0, "{g:?}");
        // đòn quay 37,7° quanh trục dạng tay (không trùng trục gập của đòn) → bảng tách thành nâng ~34° + xoắn ~15°.
        assert!(g.don[1] > 30.0 && g.don[1] < 40.0, "đòn nâng {g:?}");
    }
}

#[test]
fn doi_xung_guong() {
    let nv = antonia();
    let tt = vai_nhip(&nv.khung, 150.0).unwrap();
    let [l, r] = goc(&nv, &tt);
    assert!((l.nang_do - r.nang_do).abs() < 0.1);
    for (a, b) in [(l.don, r.don), (l.tay, r.tay)] {
        assert!((a[0] + b[0]).abs() < 0.5 && (a[1] - b[1]).abs() < 0.5 && (a[2] - b[2]).abs() < 0.5, "{a:?} {b:?}");
    }
    let mut m = Vec::new();
    the_gioi(&nv.khung, &tt.tu_the, &mut m);
    for t in [V::LeftShoulder, V::LeftUpperArm, V::LeftLowerArm, V::LeftHand] {
        let (a, b) = (nv.khung.vrm_xuong(t).unwrap(), nv.khung.vrm_xuong(t.doi_ben()).unwrap());
        let (pa, pb) = (m[a].w_axis.truncate(), m[b].w_axis.truncate());
        let lech = (pa * Vec3::new(-1.0, 1.0, 1.0) - pb).length();
        println!("GUONG {} lech {:.3} mm", t.ten(), lech * 1000.0);
        assert!(lech < 2e-3, "{} lệch gương {lech}", t.ten());
    }
}

/// Đoạn xương (đầu, đuôi) thế giới; đuôi = đầu con VRM `con` hoặc đầu + trục Y · dài.
fn doan(nv: &NhanVat, m: &[Mat4], t: V, con: Option<V>) -> (Vec3, Vec3) {
    let i = nv.khung.vrm_xuong(t).unwrap();
    let a = m[i].w_axis.truncate();
    let b = con.and_then(|c| nv.khung.vrm_xuong(c)).map(|c| m[c].w_axis.truncate())
        .unwrap_or(a + m[i].y_axis.truncate().normalize() * nv.khung.xuong[i].dai);
    (a, b)
}

/// Khoảng cách hai đoạn (lấy mẫu dày, đủ cho kiểm mm).
fn kc_doan((a, b): (Vec3, Vec3), (c, d): (Vec3, Vec3)) -> f32 {
    let n = 64;
    let p = |x: Vec3, y: Vec3, s: usize| x + (y - x) * (s as f32 / n as f32);
    let mut best = f32::MAX;
    for i in 0..=n {
        let q = p(a, b, i);
        let (u, l2) = (d - c, (d - c).length_squared().max(1e-12));
        best = best.min((c + u * ((q - c).dot(u) / l2).clamp(0.0, 1.0) - q).length());
    }
    best
}

/// Bán kính capsule = trung vị khoảng cách tới đoạn nghỉ của các đỉnh có trọng số lớn nhất trên xương.
fn ban_kinh(nv: &NhanVat, i: usize, (a, b): (Vec3, Vec3)) -> f32 {
    let da = nv.da.as_ref().unwrap();
    let mut d: Vec<f32> = (0..da.so_dinh()).filter(|&v| {
        let (x, w) = da.hang(v);
        x.iter().zip(w).max_by(|p, q| p.1.total_cmp(q.1)).is_some_and(|(&xx, _)| xx as usize == i)
    }).map(|v| kc_doan((nv.dinh[v], nv.dinh[v]), (a, b))).collect();
    d.sort_by(f32::total_cmp);
    d.get(d.len() / 2).copied().unwrap_or(0.0)
}

#[test]
fn capsule_khong_xuyen() {
    let nv = antonia();
    let nghi: Vec<Mat4> = nv.khung.xuong.iter().map(|x| x.nghi).collect();
    let chi: [(V, Option<V>); 2] = [(V::LeftShoulder, Some(V::LeftUpperArm)), (V::LeftUpperArm, Some(V::LeftLowerArm))];
    let than: [(V, Option<V>); 5] = [(V::Spine, Some(V::Chest)), (V::Chest, Some(V::UpperChest)), (V::UpperChest, Some(V::Neck)),
                                      (V::Neck, Some(V::Head)), (V::Head, None)];
    let tt = vai_nhip(&nv.khung, 150.0).unwrap();
    let mut m = Vec::new();
    the_gioi(&nv.khung, &tt.tu_the, &mut m);
    for phai in [false, true] {
        let b = |t: V| if phai && t.ben().is_some() { t.doi_ben() } else { t };
        for &(tc, cc) in &chi {
            for &(tt_, ct) in &than {
                if tc == V::LeftShoulder && tt_ == V::UpperChest {
                    continue; // khớp ức–đòn: dính nhau theo cấu trúc
                }
                let (dc, dt) = (doan(&nv, &nghi, b(tc), cc.map(b)), doan(&nv, &nghi, tt_, ct));
                let r = ban_kinh(&nv, nv.khung.vrm_xuong(b(tc)).unwrap(), dc) + ban_kinh(&nv, nv.khung.vrm_xuong(tt_).unwrap(), dt);
                let ho0 = kc_doan(dc, dt) - r;
                let ho1 = kc_doan(doan(&nv, &m, b(tc), cc.map(b)), doan(&nv, &m, tt_, ct)) - r;
                println!("CAP {} - {} | ho nghi {:+.1} mm -> nhip 150 {:+.1} mm", b(tc).ten(), tt_.ten(), ho0 * 1e3, ho1 * 1e3);
                assert!(ho0 < 0.0 || ho1 >= 0.0, "{} xuyên {}", b(tc).ten(), tt_.ten());
            }
        }
    }
}

#[test]
#[ignore = "nặng: --release -- --include-ignored --nocapture"]
fn vai_nhip_o_cong() {
    let goc = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let cau_hinh: [(&str, NhanVat); 3] = [
        ("#14", xuong_phu::cau_hinh::them_mac_dinh(&goc).unwrap()),
        ("#16", xuong_phu::cau_hinh_16::them_theo_16(&goc, &xuong_phu::cau_hinh_16::DE_XUAT_16).unwrap()),
        ("#17", xuong_phu::cau_hinh_17::them_theo_17(&goc, &xuong_phu::cau_hinh_17::DE_XUAT_17).unwrap()),
    ];
    for (ten, nv) in &cau_hinh {
        let nv = cat_nhan_vat(nv, 6);
        let s = ti_le_co(&nv.dinh);
        for (tt_ten, tt) in [("cu", cu(&nv, "vai_150")), ("nhip", vai_nhip_nv(&nv, 150.0).unwrap())] {
            let (dinh, tg, mt) = gan_tu_the(&nv, lbs(&nv).as_ref(), &phu, &tt).unwrap();
            for phai in [false, true] {
                let i = nv.khung.vrm_xuong(if phai { V::RightUpperArm } else { V::LeftUpperArm }).unwrap();
                let c = do_mot_o(&nv, &chuan_bi_vung(&nv, &VungKhop::moi(i)), &mt, &tg, &dinh);
                let vrm = if phai { "rightUpperArm" } else { "leftUpperArm" };
                let [p, n] = [CapCong::P, CapCong::N].map(|cap| kiem(&c, &nhan_mm(&nguong_o_voi(BoNen::V5, "vai_150", vrm, cap), s)));
                println!("DO {ten} {tt_ten:4} {} | V {:.3} r {:.3} lat {} xuyen {} nep {} gian2 {} bep {} cmax {:.2} cmin {:.3} loi {:.2} lom {:.2} | P {} {p:?} | N(tham khao) {} {n:?}",
                         ["L", "R"][phai as usize], c.v_v0, c.r_r0, c.lat, c.xuyen_them, c.nep_moi, c.gian2, c.bep05, c.canh_max, c.canh_min,
                         c.loi_mm, c.lom_mm, if p.is_empty() { "DAT" } else { "TRUOT" }, if n.is_empty() { "DAT" } else { "TRUOT" });
            }
        }
    }
}
