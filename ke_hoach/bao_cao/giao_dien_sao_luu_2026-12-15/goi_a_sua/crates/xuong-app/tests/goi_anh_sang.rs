//! Gói đèn (`src/goi/anh_sang.rs`): ba gói nhúng cho ra ĐÚNG TỪNG BIT bộ đèn của bản 1712f (mốc đóng băng chép dưới
//! đây, không phải nguồn số thứ hai của app); mỗi loại gói hỏng bị từ chối bằng một dòng nêu tên khoá; tên + thứ tự.
use xuong_app::anh_sang::AnhSangCanh;
use xuong_app::goi::anh_sang::{doc, thu_tu, MAC_DINH};
use xuong_app::ung_dung::UngDungXuong;
use xuong_goi::Kho;
use xuong_ve::kieu::{Den, Vec3};

/// Bit của mọi số trong một đèn: (hướng, màu, cường độ, bóng, điểm).
fn bit(d: &Den) -> ([u32; 3], [u32; 3], u32, bool, Option<[u32; 3]>) {
    let v = |v: Vec3| v.to_array().map(f32::to_bits);
    (v(d.huong), d.mau.map(f32::to_bits), d.cuong_do.to_bits(), d.bong, d.diem.map(v))
}

fn tu_nhung(ma: &str) -> AnhSangCanh {
    let nd = MAC_DINH.iter().find(|(m, _)| *m == ma).unwrap().1;
    AnhSangCanh::tu_goi(&doc(ma, nd).unwrap())
}

#[test]
fn mac_dinh_trung_moc_1712f() {
    // MỐC ĐÓNG BĂNG bản 1712f (chép từ `src/anh_sang.rs` cũ: MOI_DEU, DEN_MOT, MOI_MOT, DEN_HAI, MOI_HAI, HUONG_PHU).
    let chinh = |cuong_do: f32| Den { huong: Vec3::new(-0.4, -1.0, -0.6).normalize(), cuong_do, bong: true, ..Den::default() };
    let phu = Den { huong: Vec3::new(0.7, -0.2, -0.7).normalize(), cuong_do: 0.5, bong: false, ..Den::default() };
    let moc: [(&str, Vec<Den>, f32); 3] = [
        ("deu", vec![], 1.0),
        ("mot_den", vec![chinh(4.0 / 3.0)], 2.0 / 3.0),
        ("hai_den", vec![chinh(1.0), phu], 0.625),
    ];
    assert_eq!(Den::default().huong.to_array().map(f32::to_bits), chinh(1.0).huong.to_array().map(f32::to_bits));
    for (ma, den, moi) in moc {
        let a = tu_nhung(ma);
        assert_eq!(a.moi_truong.to_bits(), moi.to_bits(), "{ma}: môi trường {} ≠ {moi}", a.moi_truong);
        assert_eq!(a.den.len(), den.len(), "{ma}: số đèn");
        for (i, (x, y)) in a.den.iter().zip(&den).enumerate() {
            assert_eq!(bit(x), bit(y), "{ma}: đèn {i} {x:?} ≠ {y:?}");
        }
    }
    assert_eq!(AnhSangCanh::default(), tu_nhung("deu"), "mặc định là gói deu");
}

/// Gói hợp lệ làm nền cho các ca lỗi: `{den}` được thay bằng phần đèn.
fn goi(dau: &str, den: &str) -> String {
    format!("{dau}\n{den}")
}

const DAU: &str = "ten = \"Thử\"\nmoi_truong = 1.0";
const DEN: &str = "[[den]]\nhuong = [0.0, -1.0, 0.0]\ncuong_do = 1.0\nbong = true";

