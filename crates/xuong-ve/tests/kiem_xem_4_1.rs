//! KIỂM ĐỘC LẬP XEM-4.1 (đèn nhiều nguồn + ánh trời + ACES + sRGB). Test của người kiểm, không phải của tác giả.
//! Không có GPU → các ca GPU in "BỎ QUA" và qua.
mod kiem_chung;
use kiem_chung::*;
use xuong_ve::den::{dong_goi, SO_DEN_TOI_DA, SO_THUC};
use xuong_ve::kieu::*;
use xuong_ve::thiet_bi::so_loi_gpu;
use xuong_ve::tong_mau::{ma_hoa_srgb, phoi_sang_giu_xam, ra_8bit, tong_aces, PHOI_SANG_MAC_DINH};

/// Tham chiếu f64 độc lập (tự gõ lại công thức Narkowicz + sRGB chuẩn IEC 61966-2-1).
fn aces64(x: f64) -> f64 {
    (x * (2.51 * x + 0.03) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0)
}
fn srgb64(x: f64) -> f64 {
    if x <= 0.0031308 { 12.92 * x } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 }
}

#[test]
fn cpu_tong_mau_khop_tham_chieu_f64_va_hang_so_duoc_khoa() {
    let (mut sai_a, mut sai_s) = (0f64, 0f64);
    for i in 0..=4000 {
        let x = i as f64 * 0.005; // 0..20
        sai_a = sai_a.max((tong_aces(x as f32) as f64 - aces64(x)).abs());
        let y = i as f64 / 4000.0;
        sai_s = sai_s.max((ma_hoa_srgb(y as f32) as f64 - srgb64(y)).abs());
    }
    println!("[4.1] sai số lớn nhất ACES {sai_a:.2e}, sRGB {sai_s:.2e} so với tham chiếu f64");
    assert!(sai_a < 2e-6 && sai_s < 2e-6);
    // liên tục tại chỗ nối 0,0031308 và đơn điệu
    assert!((ma_hoa_srgb(0.0031308) - ma_hoa_srgb(0.0031309)).abs() < 1e-4);
    let mut t = -1.0;
    for i in 0..=2000 {
        let v = ma_hoa_srgb(i as f32 / 2000.0);
        assert!(v >= t);
        t = v;
    }
    // hằng phơi sáng: giá trị, cách suy ra, nơi dùng
    assert_eq!(PHOI_SANG_MAC_DINH, 0.7232, "hằng bị đổi — phải cập nhật có chủ ý (quyết định #6)");
    assert!((phoi_sang_giu_xam(0.18) - PHOI_SANG_MAC_DINH).abs() < 5e-4, "hằng lệch lời giải f(k·0,18)=0,18");
    assert!((aces64(0.18 * PHOI_SANG_MAC_DINH as f64) - 0.18).abs() < 1e-3);
    let nguon = include_str!("../src/tong_mau.rs");
    assert!(nguon.contains("phoi_sang_giu_xam") && nguon.contains("118"), "thiếu chú thích cách suy ra hằng");
    assert!(include_str!("../src/canh_ve.rs").contains("phoi_sang: PHOI_SANG_MAC_DINH"), "bộ vẽ không dùng hằng làm mặc định");
    // ra 8 bit với đầu vào xấu: không panic, không tràn
    for x in [f32::NAN, -5.0, f32::NEG_INFINITY, 0.0] {
        assert_eq!(ra_8bit([x; 3], PHOI_SANG_MAC_DINH), [0; 3], "x = {x}");
    }
    assert_eq!(ra_8bit([1e9; 3], PHOI_SANG_MAC_DINH), [255; 3]);
    for xam in [0.0f32, -1.0, 1.0, f32::NAN, 2.0] {
        assert_eq!(phoi_sang_giu_xam(xam), 1.0, "xám {xam} ngoài (0,1) phải trả 1");
    }
    // quan sát (không khẳng định): độ sáng cực lớn có ra trắng không (tràn f32 x²)?
    for x in [1e12f32, 1e19, 1e30, f32::INFINITY] {
        println!("[4.1] QUAN SÁT tong_aces({x:e}) = {} ; ra_8bit = {:?}", tong_aces(x), ra_8bit([x; 3], 1.0));
    }
}

