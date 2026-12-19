//! Test khung DA-1.1: LBS = biến đổi cứng trên ống 1 xương/đỉnh, nghỉ = đứng yên, tao() cả ba cách,
//! dữ liệu giả hợp lệ, cùng vài kiểm nhỏ cho các module thân tạm (không panic, đúng cỡ).

use xuong_da::gia;
use xuong_da::kieu::*;
use xuong_kieu::kieu::{DMat4, Quat};

fn lech_max(a: &[Vec3], b: &[xuong_kieu::kieu::DVec3]) -> f64 {
    a.iter().zip(b).map(|(p, q)| (p.as_dvec3() - *q).length()).fold(0.0, f64::max)
}

fn chay(g: &dyn GanDa, ma: &[Mat4], dinh: &[Vec3]) -> Vec<Vec3> {
    let mut ra = vec![Vec3::ZERO; dinh.len()];
    g.gan(ma, dinh, &mut ra);
    ra
}

/// TIÊU CHUẨN PASS DA-1.1: ống cứng, mỗi xương một biến đổi cứng bất kỳ → LBS lệch đáp số ≤ 1e-6 m.
#[test]
fn lbs_bang_bien_doi_cung() {
    for n in [1usize, 2, 3] {
        let nv = gia::ong_cung(n);
        let mut g = GanLbs::default();
        g.chuan_bi(&nv);
        for hat in 0..20u64 {
            let tg = gia::bien_doi_cung(n, hat);
            let ma = gia::ma_tran_da_tu(&nv.khung, &tg);
            let lech = lech_max(&chay(&g, &ma, &nv.dinh), &gia::dap_so(&nv, &tg));
            assert!(lech <= 1e-6, "n={n} hạt={hat}: lệch {lech:e} m");
        }
    }
}

/// Ống trộn: LBS f32 khớp đáp số f64 (ngưỡng lỏng hơn vì cộng nhiều ma trận).
#[test]
fn lbs_tron_khop_dap_so() {
    for nv in [gia::ong_2_xuong(), gia::ong_3_xuong()] {
        let mut g = GanLbs::default();
        g.chuan_bi(&nv);
        let tg = gia::bien_doi_cung(nv.khung.so_xuong(), 7);
        let ma = gia::ma_tran_da_tu(&nv.khung, &tg);
        let lech = lech_max(&chay(&g, &ma, &nv.dinh), &gia::dap_so(&nv, &tg));
        assert!(lech <= 2e-6, "{}: lệch {lech:e}", nv.ten);
    }
}

/// Tư thế nghỉ (ma trận đơn vị): cứng → trùng từng bit; trộn → ≤ 1e-7.
#[test]
fn nghi_dung_yen() {
    for (nv, nguong) in [(gia::ong_cung(3), 0.0f32), (gia::ong_2_xuong(), 1e-7), (gia::ong_3_xuong(), 1e-7)] {
        let ma = vec![Mat4::IDENTITY; nv.khung.so_xuong()];
        let mut g = GanLbs::default();
        g.chuan_bi(&nv);
        let ra = chay(&g, &ma, &nv.dinh);
        let lech = ra.iter().zip(&nv.dinh).map(|(a, b)| (*a - *b).abs().max_element()).fold(0.0, f32::max);
        assert!(lech <= nguong, "{}: lệch {lech:e}", nv.ten);
    }
    // Ma trận nghỉ dựng từ ma_tran_da_tu(W = nghi) cũng phải ≈ đơn vị.
    let nv = gia::ong_cung(2);
    let tg: Vec<DMat4> = nv.khung.xuong.iter().map(|x| x.nghi.as_dmat4()).collect();
    let ma = gia::ma_tran_da_tu(&nv.khung, &tg);
    let ra = chay(&GanLbs { da: nv.da.clone().unwrap() }, &ma, &nv.dinh);
    assert!(ra.iter().zip(&nv.dinh).all(|(a, b)| (*a - *b).length() <= 1e-7));
}