#[test]
fn moi_loai_loi() {
    let den_n = |n: usize| (0..n).map(|_| DEN).collect::<Vec<_>>().join("\n");
    let ten_dai = |n: usize| format!("ten = \"{}\"\nmoi_truong = 1.0", "đ".repeat(n));
    // ca hợp lệ ở biên: 8 đèn, tên 40 ký tự, môi trường 0
    for nd in [goi(DAU, &den_n(8)), goi(&ten_dai(40), DEN), "ten = \"x\"\nmoi_truong = 0.0".into()] {
        assert!(doc("thu", &nd).is_ok(), "{nd}\n{:?}", doc("thu", &nd));
    }
    let doi = |cu: &str, moi: &str| goi(DAU, &DEN.replace(cu, moi));
    let ca: Vec<(&str, String, &str)> = vec![
        ("toml sai cú pháp", "ten = \"x\"\nmoi_truong = ".into(), ""),
        ("thiếu ten", "moi_truong = 1.0".into(), "ten"),
        ("thiếu moi_truong", "ten = \"x\"".into(), "moi_truong"),
        ("thiếu huong", doi("huong = [0.0, -1.0, 0.0]\n", ""), "huong"),
        ("thiếu cuong_do", doi("cuong_do = 1.0\n", ""), "cuong_do"),
        ("thiếu bong", doi("\nbong = true", ""), "bong"),
        ("khoá lạ ngoài", goi(&format!("{DAU}\nmau_nen = 1"), ""), "mau_nen"),
        ("khoá lạ mau", goi(DAU, &format!("{DEN}\nmau = [1.0, 1.0, 1.0]")), "mau"),
        ("khoá lạ diem", goi(DAU, &format!("{DEN}\ndiem = [0.0, 1.0, 0.0]")), "diem"),
        ("ten rỗng", goi("ten = \"\"\nmoi_truong = 1.0", ""), "ten"),
        ("ten 41 ký tự", goi(&ten_dai(41), ""), "ten"),
        ("9 đèn", goi(DAU, &den_n(9)), "den"),
        ("cuong_do âm", doi("cuong_do = 1.0", "cuong_do = -0.5"), "cuong_do"),
        ("cuong_do NaN", doi("cuong_do = 1.0", "cuong_do = nan"), "cuong_do"),
        ("cuong_do vô cực", doi("cuong_do = 1.0", "cuong_do = inf"), "cuong_do"),
        ("moi_truong âm", "ten = \"x\"\nmoi_truong = -1.0".into(), "moi_truong"),
        ("moi_truong NaN", "ten = \"x\"\nmoi_truong = nan".into(), "moi_truong"),
        ("moi_truong vô cực", "ten = \"x\"\nmoi_truong = -inf".into(), "moi_truong"),
        ("huong NaN", doi("[0.0, -1.0, 0.0]", "[0.0, nan, 0.0]"), "huong"),
        ("huong vô cực", doi("[0.0, -1.0, 0.0]", "[inf, -1.0, 0.0]"), "huong"),
        ("huong vectơ 0", doi("[0.0, -1.0, 0.0]", "[0.0, 0.0, 0.0]"), "huong"),
        ("huong 2 số", doi("[0.0, -1.0, 0.0]", "[0.0, -1.0]"), "huong"),
        ("huong 4 số", doi("[0.0, -1.0, 0.0]", "[0.0, -1.0, 0.0, 1.0]"), "huong"),
    ];
    for (ten, nd, khoa) in ca {
        let e = doc("thu", &nd).expect_err(ten);
        println!("{ten}: {e}");
        assert!(!e.contains('\n') && !e.is_empty(), "{ten}: lỗi phải là một dòng: {e:?}");
        assert!(e.contains(khoa), "{ten}: lỗi phải nêu khoá `{khoa}`: {e}");
    }
}

#[test]
fn ten_va_thu_tu() {
    let kho = Kho::tu_noi_dung(&MAC_DINH, doc);
    let ds: Vec<(&str, &str)> = kho.ds_xep(thu_tu).into_iter().map(|(m, g)| (m, g.ten.as_str())).collect();
    assert_eq!(ds, [("deu", "Đều"), ("mot_den", "1 đèn"), ("hai_den", "2 đèn")]);
    let u = UngDungXuong::gia(0);
    let ten: Vec<&str> = u.xem.goc_nhin.ds_anh_sang.iter().map(|(_, t)| t.as_str()).collect();
    assert_eq!(ten, ["Đều", "1 đèn", "2 đèn"], "app dựng không thư mục gói: ba gói nhúng theo thứ tự");
}
