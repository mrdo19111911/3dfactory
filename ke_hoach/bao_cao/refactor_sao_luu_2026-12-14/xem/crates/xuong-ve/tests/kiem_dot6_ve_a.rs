//! KIỂM ĐỘC LẬP ĐỢT 6 (xuong-ve, phần A): nền tường minh, sampler dị hướng, tóc alpha-to-coverage, da mặt sau/uv hỏng, ACES kẹp.
//! Không GPU → phần GPU in "BỎ QUA". Ảnh thử ghi vào `kiem/anh_moi/kiem_dot6/`.
mod kiem_chung;
use kiem_chung::*;
use xuong_ve::kieu::*;
use xuong_ve::nen::{NEN_APP, NEN_KIEM_CU};
use xuong_ve::thiet_bi::so_loi_gpu;
use xuong_ve::tong_mau::{ra_man, tong_aces};
use xuong_ve::vat_lieu::TROI_CU;

fn luu(a: &AnhRgba8, ten: &str) {
    let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot6");
    let _ = std::fs::create_dir_all(&d);
    let _ = std::fs::write(d.join(ten), xuong_anh::png::ghi_png(a).unwrap());
}

const R: f32 = 0.1;
fn hop() -> (Vec3, Vec3) {
    (Vec3::splat(-R), Vec3::splat(R))
}
fn luma(p: [u8; 3]) -> f32 {
    0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32
}

/// 1. Nền: biến thể quyết định đường vẽ, KHÔNG so giá trị — DaiMau(đúng bằng giá trị TroiCu) phải đi đường MỚI.
#[test]
fn nen_chon_theo_bien_the_khong_theo_gia_tri() {
    assert!(NEN_KIEM_CU.duong_cu() && !NEN_APP.duong_cu());
    let (t, d) = TROI_CU;
    assert!(!Nen::DaiMau(t, d).duong_cu(), "DaiMau bằng giá trị TroiCu vẫn phải đường mới");
    assert_eq!(Nen::DaiMau(t, d).tren_duoi(), Nen::TroiCu.tren_duoi());
    assert!(Nen::default().duong_cu(), "ghi nhận: Nen::default() = TroiCu");
    if !co_gpu() {
        return;
    }
    let (rong, cao) = (160, 120);
    let m = may_cho(hop(), rong, cao);
    let canh = |nen: Nen, san: bool| {
        let mut x = Dong::moi(cau(R, false), hop(), |_| VatLieu::Don([0.6; 3]));
        x.nen = nen;
        x.san = san;
        ve1(x, rong, cao, &m)
    };
    let (cu, moi) = (canh(Nen::TroiCu, true), canh(Nen::DaiMau(t, d), true));
    let (n, p) = lech(&cu, &moi, 2);
    println!("[1] TroiCu vs DaiMau(cùng giá trị), san=true: {n} điểm lệch ({p:.1} %)");
    assert!(n > 2000, "hai đường phải khác hẳn nhau dù cùng giá trị màu");
    let (app, goc) = (canh(NEN_APP, true), canh(Nen::DaiMau([0.36, 0.4, 0.5], [0.08, 0.08, 0.1]), true));
    assert_eq!(lech(&app, &goc, 0).0, 0, "NEN_APP ≡ DaiMau tương ứng");
    // đường cũ không có sàn đặc + bóng tiếp xúc: `san` bật/tắt khác nhau ở đường mới
    let (m1, m0) = (canh(NEN_APP, true), canh(NEN_APP, false));
    println!("[1] NEN_APP san bật/tắt lệch {} điểm", lech(&m1, &m0, 2).0);
    assert!(lech(&m1, &m0, 2).0 > 500);
    luu(&cu, "n1_troi_cu.png");
    luu(&moi, "n1_dai_mau_cung_gia_tri.png");
    assert_eq!(so_loi_gpu(), 0);
}

