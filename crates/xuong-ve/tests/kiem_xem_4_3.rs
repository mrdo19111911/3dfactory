//! KIỂM ĐỘC LẬP XEM-4.3 (nền dải màu, sàn, bóng tiếp xúc). Test của người kiểm. "Ảnh chuẩn ≤ 0,5 %" CHƯA chấm (chờ duyệt).
mod kiem_chung;
use kiem_chung::*;
use xuong_ve::kieu::*;
use xuong_ve::nen::NEN_MOI;
use xuong_ve::thiet_bi::so_loi_gpu;
use xuong_ve::tiep_xuc::{khung_tiep_xuc, CO_TIEP};
use xuong_ve::tong_mau::{ra_8bit, PHOI_SANG_MAC_DINH};

fn hop() -> (Vec3, Vec3) {
    (Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 0.8, 1.0))
}

fn cam(rong: u32, cao: u32) -> MayQuay {
    let mut m = MayQuay::default();
    m.nghieng = 1.2;
    m.ti_le = rong as f32 / cao as f32;
    m.vua_khung(hop());
    m
}

fn den() -> Vec<Den> {
    vec![Den { huong: Vec3::new(-0.2, -1.0, -0.3).normalize(), mau: [1.0; 3], cuong_do: 2.0, bong: false, diem: None, ..Den::default() }]
}

/// Sàn + cầu bán kính 0,2 tâm ở độ cao `cao`.
fn canh(cao: f32, san: bool, nen: Nen) -> Nhieu {
    let vl = VatLieu::Don([0.6; 3]);
    let mut n = Nhieu::moi(vec![(doi(cau(0.2, false), Vec3::new(0.0, cao, 0.0)), vl)], hop(), den());
    n.nen = nen;
    n.san = san;
    n
}

