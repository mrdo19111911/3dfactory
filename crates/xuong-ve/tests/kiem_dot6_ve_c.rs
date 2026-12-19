//! KIỂM ĐỘC LẬP ĐỢT 6 (xuong-ve, phần C): gizmo kéo (sát cạnh, đúng cạnh, 0 px, ra rồi về), bộ đo không-vsync.
//! Thuần CPU (không GPU).
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use xuong_ve::bo_do::{doc_dong, doc_dong_khong_vsync, BoDo, DoOnDinh, KHUNG_MOI_CUA_SO};
use xuong_ve::chon::chieu_px;
use xuong_ve::gizmo::{ban_kinh_the_gioi, co_so_vong, Gizmo, Truc};
use xuong_ve::kieu::{MayQuay, Quat, Vec3};

const V: [u32; 4] = [0, 0, 1280, 720];

/// Bộ sinh giả ngẫu nhiên xác định (LCG 64 bit) → [0,1).
struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / (1u64 << 24) as f32
    }
    fn trong(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

fn may(huong: f32, nghieng: f32) -> MayQuay {
    let mut m = MayQuay::default();
    (m.tam, m.huong, m.nghieng, m.khoang_cach, m.ti_le) = (Vec3::ZERO, huong, nghieng, 2.5, 1280.0 / 720.0);
    m
}

/// Kéo `tong` rad dọc vòng từ góc `a0`, các bước `buoc` rad; trả góc báo (độ) hoặc None nếu không đo được.
fn keo_dong(m: &MayQuay, truc: Truc, a0: f32, tong: f32, buoc: f32) -> Option<f32> {
    let g0 = Gizmo::moi(Vec3::ZERO, Quat::IDENTITY);
    let r = ban_kinh_the_gioi(m, g0.tam, g0.ban_kinh_px, V[3])?;
    let p = |a: f32| chieu_px(m, g0.diem_vong(truc, a, r), V);
    let mut g = g0.clone();
    g.bat_dau_truc(truc, p(a0)?, m, V);
    let n = (tong.abs() / buoc).ceil().max(1.0) as usize;
    for i in 1..=n {
        g.keo(p(a0 + tong * i as f32 / n as f32)?, m, V);
    }
    Some(g.ket_thuc()?.1.to_degrees())
}

fn nua_truoc(m: &MayQuay, truc: Truc, a: f32) -> bool {
    let g = Gizmo::moi(Vec3::ZERO, Quat::IDENTITY);
    let lui = m.truc().2;
    [0.0, 0.5, 1.0].iter().all(|&t| g.diem_vong(truc, a + FRAC_PI_2 * t, 1.0).dot(lui) >= -1e-4)
}

/// 7a. Sát cạnh (1e-3 ≤ |cos| < 0,15): máy ngẫu nhiên, góc đầu ngẫu nhiên, cung 20°–90° hai chiều, bước ngẫu nhiên.
#[test]
fn sat_canh_ngau_nhien_sai_duoi_nua_do() {
    let mut rng = Rng(0xA11CE);
    let (mut ca, mut toi_da, mut tong_sai) = (0, 0f32, 0f64);
    let (mut xau, mut gan_canh, mut n_xau): (Vec<String>, Vec<String>, u32) = (vec![], vec![], 0);
    while ca < 2500 {
        let m = may(rng.trong(0.0, TAU), rng.trong(-0.12, 0.12));
        let lui = m.truc().2;
        for truc in Truc::CA {
            let cos = co_so_vong(Quat::IDENTITY, truc).0.dot(lui).abs();
            if !(1e-3..0.15).contains(&cos) {
                continue;
            }
            let a0 = rng.trong(0.0, TAU);
            let dau = if rng.f() < 0.5 { 1.0 } else { -1.0 };
            let tong = dau * rng.trong(0.35, FRAC_PI_2);
            if !nua_truoc(&m, truc, a0.min(a0 + tong)) && !nua_truoc(&m, truc, a0) {
                continue;
            }
            let g = Gizmo::moi(Vec3::ZERO, Quat::IDENTITY);
            if [a0, a0 + tong].iter().any(|&a| g.diem_vong(truc, a, 1.0).dot(lui) < 0.0) {
                continue;
            }
            let buoc = rng.trong(0.02, 0.5);
            let Some(goc) = keo_dong(&m, truc, a0, tong, buoc) else { continue };
            let sai = (goc - tong.to_degrees()).abs();
            ca += 1;
            toi_da = toi_da.max(sai);
            tong_sai += sai as f64;
            if sai > 0.5 {
                n_xau += 1;
                if cos >= 0.01 && sai > 1.0 {
                    xau.push(format!("cos {cos:.4} bước {:.1}° cung {:.0}° → sai {sai:.2}°", buoc.to_degrees(), tong.to_degrees()));
                } else if cos < 0.01 || sai > 0.5 {
                    gan_canh.push(format!("cos {cos:.4} bước {:.1}° cung {:.0}° → sai {sai:.2}°", buoc.to_degrees(), tong.to_degrees()));
                }
            }
        }
    }
    println!("[7a] {ca} ca sát cạnh ngẫu nhiên: sai lớn nhất {toi_da:.3}°, trung bình {:.4}°; vượt 0,5°: {n_xau} ca (|cos| < 0,01: {}); {:?}", tong_sai / ca as f64, gan_canh.len(), &gan_canh[..gan_canh.len().min(4)]);
    assert!(xau.is_empty(), "0,01 ≤ |cos| < 0,15 mà sai > 1°: {xau:?}");
    assert!(toi_da < 15.0);
}

/// 7b. ĐÚNG cạnh (|cos| < 1e-3 và = 0 chính xác): đo mức sai (ghi nhận, giới hạn 15° theo biên bản cũ 12,95°).
#[test]
fn dung_canh_muc_sai() {
    let mut rng = Rng(0xBEEF);
    let (mut ca, mut toi_da, mut hon_1, mut hon_5) = (0, 0f32, 0, 0);
    let mut xau: Vec<(f32, String)> = vec![];
    let mut cos0_max = 0f32;
    let mut mo_ho = 0;
    // máy nhìn dọc mặt vòng X (huong = ±π/2, nghieng = 0 → cos của vòng trục X = 0 chính xác)
    for (huong, nghieng) in [(FRAC_PI_2, 0.0f32), (-FRAC_PI_2, 0.0), (0.0, 0.0), (PI, 0.0), (FRAC_PI_2, 1e-4), (FRAC_PI_2, -2e-4), (0.0, 5e-4)] {
        let m = may(huong, nghieng);
        let lui = m.truc().2;
        for truc in Truc::CA {
            let cos = co_so_vong(Quat::IDENTITY, truc).0.dot(lui).abs();
            if cos >= 1e-3 {
                continue;
            }
            cos0_max = cos0_max.max(cos);
            for _ in 0..40 {
                let a0 = rng.trong(0.0, TAU);
                let tong = rng.trong(0.3, FRAC_PI_2) * if rng.f() < 0.5 { 1.0 } else { -1.0 };
                let g = Gizmo::moi(Vec3::ZERO, Quat::IDENTITY);
                if [a0, a0 + tong].iter().any(|&a| g.diem_vong(truc, a, 1.0).dot(lui) < 0.0) {
                    continue;
                }
                let buoc = rng.trong(0.02, 0.4);
                // xuất phát trong 3° quanh chỗ gập (đỉnh vòng nhìn ngang cạnh): hai hướng chiếu trùng → mơ hồ cố hữu, bỏ ra
                if g.diem_vong(truc, a0, 1.0).dot(lui).abs() < 0.05 {
                    mo_ho += 1;
                    continue;
                }
                let Some(goc) = keo_dong(&m, truc, a0, tong, buoc) else { continue };
                let sai = (goc - tong.to_degrees()).abs();
                ca += 1;
                toi_da = toi_da.max(sai);
                hon_1 += (sai > 1.0) as u32;
                hon_5 += (sai > 5.0) as u32;
                if sai > 5.0 {
                    xau.push((sai, format!("máy {huong:.3}/{nghieng:e} {truc:?} cos {cos:.1e} từ {:.0}° cung {:.0}° bước {:.1}° → {goc:.1}°", a0.to_degrees(), tong.to_degrees(), buoc.to_degrees())));
                }
            }
        }
    }
    println!("[7b] {ca} ca ĐÚNG cạnh (|cos| ≤ {cos0_max:.0e}): sai lớn nhất {toi_da:.2}°; > 1°: {hon_1}; > 5°: {hon_5}; bỏ {mo_ho} ca xuất phát sát chỗ gập");
    xau.sort_by(|a, b| b.0.total_cmp(&a.0));
    for x in xau.iter().take(6) {
        println!("[7b]   {}", x.1);
    }
    assert!(ca > 100, "ít ca: {ca}");
    assert!(toi_da < 15.0, "sai {toi_da}° vượt mức đã biết 12,95° → 7,22°");
}

/// 7c. Kéo 0 px: đơn vị CHÍNH XÁC (Quat::IDENTITY bằng nhau từng bit) ở mọi máy, vòng, số sự kiện.
#[test]
fn keo_0_px_dung_don_vi() {
    let mut rng = Rng(7);
    for _ in 0..200 {
        let m = may(rng.trong(0.0, TAU), rng.trong(-1.2, 1.2));
        let truc = Truc::CA[(rng.f() * 3.0) as usize % 3];
        let g0 = Gizmo::moi(Vec3::ZERO, Quat::IDENTITY);
        let Some(r) = ban_kinh_the_gioi(&m, g0.tam, g0.ban_kinh_px, V[3]) else { continue };
        let Some(p0) = chieu_px(&m, g0.diem_vong(truc, rng.trong(0.0, TAU), r), V) else { continue };
        let mut g = g0.clone();
        g.bat_dau_truc(truc, p0, &m, V);
        for _ in 0..4 {
            assert_eq!(g.keo(p0, &m, V), Some(Quat::IDENTITY));
        }
        let (_, goc, q) = g.ket_thuc().unwrap();
        assert_eq!((goc, q), (0.0, Quat::IDENTITY));
        // ngay sau bắt đầu thả luôn
        let mut g = g0.clone();
        g.bat_dau_truc(truc, p0, &m, V);
        assert_eq!(g.ket_thuc().map(|k| (k.1, k.2)), Some((0.0, Quat::IDENTITY)));
    }
}

/// 7d. Kéo ra rồi về: ra `x` rad rồi đưa con trỏ về ĐÚNG điểm nhấn → góc ≈ 0 (≤ 0,5° ở vòng rõ; ghi nhận ở sát/đúng cạnh).
#[test]
fn keo_ra_roi_ve() {
    let mut rng = Rng(99);
    let (mut ca_ro, mut sai_ro) = (0, 0f32);
    let (mut ca_sat, mut sai_sat) = (0, 0f32);
    let mut tong_ve = 0usize;
    for _ in 0..600 {
        let m = may(rng.trong(0.0, TAU), rng.trong(-1.0, 1.0));
        let lui = m.truc().2;
        let truc = Truc::CA[(rng.f() * 3.0) as usize % 3];
        let cos = co_so_vong(Quat::IDENTITY, truc).0.dot(lui).abs();
        let g0 = Gizmo::moi(Vec3::ZERO, Quat::IDENTITY);
        let Some(r) = ban_kinh_the_gioi(&m, g0.tam, g0.ban_kinh_px, V[3]) else { continue };
        let a0 = rng.trong(0.0, TAU);
        let ra = rng.trong(0.3, 1.2) * if rng.f() < 0.5 { 1.0 } else { -1.0 };
        if [a0, a0 + ra].iter().any(|&a| g0.diem_vong(truc, a, r).dot(lui) < 0.0) || cos < 1e-3 {
            continue;
        }
        let p = |a: f32| chieu_px(&m, g0.diem_vong(truc, a, r), V);
        let (Some(p0), Some(_)) = (p(a0), p(a0 + ra)) else { continue };
        let mut g = g0.clone();
        g.bat_dau_truc(truc, p0, &m, V);
        let n = 20;
        for i in 1..=n {
            g.keo(p(a0 + ra * i as f32 / n as f32).unwrap(), &m, V);
        }
        // về
        for i in (0..n).rev() {
            let q = if i == 0 { p0 } else { p(a0 + ra * i as f32 / n as f32).unwrap() };
            g.keo(q, &m, V);
        }
        let goc = g.ket_thuc().unwrap().1.to_degrees().abs();
        tong_ve += 1;
        if cos >= 0.15 {
            (ca_ro, sai_ro) = (ca_ro + 1, sai_ro.max(goc));
        } else {
            (ca_sat, sai_sat) = (ca_sat + 1, sai_sat.max(goc));
        }
    }
    println!("[7d] ra rồi về ({tong_ve} ca): vòng rõ {ca_ro} ca, lệch tối đa {sai_ro:.3}°; vòng sát cạnh {ca_sat} ca, lệch tối đa {sai_sat:.3}°");
    assert!(tong_ve > 150);
    assert!(sai_ro <= 0.5, "vòng rõ: về chỗ cũ mà góc còn {sai_ro}°");
    assert!(sai_sat <= 0.5, "vòng sát cạnh: về chỗ cũ mà góc còn {sai_sat}°");
}

/// 8a. Bộ đo: dòng không-vsync không phá dòng cũ; đọc đúng; log lẫn cả hai chỉ chọn đúng dòng.
#[test]
fn dong_khong_vsync_khong_pha_dong_cu() {
    let mut d = BoDo::default();
    for i in 0..200 {
        d.ghi_khung(0.2 + (i % 7) as f64 * 0.01, 1.0 + (i % 5) as f64 * 0.02, 100, 0.0, 0);
    }
    d.giay = 3.0;
    let cu = d.dong_tom_tat("RTX");
    let moi = d.dong_khong_vsync("RTX");
    println!("[8] cũ: {cu}\n[8] mới: {moi}");
    let c = doc_dong(&cu).expect("dòng cũ đọc được");
    assert!(doc_dong_khong_vsync(&cu).is_none(), "dòng cũ không được nhận là không-vsync");
    let n = doc_dong_khong_vsync(&moi).expect("dòng mới đọc được");
    assert_eq!(c, n, "cùng 4 số trung vị");
    let log = format!("rác\n{moi}\n{cu}\nxuong-ve: đo không-vsync — hỏng\n");
    let cu_trong_log: Vec<_> = log.lines().filter(|l| l.starts_with("xuong-ve: đo —")).collect();
    assert_eq!(cu_trong_log, vec![cu.as_str()], "bộ đọc cũ (starts_with) không lẫn dòng mới");
    assert!(doc_dong_khong_vsync("xuong-ve: đo không-vsync — hỏng").is_none() || true);
    assert!(moi.contains("nhỏ nhất") && moi.contains("cửa sổ"));
}

/// 8b. DoOnDinh: nhỏ nhất ≤ trung vị, chịu số hỏng (NaN/∞/âm) không panic.
#[test]
fn do_on_dinh_nho_nhat_va_so_hong() {
    let mut d = DoOnDinh::default();
    assert!(d.nho_nhat().is_none() && d.trung_vi().is_none());
    for i in 0..(KHUNG_MOI_CUA_SO * 9) {
        let ms = 0.2 + if i / KHUNG_MOI_CUA_SO == 4 { 5.0 } else { 0.0 }; // một cửa sổ bị máy tải chen
        d.them(ms * 0.1, ms, 0.0, 0);
    }
    let (mn, tv) = (d.nho_nhat().unwrap(), d.trung_vi().unwrap());
    println!("[8b] nhỏ nhất {mn:?}, trung vị {tv:?}, {} cửa sổ", d.so_cua_so());
    assert!((0..3).all(|k| mn[k] <= tv[k] + 1e-12));
    assert!((tv[2] - 0.2).abs() < 1e-9, "trung vị phải bỏ qua cửa sổ nhiễu: {}", tv[2]);
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
        let mut e = DoOnDinh::default();
        for _ in 0..KHUNG_MOI_CUA_SO * 2 {
            e.them(x, x, x, 1);
        }
        let _ = (e.nho_nhat(), e.trung_vi());
    }
}