/// 2a. Sampler dị hướng 16 + mip: tấm bàn cờ (ô 4 texel) THU NHỎ mạnh. Chuẩn = ảnh vẽ 4× rồi lấy trung bình hộp.
/// Đo độ lệch chuẩn (độ tương phản còn lại, moiré) trong ruột tấm so với chuẩn + sai trung bình theo khối 8×8.
#[test]
fn vai_thu_nho_it_moire_so_voi_sieu_mau() {
    if !co_gpu() {
        return;
    }
    assert_eq!(xuong_ve::nhom_anh_vl::DI_HUONG, 16);
    let hop_t = (Vec3::new(-1.0, -1.0, -0.01), Vec3::new(1.0, 1.0, 0.01));
    let ban_co = anh_o(256, [255, 255, 255, 255], [20, 20, 20, 255], true);
    for (ten, huong, nghieng, so_o) in [("chính diện thu 8×", 0.0f32, 0.0f32, 8.0f32), ("xiên 23°", 0.4, 0.12, 8.0), ("xiên 10°", 0.2, 0.05, 8.0)] {
        let mk = |ti: u32| {
            let mut d = Dong::moi(tam(1.0, true), hop_t, |ids| VatLieu::Vai(VlVai { mau: ids[0], mau_goc: [1.0; 3], bong_mo: 0.0, ..VlVai::default() }));
            d.anh = vec![ban_co.clone()];
            d.den = den_x(0.0);
            d.den[0].huong = -Vec3::Z;
            d.den[0].cuong_do = 2.0;
            let mut m = may_cho(hop_t, 256 * ti, 160 * ti);
            m.nghieng = nghieng;
            m.huong = huong;
            m.khoang_cach *= so_o / 8.0 * 1.0;
            ve1(d, 256 * ti, 160 * ti, &m)
        };
        let (a1, a4) = (mk(1), mk(4));
        let tb = |x: u32, y: u32, k: usize| -> f32 { (0..16).map(|i| a4.dl[(((y * 4 + i / 4) * 1024 + x * 4 + i % 4) * 4) as usize + k] as f32).sum::<f32>() / 16.0 };
        let (mut s1, mut s2, mut n1) = (vec![], vec![], 0);
        let mut chuan = AnhRgba8 { rong: 256, cao: 160, dl: vec![255; 256 * 160 * 4], srgb: true };
        for y in 0..160u32 {
            for x in 0..256u32 {
                let t = tb(x, y, 1);
                let p = ((y * 256 + x) * 4) as usize;
                chuan.dl[p..p + 3].fill(t as u8);
                // ruột tấm: bốn lân cận trong ảnh 4× đều không đen
                if (1..255).contains(&x) && (1..159).contains(&y) && [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|&(dx, dy)| tb((x as i32 + dx) as u32, (y as i32 + dy) as u32, 1) > 15.0) {
                    s1.push(a1.dl[p + 1] as f64);
                    s2.push(t as f64);
                    n1 += 1;
                }
            }
        }
        let sd = |v: &[f64]| {
            let m = v.iter().sum::<f64>() / v.len() as f64;
            (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt()
        };
        println!("[2] vải {ten}: {n1} điểm ruột; độ lệch chuẩn ảnh 1× = {:.1}, chuẩn siêu mẫu = {:.1}", sd(&s1), sd(&s2));
        luu(&a1, &format!("v2_vai_{}_1x.png", huong));
        luu(&chuan, &format!("v2_vai_{}_chuan.png", huong));
        assert!(n1 > 3000, "{ten}: tấm phải thấy được");
        assert!(sd(&s1) <= sd(&s2) * 1.5 + 12.0, "{ten}: moiré — độ tương phản {:.1} vs chuẩn {:.1}", sd(&s1), sd(&s2));
    }
    assert_eq!(so_loi_gpu(), 0);
}

/// 2b. Tóc thẻ alpha sọc 50 % khi THU NHỎ: độ phủ trung bình (so với tóc đặc) phải ~0,5 ở mọi mức thu nhỏ (alpha-to-coverage).
#[test]
fn toc_thu_nho_giu_do_phu_trung_binh() {
    if !co_gpu() {
        return;
    }
    let n = 64u32;
    let soc = AnhRgba8 { rong: n, cao: n, dl: (0..n * n).flat_map(|i| [255, 255, 255, if i % n % 2 == 0 { 255 } else { 0 }]).collect(), srgb: false };
    let dac = anh_phang(n, [255, 255, 255, 255], false);
    let hop_t = (Vec3::new(-0.1, -0.1, -0.01), Vec3::new(0.1, 0.1, 0.01));
    let mut lech_n = 0;
    for px in [64u32, 48, 32, 24, 16, 8, 5] {
        let ve = |a: &AnhRgba8| {
            let mut d = Dong::moi(tam(0.1, true), hop_t, |ids| VatLieu::Toc(VlToc { anh_alpha: ids[0], mau: [0.9; 3], ..VlToc::default() }));
            d.anh = vec![a.clone()];
            d.den = den_x(2.0);
            d.den[0].huong = -Vec3::Z;
            let mut m = may_cho(hop_t, px, px);
            m.vua_khung(hop_t);
            ve1(d, px, px, &m)
        };
        let (a, b) = (ve(&soc), ve(&dac));
        luu(&b, &format!("t2_toc_dac_{px}.png"));
        println!("[2b] giữa: sọc {:?}, đặc {:?}", giua(&a), giua(&b));
        let (mut sa, mut sb) = (0.0f64, 0.0f64);
        let lo = px / 4;
        for y in lo..px - lo {
            for x in lo..px - lo {
                sa += luma(diem(&a, x, y)) as f64;
                sb += luma(diem(&b, x, y)) as f64;
            }
        }
        println!("[2b] tóc sọc 50 % ở {px}px: tỉ lệ sáng (giá trị đã mã hoá sRGB; trộn MSAA diễn ra ở không gian này) so với đặc = {:.3}", sa / sb);
        if px == 8 {
            luu(&a, "t2_toc_8px.png");
        }
        assert!(sb > (px * px) as f64 * 0.1, "đối chứng tóc đặc phải sáng");
        let ti = sa / sb;
        if !((0.4..=0.6).contains(&ti) || px == 64) { println!("[2b] LỆCH {px}px: {ti:.3}"); lech_n += 1; }
    }
    assert_eq!(lech_n, 0, "độ phủ lệch ở {lech_n} cỡ");
    assert_eq!(so_loi_gpu(), 0);
}

/// Cầu da lưới thật + đèn sau lưng: đếm điểm tối lẻ loi ở mép.
fn diem_toi_le(a: &AnhRgba8) -> usize {
    let (w, h) = (a.rong as i32, a.cao as i32);
    let mut dem = 0;
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let l = luma(diem(a, x as u32, y as u32));
            let lang: Vec<f32> = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))).filter(|&(dx, dy)| (dx, dy) != (0, 0)).map(|(dx, dy)| luma(diem(a, (x + dx) as u32, (y + dy) as u32))).collect();
            let thap = lang.iter().cloned().fold(f32::MAX, f32::min);
            // tối hơn MỌI láng giềng ≥ 25 mức, và láng giềng không phải nền đồng nhất (≥ 40 sáng)
            if l + 25.0 < thap && lang.iter().cloned().fold(0.0, f32::max) > 40.0 {
                dem += 1;
            }
        }
    }
    dem
}

