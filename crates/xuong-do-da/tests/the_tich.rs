//! DA-3.3: thể tích kín bằng nắp quạt mỗi vòng biên + phân kỳ. Giả: trụ hở = trụ kín, ống giả mở 2 đầu.
//! Đáp án: `ra.<bien>.vung.<v>.V` (= V/V0 của `do_da.ti_le_the_tich`) ≤ 1e-4 tương đối.

mod chung_vung;

use xuong_do_da::kieu::VungKhop;
use xuong_do_da::{gia, the_tich::*};
use xuong_kieu::kieu::*;

/// Trụ của gia.rs bỏ 2 nắp (tam giác có đỉnh tâm 2n hoặc 2n+1).
fn tru_ho(r: f32, h: f32, n: usize) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let (d, t) = gia::tru_kin(r, h, n);
    let tam = (2 * n) as u32;
    (d, t.into_iter().filter(|tg| tg.iter().all(|&v| v < tam)).collect())
}

#[test]
fn tru_ho_bang_tru_kin() {
    for n in [8usize, 16, 64] {
        let (d, kin) = gia::tru_kin(0.05, 0.3, n);
        let (d2, ho) = tru_ho(0.05, 0.3, n);
        assert_eq!(canh_bien(&ho).len(), 2 * n);
        assert_eq!(vong_bien(&canh_bien(&ho)).len(), 2);
        assert!(canh_bien(&kin).is_empty());
        let (vk, vh) = (the_tich_kin(&d, &kin), the_tich_kin(&d2, &ho));
        let lech = (vh / vk - 1.0).abs();
        println!("n={n}: kín {vk:.6e}, hở+nắp {vh:.6e}, lệch {lech:.2e}");
        assert!(lech <= 0.005, "lệch {lech}");
        assert!((vh / gia::the_tich_tru_da_giac(0.05, 0.3, n) - 1.0).abs() < 1e-5);
    }
}

#[test]
fn tru_ho_xoay_doi_va_dao_chieu() {
    let (d, ho) = tru_ho(0.05, 0.3, 64);
    let v = the_tich_kin(&d, &ho);
    let m = Mat4::from_rotation_translation(Quat::from_euler(glam::EulerRot::XYZ, 0.7, -1.2, 2.1), Vec3::new(3.0, -5.0, 8.0));
    let d2: Vec<Vec3> = d.iter().map(|&p| m.transform_point3(p)).collect();
    assert!((the_tich_kin(&d2, &ho) / v - 1.0).abs() < 1e-5);
    let nguoc: Vec<[u32; 3]> = ho.iter().map(|t| [t[0], t[2], t[1]]).collect();
    assert!((the_tich_kin(&d, &nguoc) / v - 1.0).abs() < 1e-12);
    // co dau (kín) cũng không đổi khi dùng gốc là trung bình đỉnh không trùng
    let (dk, kin) = gia::tru_kin(0.05, 0.3, 64);
    assert!((the_tich_kin(&dk, &kin) - the_tich_co_dau(&dk, &kin)).abs() < 1e-15);
    assert_eq!(the_tich_kin(&d, &[]), 0.0);
}

#[test]
fn ong_gia_mo_hai_dau() {
    let nv = gia_kieu();
    let i = nv.khung.vi_tri("cang_tay").unwrap();
    let vung = VungKhop { xuong: i, tu: 0.0, den: 1.0 };
    let chon = xuong_do_da::vung::tam_doan(&nv, i, 0.0, 1.0);
    let tam: Vec<[u32; 3]> = chon.iter().map(|&k| nv.tam[k as usize]).collect();
    assert_eq!(vong_bien(&canh_bien(&tam)).len(), 2);
    let xs: Vec<f32> = tam.iter().flatten().map(|&v| nv.dinh[v as usize].x).collect();
    let dai = xs.iter().cloned().fold(f32::MIN, f32::max) - xs.iter().cloned().fold(f32::MAX, f32::min);
    let mong = 3.0 * 0.04f64.powi(2) * dai as f64; // 12 cạnh: diện tích = 3r²
    let v = the_tich_doan(&nv, &nv.dinh, &vung);
    println!("ống giả: V = {v:.6e}, mong {mong:.6e}");
    assert!((v / mong - 1.0).abs() < 1e-4);
    assert!((ti_le_the_tich_f64(&nv, &nv.dinh, &vung) - 1.0).abs() < 1e-12);
    let phong: Vec<Vec3> = nv.dinh.iter().map(|p| Vec3::new(p.x, 1.2 + (p.y - 1.2) * 2.0, p.z)).collect();
    assert!((ti_le_the_tich(&nv, &phong, &vung) - 2.0).abs() < 1e-4);
}

fn gia_kieu() -> NhanVat {
    xuong_kieu::kieu::gia::nhan_vat_gia(12, 25)
}

fn so_vang(b: &str) {
    let (mut so, mut lon_nhat, mut o) = (0, 0.0f64, String::new());
    for tep in chung_vung::tat_ca() {
        let bt = chung_vung::lay(tep, b);
        for c in &bt.vung {
            let v = ti_le_the_tich_f64(&bt.nv, &bt.dinh_moi, &VungKhop { xuong: c.xuong, tu: c.tu, den: c.den });
            let l = chung_vung::lech_td(v, c.v);
            so += 1;
            if l > lon_nhat || l.is_nan() {
                (lon_nhat, o) = (l, format!("{}/{}: {v:.8} vs {:.8}", tep.ten, c.ten, c.v));
            }
        }
    }
    println!("{b}: {} file, {so} vùng, lệch V/V0 tương đối lớn nhất {lon_nhat:.3e} ({o})", chung_vung::TEP.len());
    assert!(so > 0);
    assert!(lon_nhat <= 1e-4, "lệch {lon_nhat} tại {o}");
}

#[test]
fn vang_tat_v_v0() {
    so_vang("tat");
}

/// Biến thể có xương phụ: đáp án TẠM.
#[test]
fn tam_vang_bat_v_v0() {
    so_vang("bat");
}
