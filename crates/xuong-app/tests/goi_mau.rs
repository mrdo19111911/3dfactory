//! Gói bảng màu `mau/<mã>` (`src/goi/mau.rs`): tám gói nhúng trùng từng bit tám bảng cứng của bản 1712f; hàm đọc báo
//! mỗi loại lỗi một dòng nêu tên khoá; lúc chạy gói đổi chỉ đổi ô trên bảng, nhân vật giữ nguyên màu đang có.
use std::path::{Path, PathBuf};
use xuong_app::goi::mau::{doc, TrangThai, MAC_DINH};
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::do_lot::{DoLot, MAU_LOT_MAC_DINH};
use xuong_bang::ngoai_hinh::{BangMau, NgoaiHinh, DA_MAC_DINH, LONG_MAY_MAC_DINH, MAT_MAC_DINH, TOC_MAC_DINH};

type O = (&'static str, [f32; 3]);

// MỐC ĐÓNG BĂNG: chép nguyên tám hằng cứng của bản 1712f (`DA_SAN`, `MAT_SAN`, `MAY_SAN`, `MOI_SAN`, `MONG_SAN`,
// `NGUC_SAN` ở `xuong-bang/src/ngoai_hinh.rs`, `TOC_SAN` ở `chon_toc.rs`, `MAU_SAN` ở `do_lot.rs`). KHÔNG sửa.
const DA: [O; 6] = [
    ("Rất sáng", [0.78, 0.53, 0.42]),
    ("Sáng", [0.66, 0.40, 0.29]),
    ("Vừa", [0.52, 0.29, 0.19]),
    ("Bánh mật", [0.35, 0.18, 0.105]),
    ("Nâu", [0.18, 0.085, 0.048]),
    ("Nâu đậm", [0.085, 0.039, 0.024]),
];
const MAT: [O; 5] = [
    ("Nâu đậm", [0.055, 0.025, 0.012]),
    ("Nâu hạt dẻ", [0.125, 0.056, 0.022]),
    ("Xanh dương", [0.085, 0.165, 0.28]),
    ("Xanh lá", [0.10, 0.15, 0.066]),
    ("Xám", [0.19, 0.22, 0.24]),
];
const MAY: [O; 4] = [("Đen", [0.012, 0.010, 0.009]), ("Nâu đen", [0.035, 0.021, 0.014]), ("Nâu", [0.10, 0.055, 0.03]), ("Vàng sẫm", [0.24, 0.15, 0.07])];
const MOI: [O; 4] = [("Hồng nhạt", [0.60, 0.24, 0.23]), ("Hồng đào", [0.62, 0.17, 0.14]), ("Đỏ", [0.48, 0.035, 0.04]), ("Nâu đất", [0.30, 0.10, 0.075])];
const MONG: [O; 4] = [("Hồng", [0.70, 0.30, 0.32]), ("Đỏ", [0.45, 0.02, 0.03]), ("Trắng", [0.80, 0.77, 0.74]), ("Đen", [0.02, 0.02, 0.022])];
const NGUC: [O; 4] = [("Hồng nhạt", [0.52, 0.26, 0.22]), ("Hồng nâu", [0.40, 0.17, 0.13]), ("Nâu", [0.26, 0.11, 0.075]), ("Nâu đậm", [0.13, 0.055, 0.04])];
const TOC: [O; 6] = [
    ("Đen", [0.012, 0.010, 0.010]),
    ("Nâu đậm", [0.045, 0.026, 0.016]),
    ("Nâu hạt dẻ", [0.13, 0.055, 0.028]),
    ("Vàng", [0.48, 0.30, 0.13]),
    ("Đỏ", [0.27, 0.05, 0.022]),
    ("Bạch kim", [0.72, 0.66, 0.55]),
];
const LOT: [O; 8] = [
    ("Trắng", [0.80, 0.78, 0.75]),
    ("Đen", [0.02, 0.02, 0.025]),
    ("Hồng", [0.80, 0.30, 0.42]),
    ("Đỏ", [0.55, 0.03, 0.05]),
    ("Xanh dương", [0.06, 0.16, 0.55]),
    ("Xanh lá", [0.05, 0.40, 0.18]),
    ("Tím", [0.30, 0.10, 0.50]),
    ("Be", [0.70, 0.52, 0.40]),
];

fn bit(c: [f32; 3]) -> [u32; 3] {
    c.map(f32::to_bits)
}

/// Bảng `thuc` trùng mốc `moc` từng tên, từng bit RGB, đúng thứ tự.
fn trung(ten: &str, thuc: &[(String, [f32; 3])], moc: &[O]) {
    let a: Vec<(&str, [u32; 3])> = thuc.iter().map(|(t, c)| (t.as_str(), bit(*c))).collect();
    let b: Vec<(&str, [u32; 3])> = moc.iter().map(|(t, c)| (*t, bit(*c))).collect();
    assert_eq!(a, b, "bảng {ten}");
}

fn trung_ca_tam(b: &BangMau) {
    for (ten, thuc, moc) in [
        ("da", &b.da, &DA[..]),
        ("mat", &b.mat, &MAT[..]),
        ("may", &b.may, &MAY[..]),
        ("moi", &b.moi, &MOI[..]),
        ("mong", &b.mong, &MONG[..]),
        ("nguc", &b.nguc, &NGUC[..]),
        ("toc", &b.toc, &TOC[..]),
        ("do_lot", &b.do_lot, &LOT[..]),
    ] {
        trung(ten, thuc, moc);
    }
}

#[test]
fn mac_dinh_trung_moc_1712f() {
    assert_eq!(MAC_DINH.map(|(m, _)| m), ["da", "mat", "may", "moi", "mong", "nguc", "toc", "do_lot"]);
    for (ma, nd) in MAC_DINH {
        doc(ma, nd).unwrap_or_else(|e| panic!("gói nhúng {ma} hỏng: {e}"));
    }
    trung_ca_tam(&TrangThai::nhung().chup);
    trung_ca_tam(&xuong_bang::gia::bang_mau()); // danh sách giả của xuong-bang cũng đúng tám bảng hôm nay
    // hằng mặc định có tên = đúng giá trị bản cũ tra theo chỉ số
    assert_eq!(bit(DA_MAC_DINH), bit(DA[1].1), "DA_SAN[1]");
    assert_eq!(bit(MAT_MAC_DINH), bit(MAT[0].1), "MAT_SAN[0]");
    assert_eq!(bit(LONG_MAY_MAC_DINH), bit(MAY[1].1), "MAY_SAN[1]");
    assert_eq!(bit(TOC_MAC_DINH), bit(TOC[1].1), "TOC_SAN[1]");
    assert_eq!(bit(MAU_LOT_MAC_DINH), bit(LOT[0].1), "MAU_SAN[0]");
    let n = NgoaiHinh::default();
    assert_eq!([bit(n.mau_da), bit(n.mau_mat), bit(n.mau_long_may)], [bit(DA[1].1), bit(MAT[0].1), bit(MAY[1].1)]);
    assert_eq!(bit(DoLot::default().mau), bit(LOT[0].1));
}

/// `n` ô hợp lệ.
fn o(n: usize) -> String {
    (0..n).map(|k| format!("[[mau]]\nten = \"Ô {k}\"\nrgb = [0.5, 0.3, 0.2]\n")).collect()
}

/// Lỗi của `doc(ma, nd)`: một dòng, chứa mọi chuỗi trong `chua`.
fn loi(ma: &str, nd: &str, chua: &[&str]) {
    let e = doc(ma, nd).expect_err(nd);
    assert!(!e.contains('\n'), "lỗi phải một dòng: {e}");
    for c in chua {
        assert!(e.contains(c), "lỗi `{e}` thiếu `{c}` (nội dung: {nd})");
    }
}

#[test]
fn moi_loai_loi_mot_dong_neu_khoa() {
    assert_eq!(doc("mat", &o(24)).unwrap().o.len(), 24);
    loi("mat", "[[mau]]\nrgb = [0.1, 0.1, 0.1]\n", &["ten"]);
    loi("mat", &(o(2) + "[[mau]]\nten = \"a\"\nrgb = [0.1, 0.1]\n"), &["mau[2].rgb", "3 số"]);
    loi("mat", "[[mau]]\nten = \"a\"\nrgb = [0.1, 0.1, 0.1, 0.1]\n", &["mau[0].rgb", "3 số"]);
    loi("mat", "[[mau]]\nten = \"a\"\nrgb = [0.1, 1.5, 0.1]\n", &["mau[0].rgb"]);
    loi("mat", "[[mau]]\nten = \"a\"\nrgb = [0.1, -0.1, 0.1]\n", &["mau[0].rgb"]);
    loi("mat", "[[mau]]\nten = \"a\"\nrgb = [nan, 0.1, 0.1]\n", &["mau[0].rgb", "hữu hạn"]);
    loi("mat", "", &["mau", "0 ô"]);
    loi("mat", &o(25), &["mau", "25 ô"]);
    loi("mat", &(o(1) + "la = 1\n"), &["la"]);
    loi("mat", &format!("la = 1\n{}", o(1)), &["la"]);
    loi("mat", &format!("[[mau]]\nten = \"{}\"\nrgb = [0.1, 0.1, 0.1]\n", "a".repeat(41)), &["mau[0]", "ten", "41"]);
    assert!(doc("mat", &format!("[[mau]]\nten = \"{}\"\nrgb = [0.1, 0.1, 0.1]\n", "ă".repeat(40))).is_ok(), "40 ký tự (có dấu) được");
    let xanh = "[[mau]]\nten = \"Sáng\"\nrgb = [0.66, 0.40, 0.29]\n[[mau]]\nten = \"Xanh\"\nrgb = [0.0, 1.0, 0.0]\n";
    loi("da", xanh, &["mau[1].rgb", "da người"]);
    assert!(doc("mat", xanh).is_ok(), "luật da chỉ áp cho gói `da`");
    loi("tim", &o(1), &["tim"]);
}

fn thu_muc(ten: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("xuong_goi_mau_{ten}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn ghi(goc: &Path, ma: &str, nd: &str) {
    let d = goc.join("mau").join(ma);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("goi.toml"), nd).unwrap();
}

fn app(goc: &Path) -> UngDungXuong {
    let mut u = UngDungXuong::gia(0);
    u.dat_goc_goi(Some(goc.to_path_buf()));
    u
}

/// Tên các ô mắt trên bảng sau khi đồng bộ trạng thái xem.
fn ten_mat(u: &mut UngDungXuong) -> Vec<String> {
    u.dong_bo_xem();
    u.xem.tao_than.bang_mau.mat.iter().map(|(t, _)| t.clone()).collect()
}

#[test]
fn them_o_mat_chi_doi_bang_nhan_vat_giu_mau() {
    let goc = thu_muc("them");
    let mut u = app(&goc);
    assert_eq!(ten_mat(&mut u).len(), 5);
    let mau = u.du_an.ngoai_hinh.mau_mat;
    let nhung = MAC_DINH.iter().find(|(m, _)| *m == "mat").unwrap().1;
    ghi(&goc, "mat", &format!("{nhung}\n[[mau]]\nten = \"Tím\"\nrgb = [0.2, 0.05, 0.3]\n"));
    u.nhip_goi(false);
    let ten = ten_mat(&mut u);
    assert_eq!((ten.len(), ten[5].as_str()), (6, "Tím"), "{ten:?}");
    assert_eq!(bit(u.du_an.ngoai_hinh.mau_mat), bit(mau), "màu mắt của nhân vật không đổi");
    // ô nhân vật đang dùng biến mất khỏi bảng: nhân vật vẫn giữ RGB đang có
    let xanh = MAT[2].1;
    u.du_an.ngoai_hinh.mau_mat = xanh;
    ghi(&goc, "mat", "[[mau]]\nten = \"Chỉ một ô\"\nrgb = [0.3, 0.3, 0.3]\n");
    u.nhip_goi(false);
    assert_eq!(ten_mat(&mut u), ["Chỉ một ô"]);
    assert_eq!(bit(u.du_an.ngoai_hinh.mau_mat), bit(xanh));
    assert_eq!(u.nhat_ky.so_loi(), 0);
    std::fs::remove_dir_all(&goc).ok();
}

#[test]
fn xoa_goi_dia_ve_ban_nhung() {
    let goc = thu_muc("xoa");
    ghi(&goc, "mat", "[[mau]]\nten = \"Đĩa\"\nrgb = [0.3, 0.3, 0.3]\n");
    let mut u = app(&goc);
    assert_eq!(ten_mat(&mut u), ["Đĩa"], "gói đĩa thay gói nhúng cùng mã");
    std::fs::remove_dir_all(goc.join("mau").join("mat")).unwrap();
    u.nhip_goi(false); // vắng một nhịp: chưa tính là xoá
    assert_eq!(ten_mat(&mut u), ["Đĩa"]);
    u.nhip_goi(false);
    ten_mat(&mut u);
    trung("mat", &u.xem.tao_than.bang_mau.mat, &MAT);
    std::fs::remove_dir_all(&goc).ok();
}

#[test]
fn goi_hong_hai_nhip_mot_dong_giu_ban_tot() {
    let goc = thu_muc("hong");
    let mut u = app(&goc);
    ghi(&goc, "mat", "[[mau]]\nten = \"a\"\nrgb = [0.1, 0.1]\n");
    u.nhip_goi(false);
    u.nhip_goi(false);
    u.nhip_goi(false);
    assert_eq!(u.nhat_ky.so_loi(), 1, "gói hỏng nhiều nhịp: đúng một dòng");
    let dong = &u.nhat_ky.xem().loi[0].noi_dung;
    assert!(dong.contains("mau[0].rgb"), "{dong}");
    ten_mat(&mut u);
    trung("mat", &u.xem.tao_than.bang_mau.mat, &MAT);
    std::fs::remove_dir_all(&goc).ok();
}