/// 3a. Da: không có chấm tối li ti ở mép tối (mặt sau + MSAA) với nhiều hướng đèn.
#[test]
fn da_khong_cham_toi_o_mep() {
    if !co_gpu() {
        return;
    }
    let (n, mut tong) = (256u32, 0);
    let m = may_cho(hop(), n, n);
    for (i, h) in [Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.9, 0.0, 0.4), Vec3::new(-0.5, -0.6, 0.6), Vec3::new(0.0, -1.0, 0.05), Vec3::new(0.99, 0.0, 0.1)].into_iter().enumerate() {
        for tan in [0.0f32, 0.02] {
            let mut d = Dong::moi(cau(R, true), hop(), move |_| VatLieu::Da(VlDa { ban_kinh_tan_xa: tan, ..VlDa::default() }));
            d.den = den_x(2.0);
            d.den[0].huong = h.normalize();
            d.nen = Nen::Phang([0.05; 3]);
            let a = ve1(d, n, n, &m);
            let k = diem_toi_le(&a);
            println!("[3a] đèn {i} tán xạ {tan}: {k} điểm tối lẻ");
            tong += k;
            if i == 3 && tan == 0.0 {
                luu(&a, "d3_cau_da_den_ngang.png");
            }
        }
    }
    assert_eq!(tong, 0, "còn điểm tối lẻ ở mép da");
    assert_eq!(so_loi_gpu(), 0);
}

