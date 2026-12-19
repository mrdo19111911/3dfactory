//! TOC-1.5 (`suy_luoi`) trên thân giả: trụ kín r = 0.10 (đáy/đỉnh phẳng) và thân bo tròn mặt cắt elip.

mod do_suy;

use xuong_kieu::kieu::Quat;
use xuong_va_cham::gia::*;
use xuong_va_cham::kieu::*;
use xuong_va_cham::suy_luoi::*;

const TEN: [&str; 3] = ["hong", "nguc", "dau"];

fn suy(t: &ThanGia) -> BoVaCham {
    suy_tu_luoi(&t.khung, &ma_tran_nghi(&t.khung), &t.dinh, &t.tam, &t.da, &TEN)
}

/// Thân bo tròn hai đầu (bán cầu r 0.12 ở y 0.9 và y 1.7), mặt cắt elip rx = 1.25·ρ, rz = ρ, khung/da như trụ.
fn than_elip_bo_tron() -> ThanGia {
    let mut t = than_tru_gia();
    let vong: Vec<(f32, f32)> = (1..96)
        .map(|i| {
            let y = 0.9 + 0.8 * i as f32 / 96.0;
            let d = (y - 0.9).min(1.7 - y);
            (y, if d < 0.1 { (0.01 - (0.1 - d).powi(2)).max(0.0).sqrt() } else { 0.1 })
        })
        .collect();
    let (dinh, tam) = luoi_tron_xoay(Vec3::ZERO, &vong, 48, 0.9, 1.7);
    let goc = than_tru_gia();
    t.dinh = dinh.iter().map(|p| Vec3::new(1.25 * p.x, p.y, p.z)).collect();
    t.tam = tam;
    // Da: theo y như `than_tru_gia` (nội suy giữa tâm xương 1.05 / 1.325 / 1.575).
    t.da = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    for p in &t.dinh {
        let k = goc.dinh.iter().position(|q| q.y >= p.y).unwrap_or(goc.dinh.len() - 1);
        let (xs, ws) = goc.da.hang(k);
        t.da.xuong.extend_from_slice(xs);
        t.da.trong_so.extend_from_slice(ws);
        t.da.con_tro.push(t.da.xuong.len() as u32);
    }
    t
}

#[test]
fn tru_ban_kinh_bao_loi() {
    let t = than_tru_gia();
    let bo = suy(&t);
    assert_eq!(bo.nhom.iter().map(|n| n.0.as_str()).collect::<Vec<_>>(), TEN);
    for k in 0..2 {
        // Hình đầu tiên (phủ nhiều nhất) của xương thân là viên nang dọc trục, r = r thật.
        let HinhVaCham::VienNang(v) = bo.hinh[bo.nhom[k].1[0] as usize] else { panic!("{}: phải là viên nang", TEN[k]) };
        println!("r suy {} = {:.5}", TEN[k], v.r);
        assert!((v.r - 0.100).abs() <= 0.002, "r = {}", v.r);
    }
    println!("trụ kín r 0.10:");
    let bang = do_suy::do_bo(&bo, &t.khung, &ma_tran_nghi(&t.khung), &t.dinh, &t.tam, &t.da);
    for (ten, _, bao, loi, _) in &bang {
        assert!(*loi <= 0.010, "{ten} lồi {loi}");
        // Đáy/đỉnh PHẲNG (góc 90°): xương đầu chuỗi cần thêm cầu nhỏ quanh mép; vẫn phải ≥ 90 %.
        assert!(*bao >= 0.90, "{ten} bao {bao}");
    }
}

#[test]
fn elip_bo_tron_bao_loi() {
    let t = than_elip_bo_tron();
    let bo = suy(&t);
    println!("thân elip bo tròn (rx 0.125, rz 0.10):");
    let bang = do_suy::do_bo(&bo, &t.khung, &ma_tran_nghi(&t.khung), &t.dinh, &t.tam, &t.da);
    assert_eq!(bang.len(), 3);
    for (ten, _, bao, loi, _) in &bang {
        assert!(*bao >= 0.90, "{ten} bao {bao}");
        assert!(*loi <= 0.010, "{ten} lồi {loi}");
    }
}

#[test]
fn bat_bien_xoay_doi_va_lap_lai() {
    let t = than_elip_bo_tron();
    let goc = suy(&t);
    assert_eq!(format!("{goc:?}"), format!("{:?}", suy(&t)), "lặp lại từng bit");
    let m = Mat4::from_rotation_translation(Quat::from_rotation_x(0.7) * Quat::from_rotation_y(-1.1), Vec3::new(0.3, -0.2, 1.5));
    let mt: Vec<Mat4> = ma_tran_nghi(&t.khung).iter().map(|x| m * *x).collect();
    let dinh: Vec<Vec3> = t.dinh.iter().map(|&p| m.transform_point3(p)).collect();
    let moi = suy_tu_luoi(&t.khung, &mt, &dinh, &t.tam, &t.da, &TEN);
    // Lệch số học f32 có thể đổi lựa chọn tham lam (hình khác, số hình ±1): không đòi trùng hình, chỉ đòi
    // sau xoay+dời VẪN đạt cả hai tiêu chí (đo trong hệ đã xoay).
    let a = do_suy::do_bo(&goc, &t.khung, &ma_tran_nghi(&t.khung), &t.dinh, &t.tam, &t.da);
    let b = do_suy::do_bo(&moi, &t.khung, &mt, &dinh, &t.tam, &t.da);
    for (x, y) in a.iter().zip(&b) {
        assert!(x.0 == y.0 && y.2 >= 0.90 && y.3 <= 0.010, "{x:?} vs {y:?}");
    }
}

#[test]
fn bien_khong_panic() {
    let t = than_tru_gia();
    let mut mt = ma_tran_nghi(&t.khung);
    mt[0] = Mat4::ZERO;
    assert_eq!(suy_tu_luoi(&t.khung, &mt, &t.dinh, &t.tam, &t.da, &TEN).nhom.len(), 2);
    let rong = Da { con_tro: vec![0], xuong: vec![], trong_so: vec![] };
    assert!(suy_tu_luoi(&t.khung, &mt, &t.dinh, &t.tam, &rong, &TEN).hinh.is_empty());
    assert!(suy_tu_luoi(&t.khung, &mt, &[], &[], &t.da, &TEN).hinh.is_empty());
    // Tam giác trỏ ra ngoài mảng đỉnh bị bỏ, không panic.
    let mut tam = t.tam.clone();
    tam.push([0, 1, 999_999]);
    assert_eq!(suy_tu_luoi(&t.khung, &ma_tran_nghi(&t.khung), &t.dinh, &tam, &t.da, &TEN), suy(&t));
}
