//! Test DA-1.4 (tâm xoay tối ưu, bản thô): tâm vùng trộn trên trục ống, ống cứng → tâm = đỉnh, tất định,
//! bất biến khi tịnh tiến/xoay cả lưới, thời gian trên ống giả 1220 đỉnh. `-- --nocapture` để xem số đo.

use std::time::Instant;
use xuong_da::gia;
use xuong_da::kieu::*;
use xuong_kieu::kieu::{DMat4, DQuat, DVec3};

/// Đỉnh nghe ≥ 2 xương.
fn tron(nv: &NhanVat, i: usize) -> bool {
    nv.da.as_ref().unwrap().hang(i).0.len() >= 2
}

/// (1) Ống 2/3 xương: tâm đỉnh vùng trộn nằm trên trục ≤ 1 mm và gần khớp.
#[test]
fn tam_vung_tron_tren_truc() {
    for nv in [gia::ong_2_xuong(), gia::ong_3_xuong()] {
        let tx = tinh_tam(&nv, SIGMA_MAC_DINH);
        let l = gia::DAI / nv.khung.so_xuong() as f32;
        let (mut truc, mut khop, mut dem) = (0.0f32, 0.0f32, 0);
        for i in (0..nv.dinh.len()).filter(|&i| tron(&nv, i)) {
            let c = tx.tam[i];
            assert!(tx.co_tam[i]);
            truc = truc.max(Vec3::new(0.0, c.y - gia::CAO, c.z).length());
            let xj = (nv.dinh[i].x / l).round() * l;
            khop = khop.max((c.x - xj).abs());
            dem += 1;
        }
        println!("{}: {dem} đỉnh trộn, cách trục lớn nhất {:.3e} m, cách khớp (x) lớn nhất {khop:.4} m", nv.ten, truc);
        assert!(dem > 0 && truc <= 1e-3, "cách trục {truc}");
        assert!(khop <= gia::NUA_TRON, "tâm xa khớp {khop}");
    }
}

/// (2) Ống cứng 0/1 → mọi tâm = đỉnh (trùng bit), co_tam = true; đỉnh 1 xương ở ống trộn cũng vậy.
#[test]
fn mot_xuong_tam_la_dinh() {
    for n in [1usize, 2, 3] {
        let nv = gia::ong_cung(n);
        let tx = tinh_tam(&nv, SIGMA_MAC_DINH);
        assert_eq!(tx.tam, nv.dinh);
        assert!(tx.co_tam.iter().all(|&c| c));
    }
    let nv = gia::ong_2_xuong();
    let tx = tinh_tam(&nv, SIGMA_MAC_DINH);
    assert!((0..nv.dinh.len()).filter(|&i| !tron(&nv, i)).all(|i| tx.tam[i] == nv.dinh[i] && tx.co_tam[i]));
    // Không da → tâm = đỉnh, co_tam = false.
    let mut khong = nv.clone();
    khong.da = None;
    let tk = tinh_tam(&khong, SIGMA_MAC_DINH);
    assert_eq!(tk.tam, nv.dinh);
    assert!(tk.co_tam.iter().all(|&c| !c));
}

/// (3) Tất định: hai lần chạy trùng từng bit.
#[test]
fn tat_dinh() {
    let nv = gia::ong_3_xuong();
    let (a, b) = (tinh_tam(&nv, SIGMA_MAC_DINH), tinh_tam(&nv, SIGMA_MAC_DINH));
    assert!(a.tam.iter().zip(&b.tam).all(|(p, q)| p.to_array().map(f32::to_bits) == q.to_array().map(f32::to_bits)));
    assert_eq!(a.co_tam, b.co_tam);
}

/// (4) Biến đổi cứng cả lưới → tâm biến đổi theo, lệch ≤ 1e-5 m.
#[test]
fn bat_bien_bien_doi_cung() {
    let nv = gia::ong_2_xuong();
    let goc = tinh_tam(&nv, SIGMA_MAC_DINH);
    let mut lon = 0.0f64;
    for hat in 0..4u64 {
        let m = if hat == 0 {
            DMat4::from_translation(DVec3::new(0.3, -0.2, 0.5))
        } else {
            gia::bien_doi_cung(1, hat)[0] * DMat4::from_quat(DQuat::from_rotation_y(0.7))
        };
        let mut moi = nv.clone();
        moi.dinh = nv.dinh.iter().map(|p| m.transform_point3(p.as_dvec3()).as_vec3()).collect();
        let tx = tinh_tam(&moi, SIGMA_MAC_DINH);
        for (c, c0) in tx.tam.iter().zip(&goc.tam) {
            lon = lon.max((c.as_dvec3() - m.transform_point3(c0.as_dvec3())).length());
        }
        assert_eq!(tx.co_tam, goc.co_tam);
    }
    println!("bất biến tịnh tiến/xoay: lệch lớn nhất {lon:e} m");
    assert!(lon <= 1e-5, "lệch {lon:e}");
}

/// (5) Thời gian bản thô trên ống giả 1220 đỉnh (chỉ in, không chặn).
#[test]
fn thoi_gian_ban_tho() {
    let nv = gia::ong_2_xuong();
    assert_eq!(nv.dinh.len(), 1220);
    let t = Instant::now();
    let tx = tinh_tam(&nv, SIGMA_MAC_DINH);
    println!("bản thô: {} đỉnh × {} tam giác: {:.1} ms", nv.dinh.len(), nv.tam.len(), t.elapsed().as_secs_f64() * 1e3);
    assert_eq!(tx.so_dinh(), 1220);
}
