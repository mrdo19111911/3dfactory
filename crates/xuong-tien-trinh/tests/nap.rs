//! Nạp `plugin.toml`: đọc đúng mô tả, bắt lỗi ngay khi nạp, và `nap_thu_muc`.

mod chung;

use std::fs;
use std::path::Path;

use chung::{nhap, plugin};
use xuong_loi::{Loi, Plugin};
use xuong_tien_trinh::{nap_plugin, nap_thu_muc};

/// Ví dụ nguyên văn trong `plugins/README.md`.
const VI_DU: &str = r#"
ten = "sculta"
mo_ta = "dựng, đo và cắt gọt hình khối bằng lệnh"
chuong_trinh = "${env:XUONG_SRC|C:/Users/Ryzen/src}/sculta/target/release/sculta.exe"
qua_gio_giay = 120
thu_muc_chay = "${lam_viec}"

[moi_truong]
PYTHONIOENCODING = "utf-8"

[[lenh]]
ten = "eval"
mo_ta = "chạy mã Sculta, xuất lưới"
doi_so = ["eval", ["--in", "${vao.mesh}"], "--out", "${ra.mesh}", "${tep:code}"]
vao = [{ ten = "mesh", loai = "glb", tuy_chon = true }]
ra  = [{ ten = "mesh", loai = "glb" }]
van_ban_ra = ""
[lenh.tham_so]
code = ""
"#;

/// Ghi toml vào `<d>/plugin.toml`, nạp, và đòi phải là `MoTaSai` có nêu đường dẫn file + các chữ trong `co`.
fn sai(d: &Path, toml: &str, co: &[&str]) {
    let tep = d.join("plugin.toml");
    fs::write(&tep, toml).unwrap();
    match nap_plugin(&tep) {
        Err(Loi::MoTaSai(t)) => {
            assert!(t.contains(&tep.display().to_string()), "thiếu đường dẫn file: {t}");
            for c in co {
                assert!(t.contains(c), "thiếu `{c}` trong: {t}");
            }
        }
        Err(khac) => panic!("muốn MoTaSai, được {khac:?}"),
        Ok(_) => panic!("muốn MoTaSai nhưng nạp được:\n{toml}"),
    }
}

/// Plugin `thu` có một lệnh `l` với các dòng `than` (doi_so, vao, ra…).
fn mot_lenh(than: &str) -> String {
    format!("ten = \"thu\"\nchuong_trinh = \"python\"\n[[lenh]]\nten = \"l\"\n{than}\n")
}

#[test]
fn doc_dung_vi_du_trong_readme() {
    let d = nhap("vi du");
    let p = plugin(&d, VI_DU);
    assert_eq!(p.ten(), "sculta");
    assert_eq!(p.mo_ta(), "dựng, đo và cắt gọt hình khối bằng lệnh");
    let lenh = p.lenh();
    assert_eq!(lenh.len(), 1);
    let l = p.tim_lenh("eval").unwrap();
    assert_eq!(l.mo_ta, "chạy mã Sculta, xuất lưới");
    assert_eq!((l.vao.len(), l.vao[0].ten.as_str(), l.vao[0].loai.as_str(), l.vao[0].tuy_chon), (1, "mesh", "glb", true));
    assert_eq!((l.ra.len(), l.ra[0].ten.as_str(), l.ra[0].tuy_chon), (1, "mesh", false));
    assert_eq!(l.tham_so.get("code").map(String::as_str), Some(""));
    // chỉ cần `ten` + `chuong_trinh` là đủ
    let p = plugin(&d, "ten = \"toi_thieu\"\nchuong_trinh = \"python\"\n");
    assert!(p.lenh().is_empty() && p.mo_ta().is_empty());
}

#[test]
fn toml_sai_cu_phap_hoac_thieu_truong() {
    let d = nhap("toml sai");
    sai(&d, "ten = \"thu\nchuong_trinh = ", &[]);
    sai(&d, "ten = \"thu\"\n", &["chuong_trinh"]);
    sai(&d, "ten = \"thu\"\nchuong_trinh = \"python\"\nchuong_chinh = 1\n", &["chuong_chinh"]);
    sai(&d, &mot_lenh("doi_so = [1, 2]"), &[]);
    sai(&d, &mot_lenh("doi_so = [[[\"long\"]]]"), &[]);
    sai(&d, "ten = \"thu\"\nchuong_trinh = \"python\"\nqua_gio_giay = 0\n", &["qua_gio_giay"]);
    let tep = d.join("khong_co.toml");
    assert!(matches!(nap_plugin(&tep), Err(Loi::KhongThay(t)) if t.contains("khong_co.toml")));
}

#[test]
fn ten_sai_va_lenh_trung() {
    let d = nhap("ten sai");
    sai(&d, "ten = \"Sai Ten\"\nchuong_trinh = \"python\"\n", &["Sai Ten"]);
    sai(&d, "ten = \"\"\nchuong_trinh = \"python\"\n", &[]);
    sai(&d, "ten = \"thu\"\nchuong_trinh = \"python\"\n[[lenh]]\nten = \"a.b\"\n", &["thu", "a.b"]);
    sai(&d, "ten = \"thu\"\nchuong_trinh = \"python\"\n[[lenh]]\nten = \"a\"\n[[lenh]]\nten = \"a\"\n", &["thu", "`a`", "hai lần"]);
    sai(&d, &mot_lenh("vao = [{ ten = \"m\", loai = \"glb\" }, { ten = \"m\", loai = \"png\" }]"), &["`m`"]);
    sai(&d, &mot_lenh("van_ban_ra = \"khong_khai\""), &["van_ban_ra", "khong_khai"]);
}

