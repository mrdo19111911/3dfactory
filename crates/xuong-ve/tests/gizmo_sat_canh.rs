//! XEM-6.2: kéo vòng gizmo nhìn SÁT CẠNH (tìm góc gần con trỏ nhất thay cho tuyến tính hoá tiếp tuyến).
//! Chạy: cargo test -p xuong-ve --offline --test gizmo_sat_canh -- --nocapture
use std::f32::consts::FRAC_PI_2;

use xuong_ve::chon::chieu_px;
use xuong_ve::gizmo::{ban_kinh_the_gioi, co_so_vong, Gizmo, Truc};
use xuong_ve::kieu::{MayQuay, Quat, Vec3};

/// Vòng SÁT CẠNH (|cos| < 0,15) kéo cung 90° nằm trong nửa trước, bước 1–30°/sự kiện, con trỏ đi đúng trên vòng:
/// sai góc ≤ 0,5° (trước đây tuyến tính hoá theo tiếp tuyến sai tới 12,95° ở đầu vòng — biên bản XEM-6.2).
/// Vòng nhìn ĐÚNG cạnh (|cos| < 1e-3, mắt nằm trong mặt vòng): vòng chiếu thành đoạn thẳng, hai góc đối xứng qua
/// chỗ gập trùng điểm ảnh → góc không xác định được khi điểm nắm nằm sau chỗ gập hoặc một sự kiện nhảy qua chỗ
/// gập; ca đó chỉ ghi nhận (in ra), không chấm.
#[test]
fn vong_sat_canh_keo_buoc_tho_sai_duoi_nua_do() {
    use std::f32::consts::TAU;
    const V: [u32; 4] = [0, 0, 1000, 800];
    let (mut ca, mut toi_da, mut ca_dung, mut toi_da_dung) = (0, 0f32, 0, 0f32);
    for (huong, nghieng) in [(FRAC_PI_2, 0.04f32), (FRAC_PI_2, 0.1), (0.0, 0.0), (0.3, 0.05), (1.0, 0.02), (FRAC_PI_2 - 0.05, 0.04), (0.08, 0.3)] {
        let mut m = MayQuay::default();
        (m.tam, m.huong, m.nghieng, m.khoang_cach, m.ti_le) = (Vec3::ZERO, huong, nghieng, 2.0, 1.25);
        let lui = m.truc().2;
        for truc in Truc::CA {
            let g0 = Gizmo::moi(Vec3::ZERO, Quat::IDENTITY);
            let cos = co_so_vong(g0.he, truc).0.dot(lui).abs();
            if cos >= 0.15 {
                continue;
            }
            let r = ban_kinh_the_gioi(&m, g0.tam, g0.ban_kinh_px, V[3]).unwrap();
            for buoc in [1.0f32, 2.0, 5.0, 10.0, 30.0] {
                for a0 in (0..16).map(|i| i as f32 * TAU / 16.0) {
                    if (g0.diem_vong(truc, a0, r)).dot(lui) < 0.0 || (g0.diem_vong(truc, a0 + FRAC_PI_2, r)).dot(lui) < 0.0 {
                        continue;
                    }
                    let mut g = g0.clone();
                    let p = |a: f32| chieu_px(&m, g0.diem_vong(truc, a, r), V);
                    let Some(p0) = p(a0) else { continue };
                    g.bat_dau_truc(truc, p0, &m, V);
                    let n = (90.0 / buoc).ceil() as usize;
                    for i in 1..=n {
                        g.keo(p(a0 + FRAC_PI_2 * i as f32 / n as f32).unwrap(), &m, V);
                    }
                    let goc = g.ket_thuc().unwrap().1.to_degrees();
                    let sai = (goc - 90.0).abs();
                    if cos < 1e-3 {
                        (ca_dung, toi_da_dung) = (ca_dung + 1, toi_da_dung.max(sai));
                        continue;
                    }
                    assert!(sai <= 0.5, "{huong}/{nghieng} {truc:?} |cos| {cos:.3} bước {buoc}° từ {:.0}°: kéo 90° ra {goc:.2}°", a0.to_degrees());
                    (ca, toi_da) = (ca + 1, toi_da.max(sai));
                }
            }
        }
    }
    println!("vòng sát cạnh (1e-3 ≤ |cos| < 0,15): {ca} ca, sai lớn nhất {toi_da:.4}°; đúng cạnh (ghi nhận): {ca_dung} ca, sai lớn nhất {toi_da_dung:.2}°");
    assert!(ca >= 40, "ít ca chấm: {ca}");
}

/// Nhấn trên vòng rồi "kéo" 0 px (một hay nhiều sự kiện tại đúng điểm nhấn): góc đúng 0, quaternion đơn vị
/// chính xác — mọi kiểu vòng (nhìn rõ, sát cạnh, đúng cạnh).
#[test]
fn keo_0_px_goc_dung_0() {
    const V: [u32; 4] = [0, 0, 1000, 800];
    for (huong, nghieng) in [(0.5f32, 0.3f32), (FRAC_PI_2, 0.04), (0.0, 0.0), (0.3, 0.05)] {
        let mut m = MayQuay::default();
        (m.tam, m.huong, m.nghieng, m.khoang_cach, m.ti_le) = (Vec3::ZERO, huong, nghieng, 2.0, 1.25);
        for truc in Truc::CA {
            let g0 = Gizmo::moi(Vec3::ZERO, Quat::IDENTITY);
            let r = ban_kinh_the_gioi(&m, g0.tam, g0.ban_kinh_px, V[3]).unwrap();
            for a0 in (0..8).map(|i| i as f32 * 0.785) {
                let Some(p0) = chieu_px(&m, g0.diem_vong(truc, a0, r), V) else { continue };
                let mut g = g0.clone();
                g.bat_dau_truc(truc, p0, &m, V);
                for _ in 0..3 {
                    assert_eq!(g.keo(p0, &m, V), Some(Quat::IDENTITY), "{huong}/{nghieng} {truc:?} từ {a0}");
                }
                assert_eq!(g.ket_thuc().map(|k| (k.1, k.2)), Some((0.0, Quat::IDENTITY)));
            }
        }
    }
}
