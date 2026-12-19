//! Thử `kiem_luong` và `doc_luong`.

mod chung;

use std::fs;

use chung::{kho, luong, nhap, BA_BUOC, BA_BUOC_NGUOC};
use xuong_loi::Loi;
use xuong_luong::{doc_luong, kiem_luong};

/// Kiểm một luồng viết bằng TOML, trả lỗi.
fn loi_cua(toml_chu: &str) -> Loi {
    let (kho, _) = kho();
    kiem_luong(&kho, &luong(toml_chu)).unwrap_err()
}

#[test]
fn thu_tu_on_dinh() {
    let (kho, _) = kho();
    assert_eq!(kiem_luong(&kho, &luong(BA_BUOC)).unwrap(), ["a", "b", "c"]);
    assert_eq!(kiem_luong(&kho, &luong(BA_BUOC_NGUOC)).unwrap(), ["a", "b", "c"]);
    // không ràng buộc thì giữ thứ tự khai báo
    let roi = r#"
ten = "roi"
[[buoc]]
id = "z"
dung = "gia.tao"
tham_so = { noi_dung = "1" }
[[buoc]]
id = "y"
dung = "gia.noi"
vao = { a = "${x.tep}" }
[[buoc]]
id = "m"
dung = "gia.tao"
tham_so = { noi_dung = "2" }
[[buoc]]
id = "x"
dung = "gia.tao"
tham_so = { noi_dung = "3" }
"#;
    assert_eq!(kiem_luong(&kho, &luong(roi)).unwrap(), ["z", "m", "x", "y"]);
}

#[test]
fn vong_lap() {
    let e = loi_cua(
        r#"
ten = "vong"
[[buoc]]
id = "dau"
dung = "gia.tao"
tham_so = { noi_dung = "1" }
[[buoc]]
id = "p"
dung = "gia.noi"
vao = { a = "${q.tep}" }
[[buoc]]
id = "q"
dung = "gia.noi"
vao = { a = "${p.tep}" }
"#,
    );
    assert!(matches!(&e, Loi::MoTaSai(t) if t.contains("vòng lặp") && t.contains("p, q") && !t.contains("dau")), "{e}");
    let e = loi_cua("ten = \"tu\"\n[[buoc]]\nid = \"s\"\ndung = \"gia.noi\"\nvao = { a = \"${s.tep}\" }\n");
    assert!(matches!(&e, Loi::MoTaSai(t) if t.contains("vòng lặp")), "{e}");
}

#[test]
fn tham_chieu_sai() {
    let mau = |vao: &str| {
        format!(
            "ten = \"t\"\n[[buoc]]\nid = \"a\"\ndung = \"gia.tao\"\ntham_so = {{ noi_dung = \"1\" }}\n\
             [[buoc]]\nid = \"b\"\ndung = \"gia.noi\"\nvao = {{ a = \"{vao}\" }}\n"
        )
    };
    let e = loi_cua(&mau("${khong_co.tep}"));
    assert!(matches!(&e, Loi::KhongThay(t) if t.contains("bước `b`") && t.contains("khong_co")), "{e}");
    let e = loi_cua(&mau("${a.la}"));
    assert!(matches!(&e, Loi::KhongThay(t) if t.contains("a.la")), "{e}");
    let e = loi_cua(&mau("${a}"));
    assert!(matches!(&e, Loi::YeuCauSai(t) if t.contains("id.cong")), "{e}");
    let e = loi_cua(&mau("truoc_${a.tep}"));
    assert!(matches!(&e, Loi::YeuCauSai(_)), "{e}");
}

#[test]
fn id_sai_va_trung() {
    let e = loi_cua(
        "ten = \"t\"\n[[buoc]]\nid = \"a\"\ndung = \"gia.hong\"\n[[buoc]]\nid = \"a\"\ndung = \"gia.hong\"\n",
    );
    assert!(matches!(&e, Loi::MoTaSai(t) if t.contains("`a`") && t.contains("trùng")), "{e}");
    let e = loi_cua("ten = \"t\"\n[[buoc]]\nid = \"Sai-Ten\"\ndung = \"gia.hong\"\n");
    assert!(matches!(&e, Loi::MoTaSai(t) if t.contains("Sai-Ten")), "{e}");
}

