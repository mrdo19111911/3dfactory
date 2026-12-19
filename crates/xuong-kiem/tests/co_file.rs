//! KIEM-1.8: 6 file giả báo đúng `mong_doi`; ca khó cho bộ đếm hàm; quét thật `xuong/crates` ≤ 2 s.

use std::path::Path;
use std::time::Instant;

use xuong_kiem::co_file::{ham_dai, in_loi, kiem_tep, quet};
use xuong_kiem::gia::tep_rust_gia;
use xuong_kiem::kieu::{LoaiCo, LoiKiem, MucCo};

fn ham(ds: &[(&str, usize, usize)]) -> Vec<(String, usize, usize)> {
    ds.iter().map(|&(t, a, b)| (t.to_string(), a, b)).collect()
}

#[test]
fn sau_tep_gia_bao_dung_mong_doi() {
    for t in tep_rust_gia() {
        let ds = kiem_tep(&t.duong, &t.noi_dung);
        let loai: Vec<LoaiCo> = ds.iter().map(|l| l.loai).collect();
        assert_eq!(loai, t.mong_doi, "{}: {ds:?}", t.duong);
        assert!(ds.iter().all(|l| l.tep == t.duong));
    }
    let tep = tep_rust_gia();
    let d = kiem_tep(&tep[2].duong, &tep[2].noi_dung);
    assert_eq!((d[0].dong, d[0].muc), (2, MucCo::Loi));
    assert!(d[0].mo_ta.contains("dai") && d[0].mo_ta.contains("120"));
    assert_eq!(kiem_tep(&tep[3].duong, &tep[3].noi_dung)[0].dong, 3);
    assert_eq!(kiem_tep(&tep[1].duong, &tep[1].noi_dung)[0].muc, MucCo::CanhBao);
}

#[test]
fn chuoi_chua_ngoac_va_chu_thich_dong() {
    let s = "fn a() {\n    let s = \"}}}{ \\\" }\";\n    // }}}\n    let t = b\"{\";\n}\nfn b() {}\n";
    assert_eq!(ham_dai(s), ham(&[("a", 1, 5), ("b", 6, 1)]));
}

#[test]
fn chuoi_tho_nhieu_dong() {
    let s = "fn a() {\n    let s = r#\"\n } \" }\n\"#;\n    let t = r\"}\";\n    let u = br##\"\"#}\"##;\n}\nfn b() { }\n";
    assert_eq!(ham_dai(s), ham(&[("a", 1, 7), ("b", 8, 1)]));
}

#[test]
fn chu_thich_khoi_long_nhau() {
    let s = "/* fn gia() { */\nfn a() {\n    /* ngoài /* trong } */ { vẫn chú thích\n */\n    1;\n}\n";
    assert_eq!(ham_dai(s), ham(&[("a", 2, 5)]));
}

#[test]
fn ky_tu_ngoac() {
    let s = "fn a() -> char {\n    let _ = ['{', '}', '\\'', '\\u{7b}', 'é'];\n    let _ = b'{';\n    '}'\n}\n";
    assert_eq!(ham_dai(s), ham(&[("a", 1, 5)]));
}

#[test]
fn lifetime_khong_nham_ky_tu() {
    let s = "fn a<'a, 'b>(x: &'a str, _y: &'b str) -> &'a str {\n    let _c = '{';\n    x\n}\nstruct S<'a>(&'a str);\nimpl<'a> S<'a> {\n    fn b(&self) -> &'a str {\n        self.0\n    }\n}\n";
    assert_eq!(ham_dai(s), ham(&[("a", 1, 4), ("b", 7, 3)]));
}

#[test]
fn closure_va_khoi_long() {
    let s = "fn a() {\n    let f = |x: i32| {\n        x + 1\n    };\n    if true { f(1); }\n    let g = move || { { } };\n}\n";
    assert_eq!(ham_dai(s), ham(&[("a", 1, 7)]));
}

#[test]
fn ham_long_trong_ham() {
    let s = "fn ngoai() {\n    fn trong(x: u8) -> u8 {\n        x\n    }\n    trong(1);\n}\n";
    assert_eq!(ham_dai(s), ham(&[("ngoai", 1, 6), ("trong", 2, 3)]));
}

#[test]
fn macro_rules_co_ngoac() {
    let s = "macro_rules! m {\n    ($t:ident) => {\n        fn $t() { let _ = \"{\"; }\n    };\n}\nfn sau() {\n    m!(x);\n}\n";
    assert_eq!(ham_dai(s), ham(&[("t", 3, 1), ("sau", 6, 3)]));
}

#[test]
fn trait_khai_bao_khong_than_va_kieu_con_tro_ham() {
    let s = "trait T {\n    fn khai(&self, f: fn(u32) -> u32) -> [u8; 4];\n    fn mac_dinh(&self) -> u8 {\n        0\n    }\n}\nfn goi(f: fn(u8) -> u8, a: [u8; 2])\nwhere\n    u8: Copy,\n{\n    f(a[0]);\n}\nextern \"C\" {\n    fn ngoai_c(x: i32) -> i32;\n}\n";
    assert_eq!(ham_dai(s), ham(&[("mac_dinh", 3, 3), ("goi", 7, 6)]));
}

