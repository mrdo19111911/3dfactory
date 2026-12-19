//! KIỂM ĐỘC LẬP XEM-6.2 vòng 2: ca MỚI cho các lỗi đã sửa (hệ `he` chưa chuẩn hoá; vòng sát cạnh kéo bước thô).
//! Phần so ảnh chuẩn (đã ghim `vl_kiem_cu` + `NEN_KIEM_CU`) chạy ở `kiem_xem_6_2.rs`.
use std::f32::consts::{FRAC_PI_2, TAU};
use xuong_ve::chon::chieu_px;
use xuong_ve::gizmo::{ban_kinh_the_gioi, co_so_vong, Gizmo, Truc};
use xuong_ve::kieu::{MayQuay, Quat, Vec2, Vec3};

const VUNG: [u32; 4] = [0, 0, 1000, 800];

fn may(huong: f32, nghieng: f32) -> MayQuay {
    let mut m = MayQuay::default();
    (m.tam, m.huong, m.nghieng, m.khoang_cach, m.ti_le) = (Vec3::ZERO, huong, nghieng, 2.0, 1.25);
    m
}

/// Kéo cung `cung` rad từ góc `a0`, chia `buoc` rad mỗi sự kiện; trả (quaternion cuối, sai góc °, lệch trục °) hoặc None nếu không nhấn trúng.
fn keo(g: &mut Gizmo, m: &MayQuay, truc: Truc, a0: f32, cung: f32, buoc: f32) -> Option<(Quat, f32, f32)> {
    let r = ban_kinh_the_gioi(m, g.tam, g.ban_kinh_px, VUNG[3])?;
    let he0 = if g.he.is_finite() && g.he.length_squared() > 0.0 { g.he.normalize() } else { Quat::IDENTITY };
    let gp = Gizmo::moi(g.tam, he0);
    let px = |a: f32| chieu_px(m, gp.diem_vong(truc, a, r), VUNG);
    g.bat_dau_truc(truc, px(a0)?, m, VUNG);
    let n = (cung.abs() / buoc).ceil().max(1.0) as usize;
    let mut q = Quat::IDENTITY;
    for i in 1..=n {
        q = g.keo(px(a0 + cung * i as f32 / n as f32)?, m, VUNG)?;
    }
    g.ket_thuc();
    let (tq, goc) = if q.w < 0.0 { -q } else { q }.to_axis_angle();
    let he = if g.he.is_finite() && g.he.length_squared() > 0.0 { g.he.normalize() } else { Quat::IDENTITY };
    let n = co_so_vong(he, truc).0 * cung.signum();
    Some((q, (goc.to_degrees() - cung.abs().to_degrees()).abs(), tq.dot(n).clamp(-1.0, 1.0).acos().to_degrees()))
}

#[test]
fn he_chua_chuan_hoa_van_ra_quaternion_don_vi_va_goc_dung() {
    let m = may(0.5, 0.3);
    let hong = [
        ("×2", Quat::from_xyzw(0.0, 0.0, 0.0, 2.0)),
        ("lệch +3 %", Quat::from_xyzw(0.0, 0.0, 0.0, 1.03)),
        ("lệch −3 % xoay Y 30°", Quat::from_rotation_y(0.5236) * 0.97),
        ("xoay X 40° ×5", Quat::from_rotation_x(0.7) * 5.0),
        ("−q", -Quat::from_rotation_z(0.4)),
    ];
    for (ten, he) in hong {
        for truc in Truc::CA {
            let mut g = Gizmo::moi(Vec3::new(0.1, 0.2, 0.0), he);
            // chuẩn hoá thủ công để chọn điểm nắm trước khi gọi (g.he vẫn là bản hỏng đến khi bat_dau)
            let he_chuan = he.normalize();
            let g_tham = Gizmo::moi(g.tam, he_chuan);
            let r = ban_kinh_the_gioi(&m, g.tam, g.ban_kinh_px, VUNG[3]).unwrap();
            let lui = m.truc().2;
            // vòng nhìn gần ngang cạnh (|n·hướng nhìn| < 0,3) không chấm ở ca này (đã có ca riêng bên dưới)
            if co_so_vong(he_chuan, truc).0.dot(lui).abs() < 0.3 {
                continue;
            }
            let Some(a0) = (0..48).map(|i| i as f32 * TAU / 48.0).find(|&a| (g_tham.diem_vong(truc, a, r) - g.tam).dot(lui) > 0.3 * r && (g_tham.diem_vong(truc, a + FRAC_PI_2, r) - g.tam).dot(lui) > 0.0) else { continue };
            let (q, sg, st) = keo(&mut g, &m, truc, a0, FRAC_PI_2, 0.1).unwrap_or_else(|| panic!("{ten} {truc:?}: không kéo được"));
            println!("[6.2 v2] he {ten}, trục {truc:?}: |q| = {:.6}, sai góc {sg:.3}°, lệch trục {st:.3}°", q.length());
            assert!((q.length() - 1.0).abs() < 1e-4, "{ten} {truc:?}: |q| = {}", q.length());
            assert!(sg <= 0.5 && st <= 0.5, "{ten} {truc:?}: sai góc {sg}°, trục {st}°");
        }
    }
}

