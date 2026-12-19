//! Kiểm VAI-1.8 (`buoc`): dải 20 cm ghim 2 góc 600 khung (giãn max < 3 %, tb < 0,5 %, E(t) ≤ E(0) + 1 %),
//! 10⁴ khung không NaN, chạy lại trùng từng bit (`bam_f32`), báo lỗi NaN không lan, đo tốc độ (`#[ignore]`).
//! Mọi toạ độ ở hệ cục bộ nhân vật (|x| ≲ 2 m).

use std::time::Instant;
use xuong_kieu::kieu::bam_f32;
use xuong_pbd::buoc::{buoc, BoGiai, LoiBuoc};
use xuong_pbd::kieu::*;
use xuong_pbd::{dung, gia, so_do};

const DT: f32 = 1.0 / 60.0;

/// Cấu hình so sánh: 32 bước con × 1 vòng, uốn mọi bước con ("Small Steps", Macklin 2019). Tiêu chí VAI-1.8
/// đo trên MẶC ĐỊNH (16 × 1, xem `ThamSoVai::default`); 4 × 8 cũ cho giãn max ~14 %.
const TS_DAI: ThamSoVai = ThamSoVai {
    buoc_con: 32,
    vong: 1,
    trong_luc: Vec3::new(0.0, -9.81, 0.0),
    tat_dan: 0.1,
    day: 0.005,
    ma_sat: MA_SAT,
    van_toc_max: VAN_TOC_MAX,
    chu_ky_uon: 1,
    keo_sau: 0,
    phia_vung: false,
    gioi_han_gian: 0.0,
    phia_cu: false,
};

/// Dải `so_o` × `so_o` ô cạnh 20 cm TREO đứng trong mặt XY (đỉnh trên ở y = 0,5 m), ghim CỨNG 2 góc trên
/// tại chỗ (cách nhau đúng độ dài nghỉ của mép trên).
fn dai_ghim_o(so_o: usize) -> (Vai, Vec<RangBuocKeo>, Vec<RangBuocUon>, Vec<Ghim>) {
    let (phang, tam) = gia::luoi_vuong(so_o, gia::DAI_CANH, Vec3::ZERO);
    let dinh: Vec<Vec3> = phang.iter().map(|p| Vec3::new(p.x - 0.1, 0.5 - p.z, 0.0)).collect();
    let (v, k, u) = dung::dung(&dinh, &tam, 0.2);
    let g = [0usize, so_o].map(|i| Ghim { dinh: i as u32, dich: dinh[i], mem: 0.0 }).to_vec();
    (v, k, u, g)
}

fn dai_ghim() -> (Vai, Vec<RangBuocKeo>, Vec<RangBuocUon>, Vec<Ghim>) {
    dai_ghim_o(gia::DAI_SO_O)
}
fn bam_vai(v: &Vai) -> u64 {
    let f: Vec<f32> = v.x.iter().chain(&v.v).flat_map(|p| p.to_array()).collect();
    bam_f32(&f)
}

/// Chạy `so_khung` khung; trả (vải, giãn max mọi khung, giãn tb max mọi khung, E(0), max E(t), tổng đếm).
fn chay(so_o: usize, so_khung: usize, ts: &ThamSoVai) -> (Vai, f64, f64, f64, f64, DemBoQua) {
    let (mut v, k, u, g) = dai_ghim_o(so_o);
    let e0 = so_do::nang_luong(&so_do::do_vai(&v, &k, ts.trong_luc));
    let (mut gmax, mut gtb, mut emax) = (0.0f64, 0.0f64, f64::MIN);
    let mut bg = BoGiai::default();
    let mut tong = DemBoQua::default();
    for _ in 0..so_khung {
        let d = bg.buoc(&mut v, &k, &u, &g, &gia::KhongVat, ts, DT).expect("không NaN");
        tong.keo += d.keo + d.uon + d.ghim + d.va_cham;
        tong.kep_uon += d.kep_uon;
        tong.kep_van_toc += d.kep_van_toc;
        let s = so_do::do_vai(&v, &k, ts.trong_luc);
        assert!(!s.nan);
        gmax = gmax.max(s.gian_max);
        gtb = gtb.max(s.gian_tb);
        emax = emax.max(so_do::nang_luong(&s));
    }
    (v, gmax, gtb, e0, emax, tong)
}

#[test]
fn dai_ghim_2_goc_600_khung() {
    let (v, gmax, gtb, e0, emax, dem) = chay(gia::DAI_SO_O, 600, &ThamSoVai::default());
    let y_min = v.x.iter().map(|p| p.y).fold(f32::MAX, f32::min);
    println!("600 khung: gian max {gmax:.3e}, gian tb max {gtb:.3e}, E0 {e0:.6e}, max E(t) {emax:.6e}, y_min {y_min:.4}, {dem:?}");
    assert!(gmax < 0.03 && gtb < 0.005, "giãn max {gmax}, tb {gtb}");
    assert!(emax <= e0 + 0.01 * e0.abs(), "năng lượng tăng: {emax} > {e0}");
    // Hai góc ghim lệch đích 0 tuyệt đối; dải vẫn treo dưới ghim.
    assert!(y_min > 0.25 && y_min < 0.3, "y_min = {y_min}");
    let (_, _, _, g) = dai_ghim();
    assert!(g.iter().all(|r| v.x[r.dinh as usize] == r.dich));
    assert_eq!(dem.keo, 0, "bỏ qua suy biến");
}

