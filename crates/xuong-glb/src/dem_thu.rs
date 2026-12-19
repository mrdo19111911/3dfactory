//! Test đơn vị BoDem (XUAT-1.2): căn 4, NaN/inf, min/max chính xác, 5 kiểu thành phần.
use crate::kieu::{BoDem, Dich, KieuPhan, LoiGlb};

fn so(v: &serde_json::Value, khoa: &str) -> u64 {
    v[khoa].as_u64().unwrap_or_else(|| panic!("thiếu {khoa} trong {v}"))
}

#[test]
fn moi_byte_offset_chia_het_4() {
    let mut bo = BoDem::moi();
    // Độ dài lẻ: 3 byte, 1 u16 (2 byte), 5 byte, 3 i16 (6 byte), f32, u32.
    bo.them_u8(&[1, 2, 3], KieuPhan::Scalar, None, false).unwrap();
    bo.them_u16(&[7], KieuPhan::Scalar, Some(Dich::ChiSo), false).unwrap();
    bo.them_u8(&[1, 2, 3, 4, 5], KieuPhan::Scalar, Some(Dich::ChiSo), false).unwrap();
    bo.them_i16(&[-1, 2, -3], KieuPhan::Vec3, None, false).unwrap();
    bo.them_f32(&[1.5], KieuPhan::Scalar, None, false).unwrap();
    bo.them_u32(&[9, 8, 7], KieuPhan::Scalar, None, false).unwrap();
    bo.them_anh(b"\x89PNG\r\n\x1a\nabc", "image/png").unwrap();
    assert_eq!(bo.so_view(), 7);
    for v in &bo.views {
        assert_eq!(so(v, "byteOffset") % 4, 0, "{v}");
        assert!(so(v, "byteOffset") + so(v, "byteLength") <= bo.bin.len() as u64);
    }
    assert_eq!(bo.co_bin() % 4, 0);
    let dai: Vec<u64> = bo.views.iter().map(|v| so(v, "byteLength")).collect();
    assert_eq!(dai, vec![3, 2, 5, 6, 4, 12, 11]);
    // Byte đệm là 0 và dữ liệu đúng chỗ.
    assert_eq!(&bo.bin[0..4], &[1, 2, 3, 0]);
    assert_eq!(&bo.bin[4..8], &[7, 0, 0, 0]);
}

#[test]
fn nan_inf_bi_tu_choi_va_khong_de_lai_gi() {
    let mut bo = BoDem::moi();
    for (i, x) in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY].into_iter().enumerate() {
        let mut du = vec![0.0f32; 6];
        du[i + 2] = x;
        let kq = bo.them_f32(&du, KieuPhan::Vec3, None, true);
        assert_eq!(kq, Err(LoiGlb::KhongHuuHan { vi_tri: i + 2 }));
    }
    assert_eq!((bo.so_view(), bo.so_accessor(), bo.co_bin()), (0, 0, 0));
}

#[test]
fn min_max_khop_chinh_xac() {
    let mut bo = BoDem::moi();
    let du = [0.1f32, -3.25, 1e-7, 2.5, 7.0, -1e-30, -0.3, 1.0e30, 3.3];
    bo.them_f32(&du, KieuPhan::Vec3, Some(Dich::Dinh), true).unwrap();
    let ac = &bo.acc[0];
    let lay = |k: &str| -> Vec<f32> { ac[k].as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect() };
    assert_eq!(lay("min"), vec![-0.3, -3.25, -1e-30]);
    assert_eq!(lay("max"), vec![2.5, 1.0e30, 3.3]);
    // f32 → f64 → chuỗi JSON → f64 → f32 phải ra đúng bit cũ.
    let chu = serde_json::to_string(ac).unwrap();
    let doc_lai: serde_json::Value = serde_json::from_str(&chu).unwrap();
    let mn: Vec<u32> = doc_lai["min"].as_array().unwrap().iter().map(|x| (x.as_f64().unwrap() as f32).to_bits()).collect();
    assert_eq!(mn, vec![(-0.3f32).to_bits(), (-3.25f32).to_bits(), (-1e-30f32).to_bits()]);

    bo.them_u16(&[5, 65535, 0, 9], KieuPhan::Vec2, None, true).unwrap();
    assert_eq!(bo.acc[1]["min"], serde_json::json!([0, 9]));
    assert_eq!(bo.acc[1]["max"], serde_json::json!([5, 65535]));
    bo.them_i16(&[-32768, 4, 32767, -4], KieuPhan::Vec2, None, true).unwrap();
    assert_eq!(bo.acc[2]["min"], serde_json::json!([-32768, -4]));
    assert_eq!(bo.acc[2]["max"], serde_json::json!([32767, 4]));
    bo.them_u32(&[4_000_000_000, 3], KieuPhan::Scalar, None, true).unwrap();
    assert_eq!(bo.acc[3]["max"], serde_json::json!([4_000_000_000u32]));
    assert!(bo.them_u8(&[1, 2, 3, 4], KieuPhan::Vec4, None, false).is_ok());
    assert!(bo.acc[4].get("min").is_none());
}

