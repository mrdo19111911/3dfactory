//! Thử `chay_luong`: nội dung đúng, thứ tự, biến, lỗi nêu id bước, bộ nhớ đệm.

mod chung;

use std::fs;

use chung::{doc, kho, luong, nhap, tuy_chon, BA_BUOC, BA_BUOC_NGUOC};
use xuong_loi::Loi;
use xuong_luong::chay_luong;

#[test]
fn ba_buoc_noi_nhau() {
    let d = nhap("ba_buoc");
    let (kho, gia) = kho();
    let tc = tuy_chon(&d, false);
    let bc = chay_luong(&kho, &luong(BA_BUOC), &tc).unwrap();
    let ra = d.join("ra");
    assert_eq!(doc(&ra.join("a_tep.txt")), "xin"); // tên tự đặt <id>_<cong>.<loai>
    assert_eq!(doc(&ra.join("b_tep.txt")), "xin?");
    assert_eq!(doc(&ra.join("cuoi.txt")), "xin?xin!");
    assert_eq!(bc.buoc.iter().map(|b| b.id.as_str()).collect::<Vec<_>>(), ["a", "b", "c"]);
    assert_eq!(bc.buoc[2].dung, "gia.noi");
    assert_eq!(bc.buoc[2].ra["tep"], ra.join("cuoi.txt"));
    assert_eq!(bc.buoc[2].van_ban, "8 byte");
    assert!(bc.buoc.iter().all(|b| !b.tu_nho));
    assert_eq!(bc.xem, [ra.join("a_tep.txt"), ra.join("cuoi.txt")]);
    assert_eq!(gia.so_lan(), 3);
    for id in ["a", "b", "c"] {
        assert!(ra.join("_nhap").join(id).join("khoa.txt").is_file());
    }
}

#[test]
fn khai_bao_nguoc_van_dung() {
    let d = nhap("nguoc");
    let (kho, _) = kho();
    let bc = chay_luong(&kho, &luong(BA_BUOC_NGUOC), &tuy_chon(&d, false)).unwrap();
    assert_eq!(bc.buoc.iter().map(|b| b.id.as_str()).collect::<Vec<_>>(), ["a", "b", "c"]);
    assert_eq!(doc(&d.join("ra").join("cuoi.txt")), "xin?xin!");
}

#[test]
fn bien_ghi_de_va_do_la_kep() {
    let d = nhap("bien");
    let (kho, _) = kho();
    let l = luong(
        r#"
ten = "bien"
[bien]
ten = "ghế"
cao = "0.45"
[[buoc]]
id = "a"
dung = "gia.tao"
ra = { tep = "thu_muc_con/ma.txt" }
tham_so = { noi_dung = "${ten} = box(${cao}); print(f\"$${ten}\")" }
"#,
    );
    let mut tc = tuy_chon(&d, false);
    chay_luong(&kho, &l, &tc).unwrap();
    assert_eq!(doc(&d.join("ra/thu_muc_con/ma.txt")), "ghế = box(0.45); print(f\"${ten}\")");
    tc.bien.insert("cao".into(), "0.9".into());
    chay_luong(&kho, &l, &tc).unwrap();
    assert_eq!(doc(&d.join("ra/thu_muc_con/ma.txt")), "ghế = box(0.9); print(f\"${ten}\")");
}

#[test]
fn thieu_bien_neu_buoc_va_ten() {
    let d = nhap("thieu_bien");
    let (kho, gia) = kho();
    let l = luong(
        r#"
ten = "thieu"
[[buoc]]
id = "dau"
dung = "gia.tao"
tham_so = { noi_dung = "ổn" }
[[buoc]]
id = "sau"
dung = "gia.tao"
tham_so = { noi_dung = "${khong_co}" }
"#,
    );
    let e = chay_luong(&kho, &l, &tuy_chon(&d, false)).unwrap_err();
    assert!(matches!(&e, Loi::YeuCauSai(t) if t.starts_with("bước `sau`: ") && t.contains("khong_co")), "{e}");
    assert_eq!(gia.so_lan(), 0, "thiếu biến phải báo trước khi chạy bước nào");
}

#[test]
fn loi_o_buoc_giua_neu_id() {
    let d = nhap("loi_giua");
    let (kho, gia) = kho();
    let l = luong(
        r#"
ten = "loi"
[[buoc]]
id = "dau"
dung = "gia.tao"
tham_so = { noi_dung = "1" }
[[buoc]]
id = "giua"
dung = "gia.hong"
[[buoc]]
id = "cuoi"
dung = "gia.noi"
vao = { a = "${dau.tep}" }
"#,
    );
    let e = chay_luong(&kho, &l, &tuy_chon(&d, false)).unwrap_err();
    assert!(matches!(&e, Loi::ChayLoi(t) if t.starts_with("bước `giua`: ") && t.contains("luôn lỗi")), "{e}");
    assert_eq!(gia.so_lan(), 1, "bước sau bước lỗi không được chạy");
    assert!(d.join("ra/dau_tep.txt").is_file());
    assert!(!d.join("ra/cuoi_tep.txt").exists());
}

