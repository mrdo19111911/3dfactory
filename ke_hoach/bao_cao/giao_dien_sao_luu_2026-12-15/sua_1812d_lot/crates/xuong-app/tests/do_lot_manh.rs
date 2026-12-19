//! Luật mảnh của đồ lót (`src/ghep/do_lot_manh.rs`): mảnh bị áo ngoài che quá nửa số đỉnh thì ẩn cả mảnh; dây chạm thân (≤ 5 mm) đi theo thân.
use std::path::PathBuf;
use std::sync::Arc;
use xuong_app::ghep::do_lot::manh::{chia_manh, loc, GAN_NOI, NGUONG_CHE};
use xuong_app::ghep::do_lot::DoLot;
use xuong_kieu::kieu::{MayHinhNguoi, NhanVat, TuyChonDung, Vec3};
use xuong_nguon::{doc_ncm, kieu::MayHinh};

/// Dải `n` ô vuông (cạnh 1 cm) bắt đầu ở `o`, thêm vào `vt`/`tam`: hàng trên rồi hàng dưới, mỗi ô hai tam giác.
fn dai(vt: &mut Vec<Vec3>, tam: &mut Vec<[u32; 3]>, o: Vec3, n: u32) {
    let d = vt.len() as u32;
    for h in 0..2 {
        for k in 0..=n {
            vt.push(o + Vec3::new(k as f32 * 0.01, -(h as f32) * 0.01, 0.0));
        }
    }
    for k in 0..n {
        tam.push([d + k, d + k + 1, d + n + 1 + k]);
        tam.push([d + k + 1, d + n + 2 + k, d + n + 1 + k]);
    }
}

fn che_dinh(n: usize, ds: &[usize]) -> Vec<bool> {
    (0..n).map(|i| ds.contains(&i)).collect()
}

/// Luật cũ: bỏ tam giác có cả 3 đỉnh bị che.
fn luat_cu(tam: &[[u32; 3]], che: &[bool]) -> Vec<bool> {
    tam.iter().map(|t| !t.iter().all(|&i| che[i as usize])).collect()
}

#[test]
fn manh_che_tren_nua_bi_an_het() {
    let (mut vt, mut tam) = (Vec::new(), Vec::new());
    dai(&mut vt, &mut tam, Vec3::ZERO, 5); // 12 đỉnh, 10 tam giác
    let (nhan, tp, m) = chia_manh(&vt, &tam);
    assert_eq!((tp, m), (1, 1));
    // 7/12 = 58 % > 0,5: không còn tam giác nào dù luật cũ còn giữ
    let che = che_dinh(12, &[0, 1, 2, 6, 7, 8, 9]);
    assert!(luat_cu(&tam, &che).iter().any(|&k| k));
    let (giu, tk) = loc(&nhan, &tam, &che);
    assert!(giu.iter().all(|&k| !k), "{tk:?}");
    assert!(tk[0].ti_le_che() > NGUONG_CHE);
    // 5/12 = 42 %: đúng luật cũ (ô đầu và tam giác (1,2,7) bị bỏ)
    let che = che_dinh(12, &[0, 1, 2, 6, 7]);
    let (giu, tk) = loc(&nhan, &tam, &che);
    assert_eq!(giu, luat_cu(&tam, &che));
    assert!(giu.iter().filter(|&&k| !k).count() >= 2 && giu.iter().any(|&k| k));
    assert_eq!(tk[0].tam_luat_cu, giu.iter().filter(|&&k| k).count());
    // không bị che: nguyên
    let (giu, _) = loc(&nhan, &tam, &vec![false; 12]);
    assert!(giu.iter().all(|&k| k));
}

#[test]
fn day_roi_cham_than_di_theo_than_day_xa_tinh_rieng() {
    let (mut vt, mut tam) = (Vec::new(), Vec::new());
    dai(&mut vt, &mut tam, Vec3::ZERO, 5); // thân: đỉnh 0..12, x từ 0 tới 5 cm
    dai(&mut vt, &mut tam, Vec3::new(0.05 + GAN_NOI * 0.8, 0.0, 0.0), 1); // dây chạm (cách 4 mm): đỉnh 12..16
    dai(&mut vt, &mut tam, Vec3::new(0.05 + GAN_NOI * 1.5 + 0.02, 0.0, 0.0), 1); // dây xa (> 5 mm): đỉnh 16..20
    let (nhan, tp, m) = chia_manh(&vt, &tam);
    assert_eq!((tp, m), (3, 2), "3 thành phần, dây chạm gộp vào thân");
    assert_eq!(nhan[0], nhan[12]);
    assert_ne!(nhan[0], nhan[16]);
    // thân bị che hết → dây chạm biến mất theo, dây xa còn
    let che = che_dinh(20, &(0..12).collect::<Vec<_>>());
    let (giu, _) = loc(&nhan, &tam, &che);
    let n_than = 10;
    assert!(giu[..n_than].iter().all(|&k| !k));
    assert!(giu[n_than..n_than + 2].iter().all(|&k| !k), "dây chạm đi theo thân");
    assert!(giu[n_than + 2..].iter().all(|&k| k), "dây xa tính riêng");
}