/// 3b. Da: uv suy biến / NaN / khổng lồ + ảnh pháp tuyến nghiêng → giữ pháp tuyến hình học (≡ không có ảnh pháp tuyến), không đen.
#[test]
fn da_uv_hong_giu_phap_tuyen_hinh_hoc() {
    if !co_gpu() {
        return;
    }
    let n = 160u32;
    let m = may_cho(hop(), n, n);
    let phap = anh_phang(8, [255, 128, 128, 255], false); // pháp tuyến lệch mạnh theo +x tiếp tuyến
    let bien = |uv: Option<Vec2>| {
        let mut l = cau(R, true);
        if let Some(u) = uv {
            l.uv = Some(vec![u; l.vi_tri.len()]);
        }
        l
    };
    let ca: Vec<(&str, LuoiVe)> = vec![
        ("uv hằng", bien(Some(Vec2::new(0.3, 0.7)))),
        ("uv 0", bien(Some(Vec2::ZERO))),
        ("uv NaN", bien(Some(Vec2::NAN))),
        ("uv 1e30", bien(Some(Vec2::splat(1e30)))),
        ("uv 1e6 hằng", bien(Some(Vec2::splat(1e6)))),
    ];
    for (ten, l) in ca {
        let mk = |co_phap: bool| {
            let l = l.clone();
            let mut d = Dong::moi(l, hop(), move |ids| VatLieu::Da(VlDa { phap: if co_phap { ids[0] } else { None }, ban_kinh_tan_xa: 0.0, ..VlDa::default() }));
            if co_phap {
                d.anh = vec![phap.clone()];
            }
            ve1(d, n, n, &m)
        };
        let (a, b) = (mk(true), mk(false));
        let (nl, p) = lech(&a, &b, 4);
        let toi = (0..a.rong * a.cao).filter(|&i| luma(diem(&a, i % a.rong, i / a.rong)) < 2.0).count();
        let toi0 = (0..b.rong * b.cao).filter(|&i| luma(diem(&b, i % b.rong, i / b.rong)) < 2.0).count();
        println!("[3b] {ten}: có ảnh pháp tuyến vs không: {nl} điểm lệch ({p:.2} %), điểm đen {toi} vs {toi0}");
        assert!(toi <= toi0 + 5, "{ten}: thêm điểm đen do pháp tuyến hỏng");
        assert!(p < 1.0, "{ten}: uv hỏng mà pháp tuyến vẫn bị ảnh làm nhiễu ({p:.2} %)");
    }
    assert_eq!(so_loi_gpu(), 0);
}

/// 4a. ACES CPU: tràn ≥ 1e19 → 1 (không NaN); đoạn thường giống công thức Narkowicz gốc.
#[test]
fn aces_kep_cpu() {
    for x in [1e6f32, 1e10, 1e19, 1e20, 1e30, 3e38, f32::MAX, f32::INFINITY] {
        assert_eq!(tong_aces(x), 1.0, "tong_aces({x:e})");
        assert!(ra_man([x; 3], 0.7232).iter().all(|&c| c >= 0.9999), "ra_man({x:e})");
    }
    assert_eq!(tong_aces(f32::NAN), 0.0);
    assert_eq!(tong_aces(f32::NEG_INFINITY), 0.0);
    let goc = |x: f64| (x * (2.51 * x + 0.03) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0);
    let mut lech_max = 0.0f64;
    for i in 0..=5000 {
        let x = i as f32 * 0.002; // 0..10
        lech_max = lech_max.max((tong_aces(x) as f64 - goc(x as f64)).abs());
    }
    println!("[4] ACES thường: sai lớn nhất so với công thức gốc {lech_max:e}");
    assert!(lech_max < 1e-6);
}

/// 4b. ACES trên GPU: đèn cực mạnh → vật trắng, không điểm đen NaN.
#[test]
fn aces_kep_gpu_den_cuc_manh() {
    if !co_gpu() {
        return;
    }
    let n = 128u32;
    let m = may_cho(hop(), n, n);
    for cd in [1.0f32, 1e6, 1e19, 1e25, 1e30, 3.0e38, f32::INFINITY] {
        for (ten, vl) in [("đơn", VatLieu::Don([0.7; 3])), ("da", VatLieu::Da(VlDa::default()))] {
            let mut d = Dong::moi(cau(R, true), hop(), move |_| vl.clone());
            d.den = den_x(cd);
            d.den[0].huong = -Vec3::Z + Vec3::new(0.2, -0.3, 0.0);
            d.nen = Nen::Phang([0.0; 3]);
            let a = ve1(d, n, n, &m);
            let (sang, mut toi) = (luma(giua(&a)), 0);
            let cx = n as i32 / 2;
            for y in (cx - 30)..(cx + 30) {
                for x in (cx - 30)..(cx + 30) {
                    if (x - cx).pow(2) + (y - cx).pow(2) < 25 * 25 && luma(diem(&a, x as u32, y as u32)) < 20.0 {
                        toi += 1;
                    }
                }
            }
            println!("[4b] {ten} độ rọi {cd:e}: giữa = {sang:.0}, điểm tối trong đĩa = {toi}");
            if cd >= 1e6 && cd.is_finite() {
                assert!(sang >= 245.0, "{ten} {cd:e}: giữa {sang}");
            }
            if cd >= 1e6 && cd.is_finite() {
                assert!(toi <= 120, "{ten} {cd:e}: nhiều điểm tối ({toi}) — NaN?");
            }
            if cd == f32::INFINITY && ten == "đơn" {
                luu(&a, "a4_den_vo_cuc.png");
            }
        }
    }
    assert_eq!(so_loi_gpu(), 0);
}
