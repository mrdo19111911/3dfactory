//! DA-3.5: bán kính các lát, r/r0 nhỏ nhất. Giả: ống giả `xuong_kieu` (r = 0,04 đúng, bóp một vòng → r/r0 giảm).
//! Đáp án: tập đỉnh + chỉ số lát trùng 100 %, r0/r1/r ≤ 1e-4 tương đối.

mod chung_vung;

use xuong_do_da::ban_kinh::*;
use xuong_do_da::kieu::VungKhop;
use xuong_kieu::kieu::*;

fn ong() -> (NhanVat, usize) {
    let nv = xuong_kieu::kieu::gia::nhan_vat_gia(12, 25);
    let i = nv.khung.vi_tri("cang_tay").unwrap();
    (nv, i)
}

#[test]
fn ong_gia_ban_kinh_dung() {
    let (nv, i) = ong();
    let r = ban_kinh_cac_lat(&nv, &nv.dinh, i, SO_LAT_MAC_DINH, 0.0, 1.0);
    println!("ống giả: {} lát, r = {r:?}", r.len());
    assert!(!r.is_empty());
    assert!(r.iter().all(|&x| (x - 0.04).abs() < 1e-5), "{r:?}");
    assert!((ti_le_ban_kinh(&nv, &nv.dinh, &VungKhop::moi(i)) - 1.0).abs() < 1e-6);
    let (chon, lat) = chia_lat(&nv, i, 16, 0.0, 1.0);
    assert_eq!(chon.len(), lat.len());
    assert!(lat.iter().all(|&l| l < 16));
    assert!(ban_kinh_cac_lat(&nv, &nv.dinh, i, 16, 2.0, 3.0).is_empty());
    assert_eq!(ban_kinh_nho_nhat(&nv, &nv.dinh, i, 16, 2.0, 3.0), 0.0);
}

#[test]
fn ong_gia_bop_mot_vong() {
    let (nv, i) = ong();
    // bóp các đỉnh có x ∈ [0,40; 0,44] về 1/4 bán kính (giấy gói kẹo)
    let moi: Vec<Vec3> = nv
        .dinh
        .iter()
        .map(|p| if (0.40..=0.44).contains(&p.x) { Vec3::new(p.x, 1.2 + (p.y - 1.2) * 0.25, p.z * 0.25) } else { *p })
        .collect();
    let tl = ti_le_ban_kinh(&nv, &moi, &VungKhop::moi(i));
    println!("bóp: r/r0 = {tl}");
    assert!((tl - 0.25).abs() < 1e-4, "{tl}");
    // tịnh tiến + xoay cứng: không đổi
    let m = Mat4::from_rotation_translation(Quat::from_rotation_z(0.9), Vec3::new(1.0, 2.0, -3.0));
    let cung: Vec<Vec3> = nv.dinh.iter().map(|&p| m.transform_point3(p)).collect();
    assert!((ti_le_ban_kinh(&nv, &cung, &VungKhop::moi(i)) - 1.0).abs() < 1e-4);
}

fn so_vang(b: &str) {
    let (mut so, mut lon_nhat, mut o, mut sai) = (0, 0.0f64, String::new(), Vec::new());
    for tep in chung_vung::tat_ca() {
        let bt = chung_vung::lay(tep, b);
        for c in &bt.ban_kinh {
            so += 1;
            let (chon, lat) = chia_lat(&bt.nv, c.xuong, SO_LAT_MAC_DINH, 0.0, 1.0);
            if chon != c.dinh || lat != c.lat {
                sai.push(format!("{}/{}: {} đỉnh (vàng {}), lát khác", tep.ten, c.ten, chon.len(), c.dinh.len()));
            }
            let r0 = ban_kinh_nho_nhat_f64(&bt.nv, &bt.nv.dinh, c.xuong, SO_LAT_MAC_DINH, 0.0, 1.0);
            let r1 = ban_kinh_nho_nhat_f64(&bt.nv, &bt.dinh_moi, c.xuong, SO_LAT_MAC_DINH, 0.0, 1.0);
            let r = ti_le_ban_kinh_xuong(&bt.nv, &bt.dinh_moi, c.xuong);
            for (ten, a, v) in [("r0", r0, c.r0), ("r1", r1, c.r1), ("r", r, c.r)] {
                let l = chung_vung::lech_td(a, v);
                if l > lon_nhat || l.is_nan() {
                    (lon_nhat, o) = (l, format!("{}/{}.{ten}: {a:.8} vs {v:.8}", tep.ten, c.ten));
                }
            }
        }
    }
    println!("{b}: {} file, {so} bán kính, {} lệch tập lát, lệch tương đối lớn nhất {lon_nhat:.3e} ({o})", chung_vung::TEP.len(), sai.len());
    assert!(so > 0);
    assert!(sai.is_empty(), "lệch lát:\n{}", sai.join("\n"));
    assert!(lon_nhat <= 1e-4, "lệch {lon_nhat} tại {o}");
}

#[test]
fn vang_tat_ban_kinh() {
    so_vang("tat");
}

/// Biến thể có xương phụ: đáp án TẠM.
#[test]
fn tam_vang_bat_ban_kinh() {
    so_vang("bat");
}