/// Giới hạn giãn (`ThamSoVai::gioi_han_gian`, VAI-3.6 vòng 6): dải treo cấu hình rẻ 2 bước con × 1 vòng (không có giới
/// hạn: giãn 62 %) → bật 1 %: giãn mọi khung < 2 % (đo 1,27 %: phép chiếu lặp tối đa `LUOT_GIOI_HAN` lượt chưa hội tụ
/// hết trên dải ghim 2 góc; giới hạn là phép chiếu lặp, không phải bảo đảm tuyệt đối).
#[test]
fn gioi_han_gian_chan_tren() {
    let re = ThamSoVai { buoc_con: 2, ..ThamSoVai::default() };
    let (_, g_tat, ..) = chay(gia::DAI_SO_O, 60, &re);
    let (_, g_bat, ..) = chay(gia::DAI_SO_O, 60, &ThamSoVai { gioi_han_gian: 0.01, ..re });
    println!("giãn max: tắt {g_tat:.4}, bật 1 % {g_bat:.4}");
    assert!(g_tat > 0.01, "ca thử phải giãn > 1 % khi tắt ({g_tat})");
    assert!(g_bat < 0.02 && g_bat < g_tat / 10.0, "bật giới hạn 1 %: {g_bat}");
}

#[test]
fn lap_lai_tung_bit() {
    let ts = ThamSoVai::default();
    let (a, b) = (chay(gia::DAI_SO_O, 120, &ts).0, chay(gia::DAI_SO_O, 120, &ts).0);
    assert_eq!(bam_vai(&a), bam_vai(&b));
    // Hàm tiện dụng `buoc` (bộ đệm mới mỗi khung) cho đúng cùng kết quả với `BoGiai::buoc`.
    let (mut c, k, u, g) = dai_ghim();
    for _ in 0..120 {
        buoc(&mut c, &k, &u, &g, &gia::KhongVat, &ts, DT).unwrap();
    }
    assert_eq!(bam_vai(&a), bam_vai(&c));
}

/// 10⁴ khung (≈ 2,8 phút mô phỏng) không NaN, năng lượng không tăng. Debug chạy dải 8 × 8 ô, cấu hình rẻ
/// 1 × 2; bản đủ (21 × 21 đỉnh, 32 × 1 và mặc định 4 × 8) ở test `#[ignore]` dưới.
#[test]
fn muoi_nghin_khung_khong_nan_re() {
    let ts = ThamSoVai { buoc_con: 1, vong: 2, ..ThamSoVai::default() };
    let (v, gmax, _, e0, emax, _) = chay(8, 10_000, &ts);
    println!("10^4 khung 1x2: gian max {gmax:.3e}, E0 {e0:.4e}, max E {emax:.4e}");
    assert!(v.x.iter().chain(&v.v).all(|p| p.is_finite()));
    assert!(emax <= e0 + 0.01 * e0.abs());
}

#[test]
#[ignore = "chạy release: cargo test --release -p xuong-pbd --test buoc -- --ignored"]
fn muoi_nghin_khung_khong_nan_mac_dinh() {
    let (v, gmax, gtb, e0, emax, _) = chay(gia::DAI_SO_O, 10_000, &TS_DAI);
    println!("10^4 khung 32x1: gian max {gmax:.3e}, tb {gtb:.3e}, E0 {e0:.4e}, max E {emax:.4e}");
    assert!(v.x.iter().chain(&v.v).all(|p| p.is_finite()));
    assert!(gmax < 0.03 && gtb < 0.005 && emax <= e0 + 0.01 * e0.abs());
    let (v, gmax, gtb, e0, emax, _) = chay(gia::DAI_SO_O, 10_000, &ThamSoVai::default());
    println!("10^4 khung mac dinh 16x1: gian max {gmax:.3e}, tb {gtb:.3e}, E0 {e0:.4e}, max E {emax:.4e}");
    assert!(v.x.iter().chain(&v.v).all(|p| p.is_finite()) && emax <= e0 + 0.01 * e0.abs());
    assert!(gmax < 0.03 && gtb < 0.005, "mặc định: giãn max {gmax}, tb {gtb}");
}