#[test]
fn lib_rs_hop_le_va_co_logic() {
    let sach = "//! Crate.\n#![allow(dead_code)]\n\n/* khối\n chú thích */\npub mod a;\nmod b; // ghi chú\n#[cfg(test)]\nmod test;\npub(crate) use a::X;\npub use b::{\n    Y,\n    Z,\n};\n";
    assert!(kiem_tep("x/src/lib.rs", sach).is_empty());
    let ban = format!("{sach}#[derive(Debug)]\npub struct S;\n");
    let ds = kiem_tep("x\\src\\lib.rs", &ban);
    assert_eq!((ds.len(), ds[0].loai, ds[0].dong), (1, LoaiCo::LibCoLogic, 16));
    assert!(kiem_tep("x/src/khong_lib.rs", &ban).is_empty());
    assert_eq!(kiem_tep("x/src/lib.rs", "pub mod a {\n}\n")[0].dong, 1);
}

#[test]
fn in_loi_co_dong_tong_ket() {
    let mut ds = Vec::new();
    for t in tep_rust_gia() {
        ds.extend(kiem_tep(&t.duong, &t.noi_dung));
    }
    let s = in_loi(&ds);
    let dong: Vec<&str> = s.lines().collect();
    assert_eq!(dong.last(), Some(&"3 lỗi, 1 cảnh báo"));
    assert!(dong[0].starts_with("gia/a/src/ham_dai.rs:2") && dong[0].contains("LỖI") && dong[0].contains("ham_dai"));
    assert!(dong[3].contains("CẢNH BÁO") && dong[3].contains("gan_tran_dong"));
    assert_eq!(in_loi(&[]), "0 lỗi, 0 cảnh báo\n");
}

#[test]
fn quet_thu_muc_khong_co_bao_io() {
    assert!(matches!(quet(Path::new("khong_co_thu_muc_nay")), Err(LoiKiem::Io { .. })));
}

#[test]
fn quet_that_xuong_crates_duoi_2_giay() {
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("crates/");
    // 2026-12-14 (người dùng đồng ý sửa test): đọc lạnh ~2000 tệp sau bước dựng sẵn làm lượt đầu chậm giả;
    // quét làm ấm một lần, KHÔNG bấm giờ, nhưng kết quả vẫn phải khớp lượt đo.
    let t_am = Instant::now();
    let am = quet(goc).expect("quét làm ấm được");
    println!("DO quet_lam_am_giay={:.3}", t_am.elapsed().as_secs_f64());
    let t0 = Instant::now();
    let ds = quet(goc).expect("quét được");
    let giay = t0.elapsed().as_secs_f64();
    let so_tep = ds.iter().map(|l| &l.tep).collect::<std::collections::BTreeSet<_>>().len();
    let loi = ds.iter().filter(|l| l.muc == MucCo::Loi).count();
    println!("DO quet_giay={giay:.3} (tệp có vi phạm: {so_tep}, lỗi: {loi}, cảnh báo: {})", ds.len() - loi);
    assert!(ds.iter().all(|l| !l.tep.contains("target")));
    assert!(am.iter().all(|l| !l.tep.contains("target")));
    assert_eq!((am.len(), am.iter().filter(|l| l.muc == MucCo::Loi).count()), (ds.len(), loi), "lượt làm ấm lệch lượt đo");
    assert!(giay <= 2.0, "quét {giay:.3} s > 2 s");
    let mut ham_dai_nhat = Vec::new();
    gom_ham(goc, &mut ham_dai_nhat);
    ham_dai_nhat.sort_by_key(|h| std::cmp::Reverse(h.2));
    println!("DO so_tep_rs={} ; 3 hàm dài nhất: {:?}", ham_dai_nhat.iter().filter(|h| h.2 == 0).count(), &ham_dai_nhat[..3]);
}

/// Gom `(tệp, tên, số dòng, dòng đầu)` mọi hàm (để đối chiếu tay); mỗi tệp thêm một dòng số dòng 0 để đếm tệp.
/// 2026-12-14 (theo lời người dùng, "chỉ quét code dự án"): cùng luật với `duyet` trong `src/co_file.rs` —
/// thư mục crate (có `Cargo.toml`) chỉ vào `src|tests|examples|benches`, nên không còn duyệt venv Python
/// (`xuong-dong-nhap/cong_cu`, ~27 nghìn tệp). Tập `.rs` xử lý không đổi (2061 tệp, sha256 danh sách đã đối chiếu).
fn gom_ham(dir: &Path, ra: &mut Vec<(String, String, usize, usize)>) {
    let la_crate = dir.join("Cargo.toml").is_file();
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let (p, ten) = (e.path(), e.file_name().to_string_lossy().into_owned());
        let vao = !la_crate || matches!(ten.as_str(), "src" | "tests" | "examples" | "benches");
        if p.is_dir() && vao && !ten.starts_with('.') && !ten.starts_with("target") {
            gom_ham(&p, ra);
        } else if ten.ends_with(".rs") {
            let nd = String::from_utf8_lossy(&std::fs::read(&p).unwrap()).into_owned();
            ra.push((p.display().to_string(), String::new(), 0, 0));
            ra.extend(ham_dai(&nd).into_iter().map(|(t, a, n)| (p.display().to_string(), t, n, a)));
        }
    }
}
