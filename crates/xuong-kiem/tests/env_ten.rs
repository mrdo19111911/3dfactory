//! KIEM-1.9 mở rộng (đề nghị 1–2 của LÕI): ô `env` (có `{goc}`) và ô `ten` (khoá duy nhất (id, ten)).
//! Cộng test đọc 5 file cổng THẬT trong `xuong/kiem/cong/` (chỉ đọc, không chạy cổng nào của họ).

use std::path::Path;

use xuong_kiem::kieu::{KetQuaCong, LocCong, LoiKiem, TrangThai};
use xuong_kiem::{bang, cong, doc_toml};

fn goc_xuong() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn doc_env_va_ten_file_cu_van_doc_duoc() {
    let t = doc_toml::tep_cong(
        "[[cong]]\nid = \"A-1\"\nten = \"test\"\nlenh = [\"x\"]\ndoc = \"ma_thoat\"\nenv = { Z = \"1\", A = \"{goc}/..\" }\n\
         [[cong]]\nid = \"A-1\"\nten = \"clippy\"\nlenh = [\"y\"]\ndoc = \"ma_thoat\"\n\
         [[cong]]\nid = \"B-1\"\nlenh = [\"z\"]\ndoc = \"ma_thoat\"\n",
        "m",
    )
    .unwrap();
    assert_eq!(t.cong.len(), 3);
    assert_eq!(t.cong[0].env, [("A".to_string(), "{goc}/..".to_string()), ("Z".to_string(), "1".to_string())]);
    assert_eq!((t.cong[0].ten.as_str(), t.cong[1].ten.as_str(), t.cong[2].ten.as_str()), ("test", "clippy", ""));
    assert!(t.cong[2].env.is_empty());
}

#[test]
fn trung_id_ten_van_loi_khac_ten_thi_duoc() {
    let mot = |id: &str, ten: &str| format!("[[cong]]\nid = \"{id}\"\nten = \"{ten}\"\nlenh = [\"x\"]\ndoc = \"ma_thoat\"\n");
    let loi = |s: String| matches!(doc_toml::tep_cong(&s, "m"), Err(LoiKiem::DinhDang { .. }));
    assert!(loi(mot("A", "t") + &mot("A", "t")));
    assert!(loi(mot("A", "") + &mot("A", ""))); // cùng không tên = trùng
    assert!(!loi(mot("A", "t") + &mot("A", "u")));
    assert!(!loi(mot("A", "") + &mot("A", "u")));
    assert!(!loi(mot("A", "t") + &mot("B", "t")));
    // env sai kiểu (giá trị số) vẫn là lỗi định dạng.
    assert!(loi("[[cong]]\nid = \"A\"\nlenh = [\"x\"]\ndoc = \"ma_thoat\"\nenv = { K = 1 }\n".to_string()));
}

#[test]
fn env_ap_vao_lenh_va_thay_goc() {
    let toml = r#"
[[cong]]
id = "E-1"
ten = "so"
lenh = ["cmd", "/C", "echo DO v=%XK_SO%"]
doc = "DO v"
toi_thieu = 7.0
toi_da = 7.0
env = { XK_SO = "7" }
qua_gio_giay = 30

[[cong]]
id = "E-1"
ten = "goc"
lenh = ["cmd", "/C", "if exist %XK_GOC%\\Cargo.toml (exit 0) else (exit 1)"]
doc = "ma_thoat"
env = { XK_GOC = "{goc}" }
qua_gio_giay = 30

[[cong]]
id = "E-1"
ten = "khong_env"
lenh = ["cmd", "/C", "if defined XK_SO (exit 1) else (exit 0)"]
doc = "ma_thoat"
qua_gio_giay = 30
"#;
    let tep = doc_toml::tep_cong(toml, "e").unwrap();
    let goc = goc_xuong(); // đường dẫn tương đối kiểu `crate/../..` — `{goc}` phải ra đường dẫn tuyệt đối dùng được
    let loc = LocCong { mien: None, muc: Some("E-1".into()) };
    let kq = cong::chay_tat_ca(&[tep], &loc, &goc);
    assert_eq!(kq.len(), 3, "--muc E-1 phải chạy mọi cổng của id");
    for k in &kq {
        assert_eq!(k.trang_thai, TrangThai::Dat, "{} [{}]: {}", k.id, k.ten, k.ghi_chu);
    }
    assert_eq!(kq[0].do_duoc, Some(7.0));
    let b = bang::in_bang(&kq);
    assert!(b.contains("E-1 [so]") && b.contains("E-1 [goc]"), "{b}");
    let j: Vec<KetQuaCong> = serde_json::from_str::<serde_json::Value>(&bang::json(&kq))
        .map(|v| v.as_array().unwrap().iter().map(|x| x["ten"].as_str().unwrap().to_string()).map(|t| KetQuaCong { id: String::new(), ten: t, mien: String::new(), trang_thai: TrangThai::Dat, do_duoc: None, nguong: String::new(), giay: 0.0, ghi_chu: String::new(), ma_thoat: None, stderr_cuoi: String::new(), stdout_cuoi: String::new(), tang: Default::default() }).collect())
        .unwrap();
    assert_eq!(j.iter().map(|k| k.ten.as_str()).collect::<Vec<_>>(), ["so", "goc", "khong_env"]);
}

#[test]
fn env_goc_khong_thay_duoc_khi_goc_sai_thi_cong_truot() {
    // Đối chứng: `{goc}` trỏ nhầm thư mục không có Cargo.toml → cổng trượt (xác nhận cổng "goc" ở trên đo thật).
    let toml = "[[cong]]\nid = \"E-2\"\nlenh = [\"cmd\", \"/C\", \"if exist %XK_GOC%\\\\Cargo.toml (exit 0) else (exit 1)\"]\ndoc = \"ma_thoat\"\nenv = { XK_GOC = \"{goc}\" }\n";
    let tep = doc_toml::tep_cong(toml, "e").unwrap();
    let kq = cong::chay_tat_ca(&[tep], &LocCong::default(), &goc_xuong().join("crates"));
    assert_eq!(kq[0].trang_thai, TrangThai::Truot, "{}", kq[0].ghi_chu);
}

#[test]
fn doc_duoc_ca_5_file_cong_that() {
    let thu_muc = goc_xuong().join("kiem").join("cong");
    let so_tep = std::fs::read_dir(&thu_muc)
        .unwrap()
        .filter_map(|m| m.ok().map(|m| m.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "toml") && !p.file_name().unwrap().to_string_lossy().starts_with('_'))
        .count();
    let tep = cong::doc_thu_muc(&thu_muc).expect("mọi file cổng thật phải đọc được");
    assert_eq!(tep.len(), so_tep);
    assert!(so_tep >= 5, "kỳ vọng ≥ 5 file cổng thật, có {so_tep}");
    let so_cong: usize = tep.iter().map(|t| t.cong.len()).sum();
    println!("DO so_tep_cong={so_tep}");
    println!("DO so_cong={so_cong}");
    assert!(so_cong > 0);
}