#[test]
fn ten_cong_va_loai_khong_thoat_khoi_thu_muc() {
    let d = nhap("ten cong");
    for ten in [r"x\\..\\..\\y", "../y", "a/b", "c:d", "", "Hoa"] {
        for cong in ["vao", "ra"] {
            let toml = mot_lenh(&format!("{cong} = [{{ ten = \"{ten}\", loai = \"glb\" }}]"));
            sai(&d, &toml, &["`l`", &format!("`{}`", ten.replace(r"\\", r"\"))]);
        }
    }
    for loai in ["glb/../..", "..", "a\\\\b", "x:y", ""] {
        sai(&d, &mot_lenh(&format!("ra = [{{ ten = \"m\", loai = \"{loai}\" }}]")), &["`l`", "loai"]);
    }
}

#[test]
fn bay_plugin_that_van_nap_duoc() {
    // chỉ ĐỌC plugin.toml thật (không chạy exe)
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins");
    let mut ten = Vec::new();
    for p in ["bonedry", "ffmpeg", "hullyeah", "humancreator", "jolteon", "khung", "sculta"] {
        let tep = goc.join(p).join("plugin.toml");
        ten.push(nap_plugin(&tep).unwrap_or_else(|e| panic!("{e}")).ten().to_string());
    }
    assert_eq!(ten.len(), 7);
}

#[test]
fn cho_the_la_bi_bat_khi_nap() {
    let d = nhap("cho the la");
    let cong = "vao = [{ ten = \"a\", loai = \"txt\" }]\nra = [{ ten = \"b\", loai = \"txt\" }]\n[lenh.tham_so]\nc = \"\"";
    // loại chỗ thế không có trong bảng
    sai(&d, &mot_lenh(&format!("doi_so = [\"${{la.x}}\"]\n{cong}")), &["thu", "`l`", "${la.x}", "doi_so"]);
    sai(&d, &mot_lenh(&format!("doi_so = [[\"--x\", \"${{vao}}\"]]\n{cong}")), &["`l`", "${vao}"]);
    sai(&d, &mot_lenh(&format!("doi_so = [\"${{ra.b\"]\n{cong}")), &["`l`", "thiếu dấu"]);
    // đúng loại nhưng nhắc cổng / tham số không khai
    for the in ["${vao.b}", "${ra.a}", "${ts.a}", "${tep:b}", "${cha:vao.b}", "${cha:ra.a}"] {
        sai(&d, &mot_lenh(&format!("doi_so = [\"x\", [\"--k=1{the}\"]]\n{cong}")), &["thu", "`l`", the]);
    }
    // ở các trường mức plugin cũng bị bắt, có nêu trường
    sai(&d, "ten = \"thu\"\nchuong_trinh = \"${chuong}\"\n", &["thu", "chuong_trinh", "${chuong}"]);
    sai(&d, "ten = \"thu\"\nchuong_trinh = \"p\"\nthu_muc_chay = \"${o.dau}\"\n", &["thu_muc_chay", "${o.dau}"]);
    sai(&d, "ten = \"thu\"\nchuong_trinh = \"p\"\n[moi_truong]\nK = \"${env:}\"\n", &["moi_truong.K", "${env:}"]);
    let chung = "ten = \"thu\"\nchuong_trinh = \"p\"\n[moi_truong]\nK = \"${ts.khong_khai}\"\n[[lenh]]\nten = \"l\"\n";
    sai(&d, chung, &["`l`", "moi_truong.K", "${ts.khong_khai}"]);
    // các chỗ thế hợp lệ thì nạp được
    let dung = "doi_so = [\"${vao.a}${ra.b}${ts.c}${tep:c}${cha:vao.a}${cha:ra.b}${lam_viec}${plugin}${env:A}${env:A|b}\"]";
    plugin(&d, &mot_lenh(&format!("{dung}\n{cong}")));
}

#[test]
fn nap_thu_muc_xep_theo_ten_va_bao_loi_ro() {
    let d = nhap("thu muc");
    let goc = d.join("plugins");
    for ten in ["b_hai", "a_mot", "khong_phai_plugin"] {
        fs::create_dir_all(goc.join(ten)).unwrap();
    }
    fs::write(goc.join("b_hai").join("plugin.toml"), "ten = \"hai\"\nchuong_trinh = \"python\"\n").unwrap();
    fs::write(goc.join("a_mot").join("plugin.toml"), "ten = \"mot\"\nchuong_trinh = \"python\"\n").unwrap();
    fs::write(goc.join("khong_phai_plugin").join("ghi_chu.txt"), "x").unwrap();
    fs::write(goc.join("README.md"), "x").unwrap();
    let ds = nap_thu_muc(&goc).unwrap();
    assert_eq!(ds.iter().map(|p| p.ten()).collect::<Vec<_>>(), vec!["mot", "hai"]);

    // một plugin.toml hỏng → lỗi nêu đường dẫn file đó, không âm thầm bỏ qua
    fs::create_dir_all(goc.join("c_hong")).unwrap();
    let hong = goc.join("c_hong").join("plugin.toml");
    fs::write(&hong, "ten = [").unwrap();
    match nap_thu_muc(&goc) {
        Err(Loi::MoTaSai(t)) => assert!(t.contains(&hong.display().to_string()), "{t}"),
        khac => panic!("muốn MoTaSai, được {:?}", khac.map(|v| v.len())),
    }
    match nap_thu_muc(&d.join("khong_co_thu_muc")) {
        Err(Loi::KhongThay(t)) => assert!(t.contains("khong_co_thu_muc"), "{t}"),
        khac => panic!("muốn KhongThay, được {:?}", khac.map(|v| v.len())),
    }
}
