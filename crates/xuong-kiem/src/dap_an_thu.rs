//! Test KIEM-1.4: dự án giả trong thư mục tạm (npz dựng bằng `xuong_npz::gia`), rồi chạy trên `xuong/vang` thật.

use super::*;
use xuong_npz::kieu::{DuLieu, MangNd};

fn mo_ta(nguon: &[(&str, &str)]) -> MangNd {
    let ds: Vec<String> = nguon
        .iter()
        .map(|(d, b)| format!("{{\"duong_dan\":\"{d}\",\"kich_thuoc\":1,\"bam\":\"sha256={b} md5=00\"}}"))
        .collect();
    let j = format!("{{\"lenh\":\"x\",\"tep_nguon\":[{}]}}", ds.join(","));
    MangNd { hinh: vec![], du_lieu: DuLieu::Chuoi(vec![j]) }
}

fn ghi_ca(dir: &Path, mien: &str, ca: &str, nguon: &[(&str, &str)]) {
    std::fs::create_dir_all(dir.join("xuong/vang").join(mien)).unwrap();
    let so = MangNd { hinh: vec![2], du_lieu: DuLieu::F64(vec![1.0, 2.0]) };
    let b = xuong_npz::gia::npz_bytes(&[("_mo_ta", mo_ta(nguon)), ("vao.x", so)], true);
    std::fs::write(dir.join("xuong/vang").join(mien).join(format!("{ca}.npz")), b).unwrap();
}

#[test]
fn sua_mot_byte_chi_bao_dung_ca_bi_anh_huong() {
    // Thư mục riêng mỗi lần chạy (không xoá gì).
    let dau = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("xuong_kiem_vang_cu_gia_{}_{dau}", std::process::id()));
    std::fs::create_dir_all(dir.join("py")).unwrap();
    let (a, b) = (dir.join("py/a.py"), dir.join("py/b.py"));
    std::fs::write(&a, b"print('a')\n").unwrap();
    std::fs::write(&b, b"print('b')\n").unwrap();
    let (ha, hb) = (sha256::bam_tep(&a).unwrap(), sha256::bam_tep(&b).unwrap());
    ghi_ca(&dir, "da", "ca1", &[("py/a.py", &ha), ("py/b.py", &hb)]);
    ghi_ca(&dir, "da", "ca2", &[("py/b.py", &hb)]);
    ghi_ca(&dir, "dong", "ca3", &[("py/a.py", &ha)]);
    let goc = dir.join("xuong");
    let (ds, tk) = quet(&goc).unwrap();
    assert!(ds.is_empty(), "không đổi → 0 ca: {ds:?}");
    assert_eq!((tk.so_ca, tk.so_tep_bam, tk.so_khong_mo_ta), (3, 2, 0));
    assert!(in_ca_cu(&ds).ends_with("0 ca cũ\n"));
    // Sửa 1 byte a.py → ca1 và ca3 bị ảnh hưởng, ca2 thì không.
    std::fs::write(&a, b"print('A')\n").unwrap();
    let ds = vang_cu(&goc).unwrap();
    let mut ten: Vec<String> = ds.iter().map(|c| format!("{}/{}", c.mien, c.ca)).collect();
    ten.sort();
    assert_eq!(ten, ["da/ca1", "dong/ca3"]);
    assert!(ds.iter().all(|c| c.tep_nguon == "py/a.py" && c.bam_moi.is_some() && c.bam_cu == ha));
    let chu = in_ca_cu(&ds);
    assert!(chu.contains("da/ca1  py/a.py  (đổi)") && chu.ends_with("2 ca cũ\n"));
    // Ca4 trỏ file nguồn không còn → dòng "mất".
    ghi_ca(&dir, "da", "ca4", &[("py/mat.py", &hb)]);
    let ds = vang_cu(&goc).unwrap();
    assert!(ds.iter().any(|c| c.ca == "ca4" && c.bam_moi.is_none()));
    assert!(in_ca_cu(&ds).contains("da/ca4  py/mat.py  (mất)") && in_ca_cu(&ds).ends_with("3 ca cũ\n"));
}

#[test]
fn bam_cu_dinh_dang_va_kieu_khac() {
    let h = "a".repeat(64);
    assert_eq!(sha_trong(&format!("sha256={h} md5=00")), Some(h.clone()));
    assert_eq!(sha_trong(&h), Some(h.clone()));
    assert_eq!(sha_trong("md5=abc"), None);
    assert!(matches!(bam_tep(Path::new("x"), "md5"), Err(LoiKiem::ThamSo(_))));
    assert!(matches!(vang_cu(Path::new("khong_co")), Ok(v) if v.is_empty()));
}

/// Quét `xuong/vang` thật (chỉ đọc): không panic, in số ca cũ + thời gian. Không khẳng định số ca cũ
/// (nguồn Python có thể đã sửa sau khi sinh golden).
#[test]
fn quet_vang_that_chi_doc() {
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let t = std::time::Instant::now();
    let (ds, tk) = quet(&goc).unwrap();
    let giay = t.elapsed().as_secs_f64();
    let ca: std::collections::BTreeSet<_> = ds.iter().map(|c| (&c.mien, &c.ca)).collect();
    println!("DO vang_so_ca={}", tk.so_ca);
    println!("DO vang_so_ca_cu={}", ca.len());
    println!("DO vang_so_tep_bam={}", tk.so_tep_bam);
    println!("DO vang_quet_giay={giay:.3}");
    assert!(tk.so_ca == 0 || tk.so_ca > tk.so_khong_mo_ta, "mọi ca đều không có _mo_ta?");
}