#[test]
fn dong_goi_den_hong_khong_chiem_cho_va_gioi_han_8() {
    let tot = Den { huong: Vec3::NEG_Y, mau: [1.0; 3], cuong_do: 1.0, bong: false, diem: None, ..Den::default() };
    let hong = [
        Den { huong: Vec3::ZERO, ..tot.clone() },
        Den { huong: Vec3::new(f32::NAN, 0.0, 0.0), ..tot.clone() },
        Den { diem: Some(Vec3::new(f32::INFINITY, 0.0, 0.0)), ..tot.clone() },
    ];
    let mut ds: Vec<Den> = (0..10).map(|i| hong[i % 3].clone()).collect();
    ds.extend(std::iter::repeat_n(tot.clone(), 3));
    let mut ra = [0.0; SO_THUC];
    dong_goi(&ds, &Nen::Phang([0.0; 3]), 1.0, &mut ra);
    assert_eq!(ra[8], 3.0, "10 đèn hỏng không được chiếm chỗ của 3 đèn tốt");
    // cường độ NaN/âm/inf → 0; màu NaN → 0; số đèn vẫn tính
    let xau = [f32::NAN, -3.0, f32::INFINITY, f32::NEG_INFINITY];
    for cd in xau {
        dong_goi(&[Den { cuong_do: cd, ..tot.clone() }], &Nen::Phang([0.0; 3]), 1.0, &mut ra);
        assert_eq!((ra[8], ra[16..19].to_vec()), (1.0, vec![0.0; 3]), "cường độ {cd}");
    }
    dong_goi(&[Den { mau: [f32::NAN, -1.0, 0.5], ..tot.clone() }], &Nen::Phang([0.0; 3]), 2.0, &mut ra);
    assert_eq!(ra[16..19].to_vec(), vec![0.0, 0.0, 0.5]);
    // phơi sáng xấu → 0, nền xấu → 0
    dong_goi(&[tot.clone()], &Nen::DaiMau([f32::NAN, -1.0, 2.0], [f32::INFINITY; 3]), f32::NAN, &mut ra);
    assert_eq!((ra[3], ra[..3].to_vec(), ra[4..7].to_vec()), (0.0, vec![0.0, 0.0, 2.0], vec![0.0; 3]));
    // đúng 8 đèn rồi 9 → bỏ đèn thứ 9, đèn 9 có cờ bóng không được mang cờ
    let mut tam: Vec<Den> = vec![tot.clone(); SO_DEN_TOI_DA];
    tam.push(Den { bong: true, ..tot });
    dong_goi(&tam, &Nen::default(), 1.0, &mut ra);
    assert_eq!(ra[8], 8.0);
    assert!((0..8).all(|i| ra[12 + i * 8 + 7] == 0.0), "đèn bóng thứ 9 không được vào gói");
}

fn o_xam(albedo: f32, den: Vec<Den>, nen: Nen) -> Dong {
    let mut d = Dong::moi(tam(2.0, false), (Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 2.0, 0.5)), move |_| VatLieu::Don([albedo; 3]));
    d.den = den;
    d.nen = nen;
    d
}

fn may() -> MayQuay {
    MayQuay::default()
}

/// Máy nhìn thẳng vào gốc toạ độ (giữa tấm).
fn may_goc() -> MayQuay {
    let mut m = MayQuay::default();
    m.tam = Vec3::ZERO;
    m
}

fn xanh(c: [u8; 3], mong: [u8; 3], dung_sai: i32, ten: &str) {
    for k in 0..3 {
        assert!((c[k] as i32 - mong[k] as i32).abs() <= dung_sai, "{ten}: ra {c:?}, mong {mong:?} ± {dung_sai}");
    }
}

