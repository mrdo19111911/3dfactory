//! Ca thử tổng hợp cho luật eo/hông (`moc_than_lat.rs`): thân tròn xoay có eo/hông biết trước, vòng cạnh thưa
//! (2,5 cm) và một vòng "răng cưa" (các đỉnh gần ±y nhô lên 8 mm) — đúng kiểu lỗ lấy mẫu đã làm luật lát 5 mm
//! cũ bắt nhầm eo. Luật cắt cạnh phải ra đúng eo/hông; luật cũ (dựng lại ở đây) phải bắt nhầm vòng răng cưa.

use super::lat::{chon_eo_hong, ThietDien};
use glam::DVec3;
use std::f64::consts::TAU;

const SO_GOC: usize = 16;
const BUOC_VONG: f64 = 0.025;
const EO: f64 = 1.15;
const HONG: f64 = 0.87;
/// Vòng răng cưa (chỉ số vòng) — nằm giữa khớp háng giả (0,95) và eo, xa eo hơn 10 cm.
const VONG_RANG: usize = 21;

fn ban_kinh(z: f64) -> f64 {
    let g = |c: f64, s: f64| (-((z - c) / s).powi(2)).exp();
    0.15 - 0.03 * g(EO, 0.07) + 0.035 * g(HONG, 0.06)
}

/// Lưới tròn xoay: vòng k ở z = 0,501 + 0,025·k, SO_GOC đỉnh/vòng, tứ giác chia hai tam giác.
fn luoi() -> (Vec<DVec3>, Vec<[u32; 3]>) {
    let so_vong = 37;
    let mut p = Vec::new();
    for k in 0..so_vong {
        for a in 0..SO_GOC {
            let t = TAU * a as f64 / SO_GOC as f64;
            let mut z = 0.501 + BUOC_VONG * k as f64;
            if k == VONG_RANG && t.cos().abs() < 0.5 {
                z += 0.008;
            }
            let r = ban_kinh(z);
            p.push(DVec3::new(r * t.cos(), r * t.sin(), z));
        }
    }
    let id = |k: usize, a: usize| (k * SO_GOC + a % SO_GOC) as u32;
    let mut tam = Vec::new();
    for k in 0..so_vong - 1 {
        for a in 0..SO_GOC {
            tam.push([id(k, a), id(k, a + 1), id(k + 1, a + 1)]);
            tam.push([id(k, a), id(k + 1, a + 1), id(k + 1, a)]);
        }
    }
    (p, tam)
}

/// Luật cũ: lát 5 mm, bề rộng = max |x| của ĐỈNH trong lát; trả z tâm lát hẹp nhất trong [z0, z1).
fn luat_cu_eo(p: &[DVec3], z0: f64, z1: f64) -> f64 {
    let so = ((z1 - z0) / 0.005) as usize;
    let mut r = vec![-1.0f64; so];
    for q in p.iter().filter(|q| q.z >= z0 && q.z < z1) {
        let o = &mut r[((q.z - z0) / 0.005) as usize];
        *o = o.max(q.x.abs());
    }
    let (s, _) = r.iter().enumerate().filter(|(_, w)| **w >= 0.0).min_by(|a, b| a.1.total_cmp(b.1)).unwrap();
    z0 + (s as f64 + 0.5) * 0.005
}

#[test]
fn tong_hop_khong_bat_khe_vong_canh() {
    let (p, tam) = luoi();
    let cao = 1.7;
    let (z_duoi, z_hang, z_nguc) = (0.70, 0.95, 1.30);
    let cu = luat_cu_eo(&p, z_hang, z_nguc);
    println!("luật cũ (lát 5 mm đếm đỉnh): eo z {cu:.3}  (đúng {EO})");
    assert!((cu - EO).abs() > 0.08, "ca thử phải bẫy được luật cũ");

    let td = ThietDien::moi(&p, &tam, |_| true);
    let (eo, hong) = chon_eo_hong(&td, cao, z_duoi, z_hang, z_nguc).unwrap();
    println!("luật mới: eo z {:.3} rộng {:.4} ({} giao), hông z {:.3} rộng {:.4}", eo.z, eo.rong, eo.so, hong.z, hong.rong);
    assert!((eo.z - EO).abs() <= BUOC_VONG, "eo {}", eo.z);
    assert!((hong.z - HONG).abs() <= BUOC_VONG, "hong {}", hong.z);
    assert!((eo.rong - ban_kinh(EO)).abs() < 2e-3 && (hong.rong - ban_kinh(HONG)).abs() < 2e-3);
    // Vòng răng cưa không tạo cực tiểu giả: bề rộng cắt tại đó vẫn ≈ bán kính thật.
    let zr = 0.501 + BUOC_VONG * VONG_RANG as f64 + 0.004;
    assert!((td.cat(zr).0 - ban_kinh(zr)).abs() < 3e-3);
}

#[test]
fn loi_khi_muc_xuong_sai_thu_tu_hoac_rong() {
    let (p, tam) = luoi();
    let td = ThietDien::moi(&p, &tam, |_| true);
    assert!(chon_eo_hong(&td, 1.7, 1.0, 0.9, 1.3).is_err());
    let rong = ThietDien::moi(&p, &tam, |_| false);
    assert!(chon_eo_hong(&rong, 1.7, 0.7, 0.95, 1.3).is_err());
}