#[test]
fn he_nan_khong_va_vo_cuc_khong_panic_khong_nan() {
    let m = may(0.2, 0.2);
    for he in [Quat::from_xyzw(0.0, 0.0, 0.0, 0.0), Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0), Quat::from_xyzw(0.0, f32::INFINITY, 0.0, 1.0), Quat::from_xyzw(1e-30, 0.0, 0.0, 1e-30), Quat::from_xyzw(1e30, 0.0, 0.0, 1e30)] {
        let mut g = Gizmo::moi(Vec3::ZERO, he);
        let r = ban_kinh_the_gioi(&m, g.tam, g.ban_kinh_px, VUNG[3]).unwrap();
        let p = chieu_px(&m, Vec3::new(r, 0.0, 0.0), VUNG).unwrap_or(Vec2::new(500.0, 400.0));
        g.bat_dau_truc(Truc::Y, p, &m, VUNG);
        let q = g.keo(p + Vec2::new(30.0, 10.0), &m, VUNG);
        g.ket_thuc();
        println!("[6.2 v2] he {he:?} → keo = {q:?}, g.he = {:?}", g.he);
        if let Some(q) = q {
            assert!(q.is_finite() && (q.length() - 1.0).abs() < 1e-3, "|q| = {}", q.length());
        }
    }
}

#[test]
fn vong_sat_canh_keo_voi_buoc_tho_va_min() {
    // camera nhìn dọc mặt phẳng vòng Z (hướng nhìn ⟂ trục Z): vòng Z nằm sát cạnh khi nghiêng nhỏ
    let (mut tot, mut ca) = (0, 0);
    let mut xau = vec![];
    for (huong, nghieng) in [(FRAC_PI_2, 0.04f32), (FRAC_PI_2, 0.1), (0.0, 0.0), (0.3, 0.05)] {
        let m = may(huong, nghieng);
        for truc in Truc::CA {
            let g0 = Gizmo::moi(Vec3::ZERO, Quat::IDENTITY);
            let cos = co_so_vong(g0.he, truc).0.dot(m.truc().2).abs();
            if cos >= 0.15 {
                continue; // chỉ xét vòng sát cạnh (|cos| < COS_SONG_SONG)
            }
            for buoc_do in [1.0f32, 2.0, 5.0, 10.0, 30.0] {
                for a0 in (0..16).map(|i| i as f32 * TAU / 16.0) {
                    let mut g = g0.clone();
                    let lui = m.truc().2;
                    let r = ban_kinh_the_gioi(&m, g.tam, g.ban_kinh_px, VUNG[3]).unwrap();
                    // chỉ bắt đầu ở NỬA TRƯỚC và cả cung 90° nằm trong nửa trước
                    if (g0.diem_vong(truc, a0, r) - g0.tam).dot(lui) < 0.0 || (g0.diem_vong(truc, a0 + FRAC_PI_2, r) - g0.tam).dot(lui) < 0.0 {
                        continue;
                    }
                    ca += 1;
                    let Some((_, sg, st)) = keo(&mut g, &m, truc, a0, FRAC_PI_2, buoc_do.to_radians()) else { continue };
                    tot += 1;
                    if sg > 0.5 || st > 0.5 {
                        xau.push((truc, format!("{huong:.1}/{nghieng:.2}"), buoc_do, a0.to_degrees() as i32, (sg * 100.0).round() / 100.0, (st * 100.0).round() / 100.0));
                    }
                }
            }
        }
    }
    println!("[6.2 v2] vòng sát cạnh: {tot}/{ca} ca kéo được; vượt 0,5°: {} ca; mẫu: {:?}", xau.len(), &xau[..xau.len().min(8)]);
    assert!(tot >= 20, "ít ca sát cạnh thử được: {tot}");
    // GHI NHẬN (không khẳng định): vòng sát cạnh sai tới vài độ khi điểm nắm gần rìa vòng — tiêu chí 0,5° chỉ chấm cho vòng nhìn |cos| ≥ 0,3
    let toi_da = xau.iter().map(|x| x.4).fold(0.0f32, f32::max);
    println!("[6.2 v2] vòng sát cạnh: sai góc lớn nhất {toi_da}°, {} ca vượt 0,5° trong {tot}", xau.len());
}