#[test]
fn plugin_lenh_cong_tham_so_la() {
    let mot = |than: &str| loi_cua(&format!("ten = \"t\"\n[[buoc]]\nid = \"a\"\n{than}\n"));
    assert!(matches!(mot("dung = \"sai_dang\""), Loi::YeuCauSai(t) if t.contains("bước `a`")));
    assert!(matches!(mot("dung = \"khong_co.x\""), Loi::KhongThay(_)));
    assert!(matches!(mot("dung = \"gia.khong_co\""), Loi::KhongThay(_)));
    assert!(matches!(mot("dung = \"gia.tao\"\ntham_so = { noi_dung = \"1\", la = \"2\" }"), Loi::YeuCauSai(t) if t.contains("`la`")));
    assert!(matches!(mot("dung = \"gia.tao\""), Loi::YeuCauSai(t) if t.contains("noi_dung")));
    assert!(matches!(mot("dung = \"gia.tao\"\ntham_so = { noi_dung = \"1\" }\nra = { la = \"x.txt\" }"), Loi::YeuCauSai(t) if t.contains("`la`")));
    assert!(matches!(mot("dung = \"gia.noi\"\nvao = { a = \"x.txt\", la = \"y.txt\" }"), Loi::YeuCauSai(t) if t.contains("`la`")));
    assert!(matches!(mot("dung = \"gia.noi\""), Loi::YeuCauSai(t) if t.contains("thiếu cổng vào `a`")));
}

#[test]
fn ten_file_ra_sai() {
    let mot = |ten: &str| {
        loi_cua(&format!(
            "ten = \"t\"\n[[buoc]]\nid = \"a\"\ndung = \"gia.tao\"\ntham_so = {{ noi_dung = \"1\" }}\nra = {{ tep = '{ten}' }}\n"
        ))
    };
    for ten in ["../ngoai.txt", "con/../../x.txt", "/tuyet_doi.txt", r"C:\x.txt", r"\\may\x.txt", "_nhap/a/khoa.txt", ""] {
        let e = mot(ten);
        assert!(matches!(&e, Loi::MoTaSai(t) if t.contains("bước `a`")), "{ten}: {e}");
    }
    // hai bước ghi cùng một file (kể cả trùng với tên tự đặt `<id>_<cong>.<loai>`)
    let hai = |ten: &str| {
        loi_cua(&format!(
            "ten = \"t\"\n[[buoc]]\nid = \"a\"\ndung = \"gia.tao\"\ntham_so = {{ noi_dung = \"1\" }}\n\
             [[buoc]]\nid = \"b\"\ndung = \"gia.tao\"\ntham_so = {{ noi_dung = \"2\" }}\nra = {{ tep = \"{ten}\" }}\n"
        ))
    };
    assert!(matches!(hai("a_tep.txt"), Loi::MoTaSai(t) if t.contains("a.tep") && t.contains("b.tep")));
    assert!(matches!(hai("./A_TEP.txt"), Loi::MoTaSai(_)));
}

#[test]
fn xem_sai() {
    let mot = |xem: &str| {
        loi_cua(&format!(
            "ten = \"t\"\nxem = [\"{xem}\"]\n[[buoc]]\nid = \"a\"\ndung = \"gia.tao\"\ntham_so = {{ noi_dung = \"1\" }}\n"
        ))
    };
    assert!(matches!(mot("b.tep"), Loi::KhongThay(t) if t.contains("b.tep")));
    assert!(matches!(mot("a.la"), Loi::KhongThay(_)));
    assert!(matches!(mot("khong_cham"), Loi::MoTaSai(_)));
}

#[test]
fn doc_luong_that_va_sai() {
    let d = nhap("doc");
    let tep = d.join("luong.toml");
    fs::write(&tep, BA_BUOC).unwrap();
    let l = doc_luong(&tep).unwrap();
    assert_eq!(l.ten, "ba_buoc");
    assert_eq!(l.buoc.len(), 3);
    assert_eq!(l.buoc[2].vao["a"], "${b.tep}");
    assert_eq!(l.bien["loi"], "xin");
    assert_eq!(l, luong(BA_BUOC));

    fs::write(&tep, "ten = \"hong\n[[buoc]\n").unwrap();
    assert!(matches!(doc_luong(&tep), Err(Loi::MoTaSai(t)) if t.contains("luong.toml")));
    fs::write(&tep, "[[buoc]]\nid = \"a\"\ndung = \"gia.tao\"\n").unwrap(); // thiếu `ten`
    assert!(matches!(doc_luong(&tep), Err(Loi::MoTaSai(_))));
    assert!(matches!(doc_luong(&d.join("khong_co.toml")), Err(Loi::KhongThay(_))));
}