#[test]
fn file_vao_co_san() {
    let d = nhap("co_san");
    let (kho, gia) = kho();
    let l = luong("ten = \"cs\"\n[[buoc]]\nid = \"n\"\ndung = \"gia.noi\"\nvao = { a = \"nguon/co_san.txt\" }\n");
    let tc = tuy_chon(&d, true);
    let e = chay_luong(&kho, &l, &tc).unwrap_err();
    assert!(matches!(&e, Loi::KhongThay(t) if t.starts_with("bước `n`: ") && t.contains("co_san.txt")), "{e}");
    fs::create_dir_all(d.join("nguon")).unwrap();
    fs::write(d.join("nguon/co_san.txt"), "cũ").unwrap();
    assert!(!chay_luong(&kho, &l, &tc).unwrap().buoc[0].tu_nho);
    assert_eq!(doc(&d.join("ra/n_tep.txt")), "cũ!");
    assert!(chay_luong(&kho, &l, &tc).unwrap().buoc[0].tu_nho);
    // đổi NỘI DUNG file vào → chạy lại
    fs::write(d.join("nguon/co_san.txt"), "mới").unwrap();
    assert!(!chay_luong(&kho, &l, &tc).unwrap().buoc[0].tu_nho);
    assert_eq!(doc(&d.join("ra/n_tep.txt")), "mới!");
    assert_eq!(gia.so_lan(), 2);
}

#[test]
fn nho_lan_hai_khong_chay_lai() {
    let d = nhap("nho");
    let (kho, gia) = kho();
    let l = luong(BA_BUOC);
    let mut tc = tuy_chon(&d, true);
    let nho = |bc: &xuong_luong::BaoCao| bc.buoc.iter().map(|b| b.tu_nho).collect::<Vec<_>>();

    let bc1 = chay_luong(&kho, &l, &tc).unwrap();
    assert_eq!(nho(&bc1), [false, false, false]);
    let bc2 = chay_luong(&kho, &l, &tc).unwrap();
    assert_eq!(nho(&bc2), [true, true, true]);
    assert_eq!(gia.so_lan(), 3);
    assert_eq!(bc2.buoc[2].van_ban, "8 byte", "văn bản đọc lại từ đĩa");
    assert_eq!(bc2.buoc[2].ra, bc1.buoc[2].ra);
    assert_eq!(bc2.xem, bc1.xem);

    // xoá file ra của bước cuối → chỉ bước đó chạy lại
    fs::remove_file(d.join("ra/cuoi.txt")).unwrap();
    assert_eq!(nho(&chay_luong(&kho, &l, &tc).unwrap()), [true, true, false]);
    assert_eq!(gia.so_lan(), 4);
    assert_eq!(doc(&d.join("ra/cuoi.txt")), "xin?xin!");

    // đổi tham số bước đầu (qua biến) → các bước phụ thuộc tự chạy lại vì nội dung file vào đổi
    tc.bien.insert("loi".into(), "chào".into());
    assert_eq!(nho(&chay_luong(&kho, &l, &tc).unwrap()), [false, false, false]);
    assert_eq!(gia.so_lan(), 7);
    assert_eq!(doc(&d.join("ra/cuoi.txt")), "chào?chào!");
    assert_eq!(nho(&chay_luong(&kho, &l, &tc).unwrap()), [true, true, true]);

    // dung_nho = false: luôn chạy, nhưng vẫn ghi khoá để lần sau dùng được
    tc.dung_nho = false;
    assert_eq!(nho(&chay_luong(&kho, &l, &tc).unwrap()), [false, false, false]);
    assert_eq!(gia.so_lan(), 10);
    tc.dung_nho = true;
    assert_eq!(nho(&chay_luong(&kho, &l, &tc).unwrap()), [true, true, true]);
    assert_eq!(gia.so_lan(), 10);
}

#[test]
fn nho_chi_chay_lai_phan_bi_anh_huong() {
    let d = nhap("nho_mot_phan");
    let (kho, gia) = kho();
    let mau = |duoi: &str| {
        luong(&format!(
            "ten = \"mp\"\n[[buoc]]\nid = \"a\"\ndung = \"gia.tao\"\ntham_so = {{ noi_dung = \"1\" }}\n\
             [[buoc]]\nid = \"b\"\ndung = \"gia.noi\"\nvao = {{ a = \"${{a.tep}}\" }}\ntham_so = {{ duoi = \"{duoi}\" }}\n\
             [[buoc]]\nid = \"c\"\ndung = \"gia.noi\"\nvao = {{ a = \"${{b.tep}}\" }}\n"
        ))
    };
    let tc = tuy_chon(&d, true);
    chay_luong(&kho, &mau("x"), &tc).unwrap();
    // đổi tham số bước GIỮA: a giữ nguyên, b và c chạy lại
    let bc = chay_luong(&kho, &mau("y"), &tc).unwrap();
    assert_eq!(bc.buoc.iter().map(|b| b.tu_nho).collect::<Vec<_>>(), [true, false, false]);
    assert_eq!(gia.so_lan(), 5);
    assert_eq!(doc(&d.join("ra/c_tep.txt")), "1y!");
}