/// tao() cả ba cách: object-safe, chạy không panic, đúng cỡ. Cor còn thân tạm = LBS; Dqs đã có thân thật
/// nên chỉ đòi: cùng MỘT biến đổi cứng cho mọi xương → Lbs/Dqs/Cor trùng nhau ≤ 1e-5.
#[test]
fn tao_ca_ba_cach() {
    let nv = gia::ong_3_xuong();
    let ma = gia::ma_tran_da_tu(&nv.khung, &gia::bien_doi_cung(3, 1));
    let m = Mat4::from_rotation_translation(Quat::from_euler(glam::EulerRot::XYZ, 0.4, -0.9, 1.3), Vec3::new(0.2, -0.1, 0.3));
    let chung = vec![m; nv.khung.so_xuong()];
    let mut lbs = tao(CachGan::Lbs);
    lbs.chuan_bi(&nv);
    let chuan_chung = chay(lbs.as_ref(), &chung, &nv.dinh);
    for cach in [CachGan::Lbs, CachGan::Dqs, CachGan::Cor] {
        let mut g: Box<dyn GanDa> = tao(cach);
        g.chuan_bi(&nv);
        let ra = chay(g.as_ref(), &ma, &nv.dinh);
        assert_eq!(ra.len(), nv.dinh.len());
        assert!(ra.iter().all(|p| p.is_finite()), "{cach:?} ra NaN");
        // (Cor đã có thân thật ở DA-1.6 — không còn bằng LBS khi xương khác nhau; test đúng ở tests/cor.rs.)
        let rc = chay(g.as_ref(), &chung, &nv.dinh);
        let lech = rc.iter().zip(&chuan_chung).map(|(a, b)| (*a - *b).length()).fold(0.0f32, f32::max);
        assert!(lech <= 1e-5, "{cach:?}: cùng biến đổi cứng lệch LBS {lech:e}");
    }
    // Chưa chuẩn bị / nhân vật không da: đỉnh đứng yên, không panic.
    let g = tao(CachGan::Cor);
    assert_eq!(chay(g.as_ref(), &ma, &nv.dinh), nv.dinh);
}

/// Dữ liệu giả hợp lệ: Σw = 1 ± 1e-5, chỉ số xương hợp lệ, cha < con, giảm dần, đúng cỡ.
#[test]
fn du_lieu_gia_hop_le() {
    for nv in [gia::ong_2_xuong(), gia::ong_3_xuong(), gia::ong_cung(2), gia::ong_cung(3)] {
        gia::kiem_gia(&nv).unwrap_or_else(|e| panic!("{}: {e}", nv.ten));
        assert_eq!(nv.dinh.len(), gia::SO_VONG * gia::SO_TANG);
        assert_eq!(nv.tam.len(), 2 * gia::SO_VONG * (gia::SO_TANG - 1));
    }
    // Ống trộn thật sự có đỉnh nghe 2 xương; ống cứng chỉ 1.
    assert_eq!(gia::ong_2_xuong().da.unwrap().nhieu_nhat(), 2);
    assert_eq!(gia::ong_cung(3).da.unwrap().nhieu_nhat(), 1);
}

/// Các module phụ: cat_k, chia_khoi, pháp tuyến gather, tâm xoay tạm, đa luồng tạm.
#[test]
fn module_phu_chay_duoc() {
    let nv = gia::ong_3_xuong();
    let (da1, bo) = cat_k(nv.da.as_ref().unwrap(), &nv.khung, 1);
    assert_eq!(da1.nhieu_nhat(), 1);
    // DA-1.7: `cat_k` trả w BỎ (nghĩa gốc) ∈ (0; 0,5]; phần bỏ dồn sang xương cha/con được giữ → không MẤT gì.
    assert!(bo > 0.0 && bo <= 0.5 + 1e-6, "bỏ {bo}");
    let tk = xuong_da::cat_k::cat_k_chi_tiet(nv.da.as_ref().unwrap(), &nv.khung, 1).1;
    assert_eq!((tk.bo_max, tk.mat_max), (bo, 0.0), "{tk:?}");
    assert!((0..da1.so_dinh()).all(|i| (da1.hang(i).1.iter().sum::<f32>() - 1.0).abs() <= 1e-5));
    assert_eq!(cat_k(nv.da.as_ref().unwrap(), &nv.khung, 0).1, 0.0);

    let k = chia_khoi(10, 3);
    assert_eq!(k, vec![0..4, 4..7, 7..10]);
    assert!(chia_khoi(0, 4).is_empty());

    let ke = ke_tam(nv.dinh.len(), &nv.tam);
    let mut phap = vec![Vec3::ZERO; nv.dinh.len()];
    phap_tuyen_gather(&nv.dinh, &nv.tam, &ke, &mut phap);
    for (p, n) in nv.dinh.iter().zip(&phap) {
        let ra_ngoai = Vec3::new(0.0, p.y - gia::CAO, p.z).normalize();
        assert!(n.dot(ra_ngoai) > 0.9, "pháp tuyến không hướng ra ngoài");
    }

    let tx = tinh_tam(&nv, SIGMA_MAC_DINH);
    assert_eq!(tx.so_dinh(), nv.dinh.len());
    assert!(tx.co_tam.iter().all(|&c| c));
    assert_eq!(tinh_tam_nhanh(&nv, SIGMA_MAC_DINH, 4), tx);

    let ma = gia::ma_tran_da_tu(&nv.khung, &gia::bien_doi_cung(3, 3));
    let mut a = vec![Vec3::ZERO; nv.dinh.len()];
    let mut b = a.clone();
    lbs_csr(nv.da.as_ref().unwrap(), &ma, &nv.dinh, &mut a);
    lbs_song_song(nv.da.as_ref().unwrap(), &ma, &nv.dinh, &mut b, 4);
    assert_eq!(a, b);
}
