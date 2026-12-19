//! Thế chỗ lúc chạy: từng loại chỗ thế, nhóm bị bỏ, `${tep:}`, `${env:}`, `{{...}}` trong giá trị tham số.

mod chung;

use std::fs;

use chung::{chu, nhap, plugin, xuoi, yeu_cau, GHI_DOI_SO};
use xuong_loi::{Loi, Plugin};

#[test]
fn the_tung_loai() {
    let d = nhap("tung loai");
    let p = plugin(&d, &format!(r#"
ten = "thu"
chuong_trinh = "python"
[[lenh]]
ten = "ghi"
doi_so = ["-c", {GHI_DOI_SO}, "${{ra.tep}}", "${{vao.a}}", "${{ts.chu}}", "x=${{lam_viec}}/y", "${{plugin}}",
          "${{cha:vao.a}}", "${{cha:ra.tep}}", "${{ts.mac}}"]
vao = [{{ ten = "a", loai = "txt" }}]
ra  = [{{ ten = "tep", loai = "txt" }}]
[lenh.tham_so]
chu = ""
mac = "mặc định"
"#));
    let a = d.join("vao a.txt");
    fs::write(&a, "a").unwrap();
    let ra = d.join("ra").join("sau").join("kq.txt"); // thư mục cha chưa có: plugin phải tự tạo
    let mut yc = yeu_cau(&d);
    yc.vao.insert("a".into(), a.clone());
    yc.ra.insert("tep".into(), ra.clone());
    yc.tham_so.insert("chu".into(), "chào \"bạn\"".into());
    let kq = p.chay("ghi", &yc).unwrap();
    assert_eq!(kq.ra, yc.ra);
    let muon = [
        chu(&a),
        "chào \"bạn\"".to_string(),
        format!("x={}/y", chu(&yc.thu_muc_lam_viec)),
        chu(&d),
        chu(&d),
        chu(ra.parent().unwrap()),
        "mặc định".to_string(),
    ];
    assert_eq!(fs::read_to_string(&ra).unwrap(), muon.join("|"));
}

#[test]
fn nhom_bi_bo_khi_thieu_cong_tuy_chon() {
    let d = nhap("nhom");
    let p = plugin(&d, &format!(r#"
ten = "thu"
chuong_trinh = "python"
[[lenh]]
ten = "ghi"
doi_so = ["-c", {GHI_DOI_SO}, "${{ra.tep}}", ["--a", "${{vao.a}}"], ["--b", "${{vao.b}}"],
          ["--cha-b", "${{cha:vao.b}}"], ["--giu"], "cuoi"]
vao = [{{ ten = "a", loai = "txt", tuy_chon = true }}, {{ ten = "b", loai = "txt", tuy_chon = true }}]
ra  = [{{ ten = "tep", loai = "txt" }}]
"#));
    let a = d.join("a.txt");
    fs::write(&a, "a").unwrap();
    let mut yc = yeu_cau(&d);
    yc.ra.insert("tep".into(), d.join("kq.txt"));
    yc.vao.insert("a".into(), a.clone());
    p.chay("ghi", &yc).unwrap();
    assert_eq!(fs::read_to_string(d.join("kq.txt")).unwrap(), format!("--a|{}|--giu|cuoi", chu(&a)));

    // cấp cả b: không nhóm nào bị bỏ
    yc.vao.insert("b".into(), a.clone());
    p.chay("ghi", &yc).unwrap();
    let muon = format!("--a|{0}|--b|{0}|--cha-b|{1}|--giu|cuoi", chu(&a), chu(&d));
    assert_eq!(fs::read_to_string(d.join("kq.txt")).unwrap(), muon);
}

#[test]
fn cong_tuy_chon_ngoai_nhom_ma_thieu_thi_bao_loi() {
    let d = nhap("ngoai nhom");
    let p = plugin(&d, &format!(r#"
ten = "thu"
chuong_trinh = "python"
[[lenh]]
ten = "ghi"
doi_so = ["-c", {GHI_DOI_SO}, "${{ra.tep}}", "${{vao.a}}"]
vao = [{{ ten = "a", loai = "txt", tuy_chon = true }}]
ra  = [{{ ten = "tep", loai = "txt" }}]
"#));
    let mut yc = yeu_cau(&d);
    yc.ra.insert("tep".into(), d.join("kq.txt"));
    match p.chay("ghi", &yc) {
        Err(Loi::YeuCauSai(t)) => assert!(t.contains("thu.ghi") && t.contains("`a`"), "{t}"),
        khac => panic!("muốn YeuCauSai, được {khac:?}"),
    }
    assert!(!d.join("kq.txt").exists());
}

#[test]
fn tep_ghi_tham_so_ra_file() {
    let d = nhap("tep");
    let p = plugin(&d, &format!(r#"
ten = "thu"
chuong_trinh = "python"
[[lenh]]
ten = "ghi"
doi_so = ["-c", {GHI_DOI_SO}, "${{ra.tep}}", "${{tep:code}}", ["--them", "${{tep:them}}"]]
ra  = [{{ ten = "tep", loai = "txt" }}]
[lenh.tham_so]
code = ""
them = "x"
"#));
    let mut yc = yeu_cau(&d);
    yc.ra.insert("tep".into(), d.join("kq.txt"));
    yc.tham_so.insert("code".into(), "dòng 1\ndòng \"2\"".into());
    p.chay("ghi", &yc).unwrap();
    let tep_code = yc.thu_muc_lam_viec.join("code.txt");
    let tep_them = yc.thu_muc_lam_viec.join("them.txt");
    assert_eq!(fs::read_to_string(&tep_code).unwrap(), "dòng 1\ndòng \"2\"");
    assert_eq!(fs::read_to_string(&tep_them).unwrap(), "x");
    assert_eq!(fs::read_to_string(d.join("kq.txt")).unwrap(), format!("{}|--them|{}", chu(&tep_code), chu(&tep_them)));
}

#[test]
fn env_co_mac_dinh_va_thieu() {
    let d = nhap("env");
    let toml = |cuoi: &str| format!(r#"
ten = "thu"
chuong_trinh = "${{env:XUONG_TT_KHONG_CO|python}}"
[[lenh]]
ten = "ghi"
doi_so = ["-c", {GHI_DOI_SO}, "${{ra.tep}}", "${{env:XUONG_TT_KHONG_CO|mặc định|có gạch}}", "{cuoi}"]
ra  = [{{ ten = "tep", loai = "txt" }}]
"#);
    let mut yc = yeu_cau(&d);
    yc.ra.insert("tep".into(), d.join("kq.txt"));
    // biến có thật (PATH luôn có) + biến thiếu có mặc định
    plugin(&d, &toml("${env:PATH}")).chay("ghi", &yc).unwrap();
    let kq = fs::read_to_string(d.join("kq.txt")).unwrap();
    assert_eq!(kq, format!("mặc định|có gạch|{}", std::env::var("PATH").unwrap()));
    // biến thiếu, không mặc định → lỗi nêu tên biến
    match plugin(&d, &toml("${env:XUONG_TT_KHONG_CO}")).chay("ghi", &yc) {
        Err(Loi::KhongThay(t)) => assert!(t.contains("XUONG_TT_KHONG_CO") && t.contains("thu.ghi"), "{t}"),
        khac => panic!("muốn KhongThay, được {khac:?}"),
    }
}

#[test]
fn duong_dan_trong_gia_tri_tham_so() {
    let d = nhap("ngoac kep");
    let p = plugin(&d, &format!(r#"
ten = "thu"
chuong_trinh = "python"
[[lenh]]
ten = "ghi"
doi_so = ["-c", {GHI_DOI_SO}, "${{ra.tep}}", "${{ts.code}}", "${{tep:code}}"]
vao = [{{ ten = "mesh", loai = "glb" }}, {{ ten = "phu", loai = "glb", tuy_chon = true }}]
ra  = [{{ ten = "tep", loai = "txt" }}]
[lenh.tham_so]
code = ""
"#));
    let mesh = d.join("luoi vao.glb");
    fs::write(&mesh, "m").unwrap();
    let ra = d.join("kq.txt");
    let mut yc = yeu_cau(&d);
    yc.vao.insert("mesh".into(), mesh.clone());
    yc.ra.insert("tep".into(), ra.clone());
    yc.tham_so.insert("code".into(), "load(\"{{vao.mesh}}\") {{khac}} {{ {{lam_viec}}/t {{ra.tep}} {{dở".into());
    p.chay("ghi", &yc).unwrap();
    let muon = format!(
        "load(\"{}\") {{{{khac}}}} {{{{ {}/t {} {{{{dở",
        xuoi(&mesh),
        xuoi(&yc.thu_muc_lam_viec),
        xuoi(&ra)
    );
    assert!(!muon.contains('\\'));
    assert_eq!(fs::read_to_string(yc.thu_muc_lam_viec.join("code.txt")).unwrap(), muon);
    let tep_code = chu(&yc.thu_muc_lam_viec.join("code.txt"));
    assert_eq!(fs::read_to_string(&ra).unwrap(), format!("{muon}|{tep_code}"));

    // cổng tuỳ chọn không được cấp, và tên cổng không có trong lệnh → YeuCauSai nêu plugin.lệnh và tên
    for (gia_tri, ten) in [("{{vao.phu}}", "phu"), ("{{vao.la}}", "la"), ("{{ra.la}}", "la")] {
        yc.tham_so.insert("code".into(), gia_tri.into());
        match p.chay("ghi", &yc) {
            Err(Loi::YeuCauSai(t)) => assert!(t.contains("thu.ghi") && t.contains(&format!("`{ten}`")), "{t}"),
            khac => panic!("{gia_tri}: muốn YeuCauSai, được {khac:?}"),
        }
    }
}
