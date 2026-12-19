//! Lệnh `kiem-vrm <tep> [--json]` (khung XUAT-4.1; XUAT-4.6 hoàn thiện).
//! Mã thoát: 0 = không có lỗi mức `Loi`; 1 = có lỗi (kể cả vỏ GLB hỏng); 2 = sai cú pháp / không đọc được tệp.

use crate::kieu::{kiem, so_loi, LoiVrm, Muc, TaiLieu};
use serde_json::json;

const CACH_DUNG: &str = "cách dùng: kiem-vrm <tep.vrm> [--json]  (chỉ kiểm tệp .vrm; GLB thường báo META_THIEU_VRM)\n\
  in mỗi lỗi một dòng `LOI|CANH_BAO <MÃ> <đường dẫn JSON pointer> — <mô tả>` (hoặc JSON với --json)\n\
  mã thoát: 0 = không có lỗi mức Loi; 1 = có lỗi (kể cả vỏ GLB hỏng); 2 = sai cú pháp / không đọc được tệp";

/// Kiểm byte một tệp: lỗi vỏ GLB thành một `LoiVrm` duy nhất, còn lại chạy đủ 5 nhóm.
pub fn kiem_byte(byte: &[u8]) -> Vec<LoiVrm> {
    match TaiLieu::tu_byte(byte) {
        Ok(tl) => kiem(&tl),
        Err(e) => vec![e],
    }
}

/// Báo cáo dạng JSON: {"tep", "so_loi", "so_canh_bao", "loi": [{ma, muc, duong_dan, mo_ta}]}.
pub fn bao_cao_json(tep: &str, ds: &[LoiVrm]) -> serde_json::Value {
    let loi: Vec<_> = ds.iter().map(|l| json!({
        "ma": l.ma.ma(),
        "muc": if l.muc == Muc::Loi { "loi" } else { "canh_bao" },
        "duong_dan": l.duong_dan,
        "mo_ta": l.mo_ta,
    })).collect();
    json!({ "tep": tep, "so_loi": so_loi(ds), "so_canh_bao": ds.len() - so_loi(ds), "loi": loi })
}

/// Báo cáo dạng chữ, mỗi lỗi một dòng.
pub fn bao_cao_chu(tep: &str, ds: &[LoiVrm]) -> String {
    let mut s = String::new();
    for l in ds {
        let muc = if l.muc == Muc::Loi { "LOI" } else { "CANH_BAO" };
        s += &format!("{muc} {} {} — {}\n", l.ma.ma(), l.duong_dan, l.mo_ta);
    }
    s += &format!("{tep}: {} lỗi, {} cảnh báo\n", so_loi(ds), ds.len() - so_loi(ds));
    s
}

/// Chạy lệnh với `args` (không gồm tên chương trình), in ra stdout/stderr, trả mã thoát.
pub fn chay(args: &[String]) -> i32 {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{CACH_DUNG}");
        return 0;
    }
    let co_json = args.iter().any(|a| a == "--json");
    let tep: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    if tep.len() != 1 || args.iter().any(|a| a.starts_with("--") && a != "--json") {
        eprintln!("{CACH_DUNG}");
        return 2;
    }
    let byte = match std::fs::read(tep[0]) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("không đọc được {}: {e}", tep[0]);
            return 2;
        }
    };
    let ds = kiem_byte(&byte);
    if co_json {
        println!("{}", bao_cao_json(tep[0], &ds));
    } else {
        print!("{}", bao_cao_chu(tep[0], &ds));
    }
    if so_loi(&ds) == 0 { 0 } else { 1 }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn mau_dung_ma_thoat_0_va_json_parse_duoc() {
        let tep = std::env::temp_dir().join("xuong_kiem_vrm_mau_dung.vrm");
        std::fs::write(&tep, crate::gia::mau_dung()).unwrap();
        let p = tep.to_string_lossy().to_string();
        assert_eq!(chay(&[p.clone(), "--json".into()]), 0);
        let ds = kiem_byte(&crate::gia::mau_dung());
        let v: serde_json::Value = serde_json::from_str(&bao_cao_json(&p, &ds).to_string()).unwrap();
        assert_eq!(v["so_loi"], 0);
    }

    #[test]
    fn sai_cu_phap_va_vo_hong() {
        assert_eq!(chay(&[]), 2);
        assert_eq!(chay(&["a".into(), "--la".into()]), 2);
        assert_eq!(chay(&["khong_co_tep_nay.vrm".into()]), 2);
        assert_eq!(so_loi(&kiem_byte(b"rac")), 1);
    }
}