#[test]
fn nen_dai_mau_qua_aces_srgb_khong_vat_va_so_xau() {
    if !co_gpu() {
        return;
    }
    let (r, c) = (64u32, 96u32);
    let m = cam(r, c);
    let (t, d) = ([0.9, 0.4, 0.1], [0.05, 0.1, 0.5]);
    // KHÔNG vật nào: nền vẫn vẽ
    let mut u = Nhieu::moi(vec![], hop(), den());
    u.nen = Nen::DaiMau(t, d);
    let a = ve_nhieu(&mut u, r, c, &m);
    let (tren, duoi) = (diem(&a, 32, 0), diem(&a, 32, c - 1));
    println!("[4.3] nền dải màu: trên {tren:?} (CPU {:?}), dưới {duoi:?} (CPU {:?})", ra_8bit(t, PHOI_SANG_MAC_DINH), ra_8bit(d, PHOI_SANG_MAC_DINH));
    for k in 0..3 {
        assert!((tren[k] as i32 - ra_8bit(t, PHOI_SANG_MAC_DINH)[k] as i32).abs() <= 8, "đầu dải sai");
        assert!((duoi[k] as i32 - ra_8bit(d, PHOI_SANG_MAC_DINH)[k] as i32).abs() <= 8, "cuối dải sai");
    }
    // đơn điệu theo cột (kênh R giảm dần trên → dưới), không nhảy bậc lớn
    let cot: Vec<i32> = (0..c).map(|y| diem(&a, 32, y)[0] as i32).collect();
    assert!(cot.windows(2).all(|w| w[1] <= w[0] + 1), "dải không đơn điệu: {cot:?}");
    assert!(cot.windows(2).all(|w| (w[1] - w[0]).abs() <= 6), "dải nhảy bậc");
    // màu nền hỏng → 0 (đen), không NaN/ảnh lạ; nền đồng nhất theo hàng
    for (ten, nen) in [("NaN", Nen::Phang([f32::NAN; 3])), ("âm", Nen::Phang([-3.0; 3])), ("∞", Nen::Phang([f32::INFINITY; 3]))] {
        let mut u = Nhieu::moi(vec![], hop(), den());
        u.nen = nen;
        let a = ve_nhieu(&mut u, r, c, &m);
        println!("[4.3] nền {ten}: {:?}", diem(&a, 5, 5));
        assert_eq!(diem(&a, 5, 5), [0; 3], "nền {ten} phải thành đen");
    }
    assert!((0..r).all(|x| diem(&a, x, 10) == diem(&a, 0, 10)), "nền phải đồng nhất theo hàng");
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn san_tat_bat_hop_hong_va_bong_tiep_xuc_theo_do_cao() {
    if !co_gpu() {
        return;
    }
    let (r, c) = (480u32, 360u32);
    let m = cam(r, c);
    let nen = NEN_MOI;
    // sàn bật/tắt: sàn thêm điểm; hộp NaN + sàn bật → như tắt sàn, không panic
    let co = ve_nhieu(&mut canh(0.2, true, nen.clone()), r, c, &m);
    let khong = ve_nhieu(&mut canh(0.2, false, nen.clone()), r, c, &m);
    let mut hong = canh(0.2, true, nen.clone());
    hong.hop = (Vec3::NAN, Vec3::ONE);
    let ah = ve_nhieu(&mut hong, r, c, &m);
    println!("[4.3] sàn bật/tắt lệch {} điểm; hộp NaN + sàn lệch tắt sàn {} điểm", lech(&co, &khong, 3).0, lech(&ah, &khong, 3).0);
    assert!(lech(&co, &khong, 3).0 > 5000, "sàn phải phủ một vùng rộng");
    assert_eq!(lech(&ah, &khong, 0).0, 0, "hộp NaN: sàn không được vẽ");
    // bóng tiếp xúc: cầu chạm sàn (đáy y=0, tâm 0,2) tối quanh điểm chạm; cầu lơ lửng (đáy 0,3 > 0,2) thì không
    let ke = |cao: f32| {
        let a = ve_nhieu(&mut canh(cao, true, nen.clone()), r, c, &m);
        // quét dải 1..10 cm ngoài chân cầu về phía máy; điểm xa cùng pha vạch sàn (+0,5 m)
        (1..=10).map(|k| {
            let gan = Vec3::new(0.0, 0.0, 0.2 + k as f32 * 0.01);
            (sang_tai(&a, &m, gan), sang_tai(&a, &m, gan + Vec3::new(0.5, 0.0, 0.0)))
        }).fold((f32::MAX, 0.0f32), |(mn, xa), (g, x)| (mn.min(g / x), xa.max(x)))
    };
    let (t1, _) = ke(0.2);
    let (t2, _) = ke(0.5);
    println!("[4.3] tỉ số sáng nhỏ nhất (cạnh chân/xa): cầu chạm sàn {t1:.3}; cầu lơ lửng 0,5 m {t2:.3}");
    assert!(t1 < 0.98, "cầu chạm sàn phải có bóng tiếp xúc (tối ≥ 2 % ngoài chân): {t1}");
    assert!(t2 > 0.99, "cầu lơ lửng không được có bóng tiếp xúc: {t2}");
    // 0 vật + sàn: không panic, vẫn thấy sàn
    let mut rong = Nhieu::moi(vec![], hop(), den());
    rong.san = true;
    rong.nen = nen.clone();
    let a = ve_nhieu(&mut rong, r, c, &m);
    let mut rong2 = Nhieu::moi(vec![], hop(), den());
    rong2.nen = nen;
    assert!(lech(&a, &ve_nhieu(&mut rong2, r, c, &m), 3).0 > 5000, "sàn phải hiện dù không có vật");
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn khung_tiep_xuc_on_dinh_va_ca_bien() {
    let hop = (Vec3::new(-0.6, 0.0, -0.5), Vec3::new(0.5, 1.0, 0.3));
    let (m0, o) = khung_tiep_xuc(hop).unwrap();
    let mut xau = 0;
    for k in 1..40 {
        let s = Vec3::new(k as f32 * 0.0011, 0.0, k as f32 * 0.0007);
        let (m1, o1) = khung_tiep_xuc((hop.0 + s, hop.1 + s)).unwrap();
        assert_eq!(o, o1);
        let p = Vec3::new(0.2, 0.3, -0.1);
        let d = (m1.project_point3(p) - m0.project_point3(p)).truncate() * (CO_TIEP as f32 * 0.5);
        if (d.x - d.x.round()).abs() > 0.05 || (d.y - d.y.round()).abs() > 0.05 {
            xau += 1;
        }
    }
    println!("[4.3] dời hộp nhỏ: {xau}/39 ca dời lẻ ô");
    assert_eq!(xau, 0, "ảnh tiếp xúc bơi dưới một ô");
    assert!(khung_tiep_xuc((Vec3::ONE, -Vec3::ONE)).is_none() && khung_tiep_xuc((Vec3::NEG_INFINITY, Vec3::INFINITY)).is_none());
    let (_, o_lon) = khung_tiep_xuc((Vec3::splat(-1e4), Vec3::splat(1e4))).unwrap();
    assert!(o_lon.is_finite() && o_lon > 100.0);
    let (m, _) = khung_tiep_xuc((Vec3::splat(0.4), Vec3::splat(0.4))).unwrap();
    assert!(m.to_cols_array().iter().all(|x| x.is_finite()), "hộp suy biến thành điểm");
}