#[test]
fn xam_18_ra_118_qua_nhieu_duong_vao_o_phoi_sang_mac_dinh() {
    if !co_gpu() {
        return;
    }
    let p = |x: f32| ra_8bit([x; 3], PHOI_SANG_MAC_DINH);
    let phang = Nen::Phang([0.0; 3]);
    let tinh = |ten: &str, d: Dong, mong: [u8; 3]| {
        let g = giua(&ve1(d, 64, 64, &may_goc()));
        println!("[4.1] {ten}: {g:?} (mong {mong:?})");
        xanh(g, mong, 1, ten);
        if mong[0] == mong[1] {
            xanh(g, [118; 3], 3, ten);
        }
    };
    let dd = |cd: f32| vec![Den { huong: -Vec3::Z, mau: [1.0; 3], cuong_do: cd, bong: false, diem: None, ..Den::default() }];
    tinh("albedo 0,18 × đèn 1,0", o_xam(0.18, dd(1.0), phang.clone()), p(0.18));
    tinh("albedo 0,5 × đèn 0,36", o_xam(0.5, dd(0.36), phang.clone()), p(0.18));
    tinh("albedo 1,0 × đèn 0,18", o_xam(1.0, dd(0.18), phang.clone()), p(0.18));
    // đèn chếch 60°: cos = 0,5 → cần cường độ gấp đôi
    let chech = vec![Den { huong: Vec3::new(-0.866_025_4, 0.0, -0.5), mau: [1.0; 3], cuong_do: 0.72, bong: false, diem: None, ..Den::default() }];
    tinh("albedo 0,5, đèn 60° × 0,72", o_xam(0.5, chech, phang.clone()), p(0.18));
    // đèn điểm cách 2 m trước tấm: E = cd / d²
    let d_diem = vec![Den { huong: Vec3::ZERO, mau: [1.0; 3], cuong_do: 4.0, bong: false, diem: Some(Vec3::new(0.0, 0.0, 2.0)), ..Den::default() }];
    tinh("đèn điểm 4,0 cách 2 m", o_xam(0.18, d_diem, phang.clone()), p(0.18));
    // màu đèn từng kênh
    let mau = vec![Den { huong: -Vec3::Z, mau: [1.0, 0.5, 0.25], cuong_do: 1.0, bong: false, diem: None, ..Den::default() }];
    tinh("đèn màu", o_xam(0.18, mau, phang.clone()), ra_8bit([0.18, 0.09, 0.045], PHOI_SANG_MAC_DINH));
    // hai đèn cộng tuyến tính (0,09 + 0,09)
    let hai = vec![dd(0.5)[0].clone(), dd(0.5)[0].clone()];
    tinh("hai đèn 0,5", o_xam(0.18, hai, phang), p(0.18));
    // ánh trời bán cầu: tấm quay +z → n.y = 0 → mix(đất, trời, 0,5); trời 1,5, đất 0,5 → 1,0 × albedo 0,18
    let khong_den = vec![Den { huong: -Vec3::Z, mau: [1.0; 3], cuong_do: 0.0, bong: false, diem: None, ..Den::default() }];
    tinh("ánh trời 2 bán cầu", o_xam(0.18, khong_den.clone(), Nen::DaiMau([1.5; 3], [0.5; 3])), p(0.18));
    // nền kiểu mới cũng đi qua ACES + sRGB: góc ảnh = màu nền 0,18 → 118
    let mut nho = o_xam(0.18, khong_den, Nen::Phang([0.18; 3]));
    nho.luoi = tam(0.1, false);
    let a = ve1(nho, 64, 64, &may_goc());
    xanh(diem(&a, 2, 2), p(0.18), 1, "nền 0,18 sau tông màu");
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn den_xau_khong_cho_anh_xau_va_den_nhieu_hon_8_bi_bo() {
    if !co_gpu() {
        return;
    }
    let phang = Nen::Phang([0.0; 3]);
    let tot = Den { huong: -Vec3::Z, mau: [1.0; 3], cuong_do: 1.0, bong: false, diem: None, ..Den::default() };
    let khong = ve1(o_xam(0.18, vec![Den { cuong_do: 0.0, ..tot.clone() }], phang.clone()), 48, 48, &may());
    assert_eq!(giua(&khong), [0; 3], "đèn 0 + trời 0 → đen");
    for (ten, d) in [
        ("NaN", Den { cuong_do: f32::NAN, ..tot.clone() }),
        ("âm", Den { cuong_do: -5.0, ..tot.clone() }),
        ("-inf", Den { cuong_do: f32::NEG_INFINITY, ..tot.clone() }),
        ("hướng NaN", Den { huong: Vec3::new(f32::NAN, 0.0, 0.0), ..tot.clone() }),
        ("màu NaN/âm", Den { mau: [f32::NAN, -1.0, -1.0], ..tot.clone() }),
    ] {
        let a = ve1(o_xam(0.18, vec![d], phang.clone()), 48, 48, &may());
        assert_eq!(lech(&a, &khong, 0).0, 0, "đèn {ten} phải như đèn tắt, không ảnh lạ");
    }
    // đèn xấu đứng cạnh đèn tốt: ảnh = chỉ đèn tốt
    let rieng = ve1(o_xam(0.18, vec![tot.clone()], phang.clone()), 48, 48, &may());
    let chung = ve1(o_xam(0.18, vec![Den { cuong_do: f32::NAN, ..tot.clone() }, tot.clone(), Den { huong: Vec3::ZERO, ..tot.clone() }], phang.clone()), 48, 48, &may());
    assert_eq!(lech(&rieng, &chung, 0).0, 0);
    // > 8 đèn: đèn thứ 9 trở đi bị bỏ (12 đèn 0,05 trước ≡ 8 đèn 0,05)
    let nho = Den { cuong_do: 0.05, ..tot.clone() };
    let tam8 = ve1(o_xam(0.18, vec![nho.clone(); 8], phang.clone()), 48, 48, &may());
    let tam12 = ve1(o_xam(0.18, vec![nho.clone(); 12], phang.clone()), 48, 48, &may());
    println!("[4.1] 8 đèn → {:?}, 12 đèn → {:?}", giua(&tam8), giua(&tam12));
    assert_eq!(lech(&tam8, &tam12, 0).0, 0, "đèn 9..12 phải bị bỏ");
    let bay = ve1(o_xam(0.18, vec![nho; 7], phang.clone()), 48, 48, &may());
    assert!(lech(&bay, &tam8, 0).0 > 0, "8 đèn phải sáng hơn 7 đèn");
    // 0 đèn = đường cũ: vẫn thấy vật, không panic, khác đường mới
    let cu = ve1(o_xam(0.18, vec![], phang.clone()), 48, 48, &may());
    println!("[4.1] 0 đèn (đường cũ): giữa {:?}", giua(&cu));
    assert!(so_khac_nen(&cu, 3) > 100, "đường cũ vẫn phải vẽ được vật");
    // cường độ rất lớn nhưng hữu hạn: không được ra đen (tràn ACES) — QUAN SÁT, ghi vào biên bản nếu đen
    for cd in [1e3f32, 1e9, 1e18, 1e25] {
        let a = ve1(o_xam(1.0, vec![Den { cuong_do: cd, ..tot.clone() }], phang.clone()), 48, 48, &may());
        println!("[4.1] QUAN SÁT đèn {cd:e}: giữa {:?}", giua(&a));
        if cd <= 1e9 {
            assert_eq!(giua(&a), [255; 3]);
        }
    }
    assert_eq!(so_loi_gpu(), 0);
}