/// Lưới 5k (đủ lớn để dùng nhóm luồng): 1, 3, 8 luồng cho kết quả TRÙNG TỪNG BIT, chạy lại cũng trùng.
#[test]
fn song_song_trung_bit_moi_so_luong() {
    let (dinh, tam) = gia::luoi_5k();
    let (v0, k, u) = dung::dung(&dinh, &tam, 0.2);
    assert!(u.len() >= xuong_pbd::buoc::NGUONG_SONG_SONG);
    let g = [0usize, 70].map(|i| Ghim { dinh: i as u32, dich: dinh[i], mem: 0.0 }).to_vec();
    let chay = |so: usize| {
        let (mut v, mut bg) = (v0.clone(), BoGiai::voi_so_luong(so));
        for _ in 0..3 {
            bg.buoc(&mut v, &k, &u, &g, &gia::KhongVat, &ThamSoVai::default(), DT).unwrap();
        }
        bam_vai(&v)
    };
    let mot = chay(1);
    assert_eq!(mot, chay(3));
    assert_eq!(mot, chay(8));
    assert_eq!(mot, chay(8));
}

#[test]
fn bao_loi_khong_lan() {
    let (mut v, k, u, g) = dai_ghim();
    let ts = ThamSoVai::default();
    // Tham số sai: không đổi gì.
    let truoc = bam_vai(&v);
    assert_eq!(buoc(&mut v, &k, &u, &g, &gia::KhongVat, &ts, 0.0), Err(LoiBuoc::ThamSoSai));
    let ts0 = ThamSoVai { vong: 0, ..ts };
    assert_eq!(buoc(&mut v, &k, &u, &g, &gia::KhongVat, &ts0, DT), Err(LoiBuoc::ThamSoSai));
    assert_eq!(bam_vai(&v), truoc);
    // Trọng lực vô hạn → v, x thành ∞ trong bước con 0 → báo lỗi, trả trạng thái về đầu bước con.
    let ts_inf = ThamSoVai { trong_luc: Vec3::new(0.0, f32::NEG_INFINITY, 0.0), ..ts };
    let r = buoc(&mut v, &k, &u, &g, &gia::KhongVat, &ts_inf, DT);
    assert!(matches!(r, Err(LoiBuoc::KhongHuuHan { buoc_con: 0, .. })), "{r:?}");
    assert_eq!(bam_vai(&v), truoc);
    // Đầu vào hỏng: báo đúng đỉnh, không chạy.
    v.v[7] = Vec3::new(f32::NAN, 0.0, 0.0);
    assert_eq!(buoc(&mut v, &k, &u, &g, &gia::KhongVat, &ts, DT), Err(LoiBuoc::DauVaoHong { dinh: 7 }));
}

#[test]
fn kep_van_toc_dem() {
    // Rơi tự do 2 s không vật: v ≈ 19 m/s; kẹp 5 m/s → |v| ≤ 5 và có đếm.
    let (mut v, k, u, _) = dai_ghim();
    let ts = ThamSoVai { van_toc_max: 5.0, ..ThamSoVai::default() };
    let mut dem = 0;
    let mut bg = BoGiai::default();
    for _ in 0..120 {
        dem += bg.buoc(&mut v, &k, &u, &[], &gia::KhongVat, &ts, DT).unwrap().kep_van_toc;
    }
    let vmax = v.v.iter().map(|p| p.length()).fold(0.0f32, f32::max);
    assert!(vmax <= 5.0 * (1.0 + 1e-6) && dem > 0, "{vmax} {dem}");
}

/// VAI-1.9 (chữ sửa 2026-12-11, quyết định người dùng): lưới 5k đỉnh, cấu hình MẶC ĐỊNH, 4 LUỒNG, ghim 2 góc,
/// không vật — ms/khung < 8 (chỉ khẳng định ở release; bảng đủ cấu hình: `cargo bench -p xuong-pbd --bench pbd`).
#[test]
#[ignore = "đo tốc độ: cargo test --release -p xuong-pbd --test buoc -- --ignored --nocapture"]
fn toc_do_luoi_5k() {
    let (dinh, tam) = gia::luoi_5k();
    let (mut v, k, u) = dung::dung(&dinh, &tam, 0.2);
    let g = [0usize, 70].map(|i| Ghim { dinh: i as u32, dich: dinh[i], mem: 0.0 }).to_vec();
    let ts = ThamSoVai::default();
    let mut bg = BoGiai::voi_so_luong(4);
    for _ in 0..10 {
        bg.buoc(&mut v, &k, &u, &g, &gia::KhongVat, &ts, DT).unwrap();
    }
    let n = 60;
    let t = Instant::now();
    for _ in 0..n {
        bg.buoc(&mut v, &k, &u, &g, &gia::KhongVat, &ts, DT).unwrap();
    }
    let ms = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
    println!("luoi_5k ({} dinh, {} keo, {} uon): {ms:.3} ms/khung (mac dinh, 4 luong)", v.x.len(), k.len(), u.len());
    assert!(cfg!(debug_assertions) || ms < 8.0, "{ms} ms/khung");
}