#[test]
fn khong_che_thi_giu_nguyen_tung_bit() {
    let (mut vt, mut tam) = (Vec::new(), Vec::new());
    dai(&mut vt, &mut tam, Vec3::ZERO, 8);
    dai(&mut vt, &mut tam, Vec3::new(0.0, 0.0, 0.3), 3);
    let (nhan, _, _) = chia_manh(&vt, &tam);
    let (giu, tk) = loc(&nhan, &tam, &vec![false; vt.len()]);
    assert!(giu.iter().all(|&k| k));
    assert!(tk.iter().all(|t| t.tam == t.tam_luat_cu && t.che == 0));
}

fn goc() -> PathBuf {
    r"D:\single-person-v4".into()
}

fn than_goc() -> NhanVat {
    let mut m = MayHinh::moi(Arc::new(doc_ncm::nap(&doc_ncm::tep_mac_dinh(&goc())).unwrap()));
    m.dat_kep(false);
    m.dung_nhan_vat(&TuyChonDung::default()).unwrap()
}

/// Hai bộ áo thật: in tỉ lệ che từng mảnh; mảnh > 0,5 còn 0 tam giác; tổng còn lại = tổng luật cũ của các mảnh ≤ 0,5.
#[test]
#[ignore = "cần dữ liệu thật: nhân vật Antonia, bra/panties.glb và hai bộ do_chien, bo_cong_so trong D:\\single-person-v4"]
fn manh_that_hai_bo() {
    use xuong_app::ghep::vai_that::KhoVaiThat;
    use xuong_app::kieu_ghep::KhoVai;
    let nv = than_goc();
    let mut kho = KhoVaiThat::moi(goc());
    let mut lot = DoLot::moi(goc());
    let (day, _) = lot.mac(&nv, &nv.dinh, &[], "").unwrap().unwrap();
    let tong: usize = lot.thong_ke_manh().iter().map(|t| t.tam).sum();
    assert_eq!(day.tam.len(), tong, "không đồ ngoài: đủ tam giác");
    let (_, tp, m) = chia_manh(&day.vi_tri, &day.tam);
    println!("DO_LOT_MANH lớp lót: {tp} thành phần liên thông (hàn đỉnh) → {m} mảnh (gộp dây chạm ≤ 5 mm)");
    println!("DO_LOT_MANH lớp lót: {} mảnh, {} tam giác", lot.thong_ke_manh().len(), day.tam.len());
    for id in ["do_chien", "bo_cong_so"] {
        let ao = kho.mac(id, &nv, &nv.dinh, false).unwrap();
        let t = std::time::Instant::now();
        let r = lot.mac(&nv, &nv.dinh, &[ao], id).unwrap();
        let dt = t.elapsed();
        let con = r.as_ref().map_or(0, |x| x.0.tam.len());
        let (mut cu, mut mong_doi) = (0, 0);
        for (k, tk) in lot.thong_ke_manh().iter().enumerate() {
            println!("DO_LOT_MANH {id} mảnh {k}: {} đỉnh, che {} = {:.3}, {} tam giác, luật cũ giữ {}", tk.dinh, tk.che, tk.ti_le_che(), tk.tam, tk.tam_luat_cu);
            cu += tk.tam_luat_cu;
            if tk.ti_le_che() <= NGUONG_CHE {
                mong_doi += tk.tam_luat_cu;
            }
        }
        println!("DO_LOT_MANH {id}: tam giác luật cũ {cu} → luật mảnh {con} (đủ {}), mặt nạ {dt:?}", day.tam.len());
        assert_eq!(con, mong_doi, "{id}: còn lại phải = luật cũ của các mảnh che ≤ {NGUONG_CHE}");
    }
}