#[test]
fn du_5_kieu_thanh_phan() {
    let mut bo = BoDem::moi();
    let ma = [
        bo.them_u8(&[1, 2, 3, 4], KieuPhan::Vec4, None, false).unwrap(),
        bo.them_u16(&[1, 2], KieuPhan::Vec2, None, false).unwrap(),
        bo.them_u32(&[1], KieuPhan::Scalar, None, false).unwrap(),
        bo.them_f32(&[0.0; 16], KieuPhan::Mat4, None, false).unwrap(),
        bo.them_i16(&[1, -1], KieuPhan::Vec2, None, false).unwrap(),
    ];
    assert_eq!(ma, [0, 1, 2, 3, 4]);
    let kieu: Vec<u64> = bo.acc.iter().map(|a| so(a, "componentType")).collect();
    assert_eq!(kieu, vec![5121, 5123, 5125, 5126, 5122]);
    let loai: Vec<&str> = bo.acc.iter().map(|a| a["type"].as_str().unwrap()).collect();
    assert_eq!(loai, vec!["VEC4", "VEC2", "SCALAR", "MAT4", "VEC2"]);
    let dem: Vec<u64> = bo.acc.iter().map(|a| so(a, "count")).collect();
    assert_eq!(dem, vec![1, 1, 1, 1, 1]);
    // Little-endian.
    let v = &bo.views[4];
    let d = so(v, "byteOffset") as usize;
    assert_eq!(&bo.bin[d..d + 4], &[1, 0, 0xFF, 0xFF]);
}

#[test]
fn dau_vao_sai_bi_tu_choi() {
    let mut bo = BoDem::moi();
    assert!(matches!(bo.them_f32(&[], KieuPhan::Scalar, None, true), Err(LoiGlb::DauVaoSai(_))));
    assert!(matches!(bo.them_f32(&[1.0, 2.0], KieuPhan::Vec3, None, true), Err(LoiGlb::DauVaoSai(_))));
    // Thuộc tính đỉnh u8 VEC3 = 3 byte/phần tử → vi phạm căn 4 của glTF.
    assert!(matches!(bo.them_u8(&[1, 2, 3], KieuPhan::Vec3, Some(Dich::Dinh), false), Err(LoiGlb::DauVaoSai(_))));
    assert!(matches!(bo.them_f32(&[1.0], KieuPhan::Scalar, Some(Dich::ChiSo), false), Err(LoiGlb::DauVaoSai(_))));
    assert!(matches!(bo.them_u16(&[1, 2], KieuPhan::Vec2, Some(Dich::ChiSo), false), Err(LoiGlb::DauVaoSai(_))));
    assert!(matches!(bo.them_anh(b"abc", "image/png"), Err(LoiGlb::DauVaoSai(_))));
    assert!(matches!(bo.them_anh(b"\xFF\xD8\xFF", "image/gif"), Err(LoiGlb::DauVaoSai(_))));
    assert_eq!((bo.so_view(), bo.so_accessor()), (0, 0));
    assert_eq!(bo.them_anh(b"\xFF\xD8\xFF\xE0", "image/jpeg"), Ok(0));
    assert_eq!(bo.so_accessor(), 0);
}

#[test]
fn target_dung_ma() {
    let mut bo = BoDem::moi();
    bo.them_f32(&[0.0; 3], KieuPhan::Vec3, Some(Dich::Dinh), true).unwrap();
    bo.them_u16(&[0, 1, 2], KieuPhan::Scalar, Some(Dich::ChiSo), false).unwrap();
    bo.them_f32(&[0.0; 16], KieuPhan::Mat4, None, false).unwrap();
    assert_eq!(so(&bo.views[0], "target"), 34962);
    assert_eq!(so(&bo.views[1], "target"), 34963);
    assert!(bo.views[2].get("target").is_none());
}
