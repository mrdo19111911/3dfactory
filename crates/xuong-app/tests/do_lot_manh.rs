//! Luật mảnh của đồ lót (`src/ghep/do_lot_manh.rs`): mảnh bị áo ngoài che quá nửa số đỉnh thì ẩn cả mảnh, trừ khi phần được
//! bảo vệ (mặt trước +z và mặt dưới −y) còn hở quá 10 %; dây chạm thân (≤ 5 mm) đi theo thân; còn lại theo luật tam giác (giữ khi KHÔNG đỉnh nào bị che).
use std::path::PathBuf;
use std::sync::Arc;
use xuong_app::ghep::do_lot::manh::{chia_manh, dac_tam, loc, GAN_NOI, LOT_BAO_VE_HO_TOI_DA, NGUONG_CHE};
use xuong_app::ghep::do_lot::DoLot;
use xuong_kieu::kieu::{MayHinhNguoi, NhanVat, TuyChonDung, Vec3};
use xuong_nguon::{doc_ncm, kieu::MayHinh};

/// Dải `n` ô vuông (cạnh 1 cm) bắt đầu ở `o`, thêm vào `vt`/`tam`; `ph` nhận pháp tuyến `h` cho từng đỉnh mới (+z = mặt trước).
fn dai(vt: &mut Vec<Vec3>, ph: &mut Vec<Vec3>, tam: &mut Vec<[u32; 3]>, o: Vec3, n: u32, h: Vec3) {
    let d = vt.len() as u32;
    for hang in 0..2 {
        for k in 0..=n {
            vt.push(o + Vec3::new(k as f32 * 0.01, -(hang as f32) * 0.01, 0.0));
            ph.push(h);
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

/// Luật tam giác viết độc lập theo định nghĩa: giữ tam giác khi KHÔNG đỉnh nào của nó bị che.
fn luat_cu(tam: &[[u32; 3]], che: &[bool]) -> Vec<bool> {
    tam.iter().map(|t| t.iter().filter(|&&i| che[i as usize]).count() == 0).collect()
}

/// Luật đảo (sai): chỉ bỏ khi cả 3 đỉnh bị che; dùng để chứng tỏ ca thử phân biệt được hai cách.
fn luat_dao(tam: &[[u32; 3]], che: &[bool]) -> Vec<bool> {
    tam.iter().map(|t| t.iter().filter(|&&i| che[i as usize]).count() < 3).collect()
}

/// Mảnh = dải trước (pháp tuyến +z, đỉnh 0..22, 20 tam giác) + dải sau (pháp tuyến −z, đỉnh 22..44) cách 4 mm → một mảnh.
fn manh_hai_mat() -> (Vec<Vec3>, Vec<[u32; 3]>, Vec<Vec3>) {
    let (mut vt, mut ph, mut tam) = (Vec::new(), Vec::new(), Vec::new());
    dai(&mut vt, &mut ph, &mut tam, Vec3::ZERO, 10, Vec3::Z);
    dai(&mut vt, &mut ph, &mut tam, Vec3::new(0.0, 0.0, -GAN_NOI * 0.8), 10, -Vec3::Z);
    (vt, tam, ph)
}

/// `che_truoc`: đỉnh dải trước bị che; `n_sau`: số đỉnh dải sau (từ đỉnh 22) bị che.
fn che_hai_mat(che_truoc: &[usize], n_sau: usize) -> Vec<bool> {
    let mut c = che_dinh(44, che_truoc);
    c[22..22 + n_sau].iter_mut().for_each(|x| *x = true);
    c
}

#[test]
fn luat_tam_giac_dung_dinh_nghia_va_khac_luat_dao() {
    let (mut vt, mut ph, mut tam) = (Vec::new(), Vec::new(), Vec::new());
    dai(&mut vt, &mut ph, &mut tam, Vec3::ZERO, 5, Vec3::Z); // 12 đỉnh, 10 tam giác
    let (nhan, tp, m) = chia_manh(&vt, &tam);
    assert_eq!((tp, m), (1, 1));
    let dac = dac_tam(&vt, &ph, &tam);
    // 5/12 = 42 % ≤ 0,5: chỉ luật tam giác; có tam giác bị che 1–2 đỉnh (phải bỏ) và tam giác che đủ 3 đỉnh
    let che = che_dinh(12, &[0, 1, 2, 6, 7]);
    let (giu, tk) = loc(&nhan, &tam, &che, &dac);
    assert_eq!(giu, luat_cu(&tam, &che));
    assert_ne!(giu, luat_dao(&tam, &che), "ca thử phải phân biệt hai cách viết");
    assert!(tam.iter().any(|t| (1..3).contains(&t.iter().filter(|&&i| che[i as usize]).count())), "có tam giác che 1–2 đỉnh");
    assert!(giu.iter().any(|&k| k) && giu.iter().any(|&k| !k));
    assert_eq!(tk[0].tam_luat_cu, giu.iter().filter(|&&k| k).count());
    assert!(!tk[0].an);
    // không bị che: nguyên
    let (giu, _) = loc(&nhan, &tam, &vec![false; 12], &dac);
    assert!(giu.iter().all(|&k| k));
}

#[test]
fn che_06_mat_truoc_ho_30_phan_tram_thi_giu() {
    let (vt, tam, ph) = manh_hai_mat();
    let (nhan, _, m) = chia_manh(&vt, &tam);
    assert_eq!(m, 1);
    let dac = dac_tam(&vt, &ph, &tam);
    // dải trước hở các đỉnh cột 0..=3 (hai hàng: 0..=3 và 11..=14; ≈ 35 % diện tích), phần còn lại + 12 đỉnh dải sau bị che: 26/44 = 0,59
    let che = che_hai_mat(&[4, 5, 6, 7, 8, 9, 10, 15, 16, 17, 18, 19, 20, 21], 12);
    let (giu, tk) = loc(&nhan, &tam, &che, &dac);
    let t = &tk[0];
    assert!(t.ti_le_che() > NGUONG_CHE, "{}", t.ti_le_che());
    let ho = t.ti_le_ho_truoc();
    assert!((0.2..0.4).contains(&ho), "hở trước {ho}");
    assert!(!t.an, "mặt trước hở nhiều: phải giữ mảnh");
    assert_eq!(giu, luat_cu(&tam, &che), "mảnh được giữ đi theo luật tam giác");
    assert!(giu.iter().any(|&k| k));
}

#[test]
fn che_06_mat_truoc_ho_5_phan_tram_thi_an() {
    let (vt, tam, ph) = manh_hai_mat();
    let (nhan, _, _) = chia_manh(&vt, &tam);
    let dac = dac_tam(&vt, &ph, &tam);
    // dải trước chỉ hở đỉnh góc 0 (như một sợi dây): 26/44 = 0,59 đỉnh bị che
    let che = che_hai_mat(&(1..22).collect::<Vec<_>>(), 5);
    let (giu, tk) = loc(&nhan, &tam, &che, &dac);
    let t = &tk[0];
    assert!(t.ti_le_che() > NGUONG_CHE && t.ti_le_ho_truoc() <= LOT_BAO_VE_HO_TOI_DA, "{t:?}");
    assert!(t.an);
    assert!(giu.iter().all(|&k| !k), "ẩn cả mảnh");
    assert!(luat_cu(&tam, &che).iter().any(|&k| k), "luật tam giác một mình còn giữ vài tam giác");
}

#[test]
fn day_huong_xuong_ho_tren_10_phan_tram_thi_giu() {
    // (a) mảnh chỉ có mặt dưới (pháp tuyến −y: đáy dưới váy), che 7/12 đỉnh nhưng đáy còn hở nhiều → KHÔNG ẩn cả mảnh
    let (mut vt, mut ph, mut tam) = (Vec::new(), Vec::new(), Vec::new());
    dai(&mut vt, &mut ph, &mut tam, Vec3::ZERO, 5, -Vec3::Y);
    let (nhan, _, _) = chia_manh(&vt, &tam);
    let che = che_dinh(12, &[0, 1, 2, 3, 4, 5, 6]);
    let (giu, tk) = loc(&nhan, &tam, &che, &dac_tam(&vt, &ph, &tam));
    let t = &tk[0];
    assert!(t.ti_le_che() > NGUONG_CHE && t.dt_truoc == 0.0 && t.dt_duoi > 0.0, "{t:?}");
    assert!(t.ti_le_ho_duoi() > LOT_BAO_VE_HO_TOI_DA && t.ti_le_ho_bao_ve() == t.ti_le_ho_duoi(), "{t:?}");
    assert!(!t.an, "đáy hở > 10 %: giữ mảnh");
    assert_eq!(giu, luat_cu(&tam, &che));
}

#[test]
fn manh_khong_co_mat_truoc_lan_mat_duoi_thi_an_khi_che_qua_nua() {
    // (b) chỉ mặt bên (±x): không có phần được bảo vệ → tỉ lệ 0 → ẩn khi che > 0,5 (như cũ)
    let (mut vt, mut ph, mut tam) = (Vec::new(), Vec::new(), Vec::new());
    dai(&mut vt, &mut ph, &mut tam, Vec3::ZERO, 5, Vec3::X);
    let (nhan, _, _) = chia_manh(&vt, &tam);
    let che = che_dinh(12, &[0, 1, 2, 3, 4, 5, 6]);
    let (giu, tk) = loc(&nhan, &tam, &che, &dac_tam(&vt, &ph, &tam));
    assert_eq!((tk[0].dt_truoc, tk[0].dt_duoi, tk[0].ti_le_ho_bao_ve()), (0.0, 0.0, 0.0));
    assert!(tk[0].an && giu.iter().all(|&k| !k));
}

#[test]
fn ho_ben_va_sau_lon_nhung_truoc_duoi_kin_van_an() {
    // (c) HÀNH VI HIỆN TẠI, CHỜ NGƯỜI DÙNG QUYẾT (bảo vệ cả bên / sau?): dải trước kín, dải bên hở hết, dải sau hở nhiều → vẫn ẩn cả mảnh
    let (mut vt, mut ph, mut tam) = (Vec::new(), Vec::new(), Vec::new());
    dai(&mut vt, &mut ph, &mut tam, Vec3::ZERO, 10, Vec3::Z); // đỉnh 0..22
    dai(&mut vt, &mut ph, &mut tam, Vec3::new(0.0, 0.0, -GAN_NOI * 0.8), 10, Vec3::X); // 22..44
    dai(&mut vt, &mut ph, &mut tam, Vec3::new(0.0, 0.0, -GAN_NOI * 1.6), 10, -Vec3::Z); // 44..66
    let (nhan, _, m) = chia_manh(&vt, &tam);
    assert_eq!(m, 1);
    let mut che = che_dinh(66, &(0..22).collect::<Vec<_>>());
    che[44..58].iter_mut().for_each(|x| *x = true);
    let (giu, tk) = loc(&nhan, &tam, &che, &dac_tam(&vt, &ph, &tam));
    let t = &tk[0];
    assert!(t.ti_le_che() > NGUONG_CHE, "{}", t.ti_le_che());
    assert_eq!(t.ho[0], 0.0, "trước kín");
    assert!(t.ho[1] > 0.0 && t.ho[2] > 0.0 && t.ho[1] + t.ho[2] > 0.3 * t.dt, "hở bên + sau lớn: {t:?}");
    assert!(t.an && giu.iter().all(|&k| !k));
}

#[test]
fn che_04_thi_giu_theo_luat_tam_giac() {
    let (vt, tam, ph) = manh_hai_mat();
    let (nhan, _, _) = chia_manh(&vt, &tam);
    let dac = dac_tam(&vt, &ph, &tam);
    // che 17/44 = 0,39 đỉnh
    let che = che_hai_mat(&(0..11).collect::<Vec<_>>(), 6);
    let (giu, tk) = loc(&nhan, &tam, &che, &dac);
    assert!(tk[0].ti_le_che() < NGUONG_CHE);
    assert!(!tk[0].an);
    assert_eq!(giu, luat_cu(&tam, &che));
    // che đúng 0,5 (mặt trước kín hẳn): chưa quá ngưỡng nên vẫn giữ
    let che = che_hai_mat(&(0..22).collect::<Vec<_>>(), 0);
    let (giu, tk) = loc(&nhan, &tam, &che, &dac);
    assert!((tk[0].ti_le_che() - 0.5).abs() < 1e-6 && !tk[0].an);
    assert_eq!(giu, luat_cu(&tam, &che));
}

#[test]
fn day_roi_cham_than_di_theo_than_day_xa_tinh_rieng() {
    let (mut vt, mut ph, mut tam) = (Vec::new(), Vec::new(), Vec::new());
    dai(&mut vt, &mut ph, &mut tam, Vec3::ZERO, 15, Vec3::Z); // thân: đỉnh 0..32, x từ 0 tới 15 cm
    dai(&mut vt, &mut ph, &mut tam, Vec3::new(0.15 + GAN_NOI * 0.8, 0.0, 0.0), 1, Vec3::Z); // dây chạm (cách 4 mm): đỉnh 32..36
    dai(&mut vt, &mut ph, &mut tam, Vec3::new(0.15 + GAN_NOI * 1.5 + 0.02, 0.0, 0.0), 1, Vec3::Z); // dây xa (> 5 mm): đỉnh 36..40
    let (nhan, tp, m) = chia_manh(&vt, &tam);
    assert_eq!((tp, m), (3, 2), "3 thành phần, dây chạm gộp vào thân");
    assert_eq!(nhan[0], nhan[32]);
    assert_ne!(nhan[0], nhan[36]);
    // thân bị che hết (dây chạm hở < 10 % mặt trước) → dây chạm biến mất theo, dây xa còn
    let che = che_dinh(40, &(0..32).collect::<Vec<_>>());
    let (giu, _) = loc(&nhan, &tam, &che, &dac_tam(&vt, &ph, &tam));
    let n_than = 30;
    assert!(giu[..n_than].iter().all(|&k| !k));
    assert!(giu[n_than..n_than + 2].iter().all(|&k| !k), "dây chạm đi theo thân");
    assert!(giu[n_than + 2..].iter().all(|&k| k), "dây xa tính riêng");
}

#[test]
fn khong_che_thi_giu_nguyen_tung_bit() {
    let (mut vt, mut ph, mut tam) = (Vec::new(), Vec::new(), Vec::new());
    dai(&mut vt, &mut ph, &mut tam, Vec3::ZERO, 8, Vec3::Z);
    dai(&mut vt, &mut ph, &mut tam, Vec3::new(0.0, 0.0, 0.3), 3, -Vec3::Z);
    let (nhan, _, _) = chia_manh(&vt, &tam);
    let (giu, tk) = loc(&nhan, &tam, &vec![false; vt.len()], &dac_tam(&vt, &ph, &tam));
    assert!(giu.iter().all(|&k| k));
    assert!(tk.iter().all(|t| t.tam == t.tam_luat_cu && t.che == 0 && !t.an));
}

fn goc() -> PathBuf {
    r"D:\single-person-v4".into()
}

fn than_goc() -> NhanVat {
    let mut m = MayHinh::moi(Arc::new(doc_ncm::nap(&doc_ncm::tep_mac_dinh(&goc())).unwrap()));
    m.dat_kep(false);
    m.dung_nhan_vat(&TuyChonDung::default()).unwrap()
}

/// Hai bộ áo thật: in bảng từng mảnh (che theo đỉnh / diện tích, hở trước / sau / sườn, quyết định); mảnh bị ẩn còn 0 tam giác;
/// tổng còn lại = tổng luật tam giác của các mảnh không ẩn.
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
    println!("DO_LOT_MANH lớp lót: {tp} thành phần liên thông → {m} mảnh (gộp dây chạm ≤ 5 mm), {} tam giác", day.tam.len());
    for id in ["do_chien", "bo_cong_so"] {
        let ao = kho.mac(id, &nv, &nv.dinh, false).unwrap();
        let r = lot.mac(&nv, &nv.dinh, &[ao.clone()], id).unwrap();
        let con = r.as_ref().map_or(0, |x| x.0.tam.len());
        println!("DO_LOT_MANH {id}: áo {} đỉnh / {} tam giác", ao.vi_tri.len(), ao.tam.len());
        let (mut cu, mut mong_doi) = (0, 0);
        for (k, t) in lot.thong_ke_manh().iter().enumerate() {
            let c = |a: f32| (a * 1e4).round();
            println!(
                "DO_LOT_MANH {id} mảnh {k}: {} đỉnh, che đỉnh {:.3} / diện tích {:.3}; hở cm² trước {} sau {} sườn {} dưới {} (mặt trước {} / dưới {} cm²); hở trước {:.3} dưới {:.3} bảo vệ {:.3} (≤ {LOT_BAO_VE_HO_TOI_DA}); {} tam giác, luật tam giác giữ {} → {}",
                t.dinh, t.ti_le_che(), t.ti_le_che_dt(), c(t.ho[0]), c(t.ho[1]), c(t.ho[2]), c(t.ho[3]), c(t.dt_truoc), c(t.dt_duoi), t.ti_le_ho_truoc(), t.ti_le_ho_duoi(), t.ti_le_ho_bao_ve(), t.tam, t.tam_luat_cu,
                if t.an { "ẨN" } else { "GIỮ" }
            );
            cu += t.tam_luat_cu;
            if !t.an {
                mong_doi += t.tam_luat_cu;
            }
        }
        println!("DO_LOT_MANH {id}: luật tam giác {cu} → luật mảnh {con} (đủ {})", day.tam.len());
        assert_eq!(con, mong_doi, "{id}: còn lại phải = luật tam giác của các mảnh không ẩn");
    }
}
