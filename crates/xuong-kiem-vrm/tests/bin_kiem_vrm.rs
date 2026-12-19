//! XUAT-4.6: bin `kiem-vrm` — 7 mẫu giả đúng kỳ vọng (mã thoát + danh sách mã lỗi), `--json` parse được,
//! người thật (GLB lớn trong `xuong/vang/xuat`, chỉ đọc) kiểm ≤ 0,5 s. Độc lập bộ ghi: không dùng xuong-vrm.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use xuong_kiem_vrm::chay::kiem_byte;
use xuong_kiem_vrm::gia::mau;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_kiem-vrm"))
}

fn ghi_mau(ten: &str, byte: &[u8]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kiem_vrm_bin_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join(format!("{ten}.vrm"));
    std::fs::write(&p, byte).unwrap();
    p
}

#[test]
fn bay_mau_dung_ky_vong_qua_bin_chu_va_json() {
    let ds = mau();
    assert_eq!(ds.len(), 7);
    for m in &ds {
        let p = ghi_mau(m.ten, &m.byte);
        let can: BTreeSet<&str> = m.ky_vong.iter().map(|k| k.ma()).collect();
        // Dạng chữ.
        let r = bin().arg(&p).output().unwrap();
        let chu = String::from_utf8_lossy(&r.stdout).to_string();
        assert_eq!(r.status.code(), Some(i32::from(!can.is_empty())), "{}: {chu}", m.ten);
        for ma in &can {
            assert!(chu.contains(&format!("LOI {ma} ")), "{}: thiếu mã {ma} trong\n{chu}", m.ten);
        }
        assert!(chu.trim_end().ends_with(&format!("{} lỗi, 0 cảnh báo", can.len())), "{chu}");
        // Dạng JSON: parse được, đúng tập mã, so_loi khớp.
        let r = bin().arg(&p).arg("--json").output().unwrap();
        let v: serde_json::Value = serde_json::from_slice(&r.stdout).unwrap_or_else(|e| panic!("{}: JSON hỏng: {e}", m.ten));
        let co: BTreeSet<&str> = v["loi"].as_array().unwrap().iter().map(|l| l["ma"].as_str().unwrap()).collect();
        assert_eq!(co, can, "{}", m.ten);
        assert_eq!(v["so_loi"].as_u64(), Some(can.len() as u64));
        assert_eq!(r.status.code(), Some(i32::from(!can.is_empty())));
        for l in v["loi"].as_array().unwrap() {
            assert!(l["duong_dan"].is_string() && l["mo_ta"].is_string() && l["muc"] == "loi");
        }
    }
}

#[test]
fn ma_thoat_2_khi_sai_cu_phap_hoac_khong_doc_duoc() {
    for args in [&[][..], &["a", "b"][..], &["a", "--la"][..], &["khong_co_tep_nay.vrm"][..]] {
        assert_eq!(bin().args(args).output().unwrap().status.code(), Some(2), "{args:?}");
    }
    assert_eq!(bin().arg("--help").output().unwrap().status.code(), Some(0));
    // Tệp rác: vỏ GLB hỏng → mã thoát 1 + đúng mã GLTF_MAGIC/GLTF_DO_DAI.
    let p = ghi_mau("rac", b"khong phai glb");
    let r = bin().arg(&p).arg("--json").output().unwrap();
    assert_eq!(r.status.code(), Some(1));
    let v: serde_json::Value = serde_json::from_slice(&r.stdout).unwrap();
    assert_eq!(v["so_loi"], 1);
}

/// Người thật: GLB lớn nhất của Python (3,2–3,3 MB, không phải VRM nên có lỗi META_/HUM_ — chỉ đo thời gian đọc + kiểm).
/// Ngưỡng 0,5 s áp cả bản dev (debug). Chỉ đọc file.
#[test]
fn nguoi_that_thoi_gian() {
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vang/xuat");
    let mut max_giay: f64 = 0.0;
    let mut so_file = 0;
    for ten in ["nguoi_k8.glb", "nguoi_phu.glb"] {
        let p = goc.join(ten);
        if !p.is_file() {
            continue;
        }
        let t = Instant::now();
        let byte = std::fs::read(&p).unwrap();
        let ds = kiem_byte(&byte);
        let giay = t.elapsed().as_secs_f64();
        println!("{ten}: {} byte, {} lỗi, {giay:.3} s", byte.len(), ds.len());
        max_giay = max_giay.max(giay);
        so_file += 1;
    }
    println!("DO kiem_vrm_nguoi_that_giay={max_giay:.3}");
    println!("DO kiem_vrm_so_file_that={so_file}");
    assert!(so_file > 0, "không thấy GLB thật nào trong vang/xuat");
    assert!(max_giay <= 0.5, "người thật {max_giay:.3} s > 0,5 s");
}
