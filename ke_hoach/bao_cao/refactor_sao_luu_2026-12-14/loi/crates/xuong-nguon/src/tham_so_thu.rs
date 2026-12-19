//! Test NGUON-2.3: đọc 9 file `newcharmorph/du_lieu/tham_so_*.json` (số đếm trùng Python), khứ hồi bằng tuyệt
//! đối, không ghi đè, lỗi dinh_dang/phien_ban/bộ ba, dạng chữ indent 1 như `json.dump(indent=1)`.

use super::*;
use std::path::PathBuf;

fn goc_du_an() -> PathBuf {
    std::env::var_os("SP4_GOC").map(PathBuf::from).unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.."))
}

/// (file, số gia_tri, số tu_the, ti_le) — in từ `nap_tham_so` Python.
const CA: [(&str, usize, usize, f64); 9] = [
    ("tham_so_makima.json", 385, 0, 0.9712272873312086),
    ("tham_so_makima_E_khop_mat_v3.json", 709, 54, 0.9712272873312086),
    ("tham_so_makima_chu_T.json", 385, 54, 0.9712272873312086),
    ("tham_so_nv_giap_tim_canh.json", 385, 0, 0.9047205687299026),
    ("tham_so_nv_giap_tim_canh_E_khop_mat.json", 709, 54, 0.9047205687299026),
    ("tham_so_nv_giap_tim_canh_E_khop_mat_v3.json", 709, 54, 0.9047205687299026),
    ("tham_so_nv_giap_tim_canh_chu_T.json", 385, 54, 0.9047205687299026),
    ("tham_so_nv_giap_tim_canh_mat_mem.json", 198, 54, 0.9047205687299026),
    ("tham_so_nv_giap_tim_canh_mat_mem_2.json", 208, 54, 0.9047205687299026),
];

#[test]
fn doc_9_file_va_khu_hoi() {
    let thu_muc = goc_du_an().join("newcharmorph/du_lieu");
    for (ten, n, nt, ti_le) in CA {
        let p = thu_muc.join(ten);
        if !p.is_file() {
            assert!(!xuong_vang::nap::bat_buoc_tu_moi_truong(), "thiếu {}", p.display());
            println!("BỎ QUA: thiếu {}", p.display());
            continue;
        }
        let ts = nap(&p).unwrap();
        assert_eq!((ts.gia_tri.len(), ts.meta.len(), ts.kieu.as_str(), ts.tu_the.len()), (n, 0, "", nt), "{ten}");
        assert_eq!(ts.ti_le, ti_le, "{ten}");
        let lai = tu_json(&sang_json(&ts).unwrap(), "khứ hồi").unwrap();
        assert_eq!(lai, ts, "{ten}: khứ hồi phải bằng tuyệt đối");
        println!("{ten}: {n} thanh, {nt} xương tu_the — khứ hồi bằng tuyệt đối");
    }
}

#[test]
fn ghi_khong_ghi_de() {
    // Tên kèm pid + tên test: nhiều tiến trình cargo test chạy cùng lúc không đua nhau; tự dọn ở cuối.
    let p = std::env::temp_dir().join(format!("xuong_nguon_tham_so_thu_ghi_khong_ghi_de_{}.json", std::process::id()));
    let mut ts = ThamSo::default();
    ts.gia_tri.insert("Ngực to".into(), 0.1 + 0.2);
    ts.meta.insert("tuoi".into(), -1e-300);
    ts.tu_the.insert("upper_arm.L".into(), [0.0, std::f64::consts::FRAC_PI_4, -1e16]);
    ts.tinh_tien = [1.0 / 3.0, -0.0, 5e-324];
    ts.ti_le = 0.97;
    ghi(&p, &ts, true).unwrap();
    assert!(matches!(ghi(&p, &ts, false), Err(LoiNguon::DaCo(_))));
    assert_eq!(nap(&p).unwrap(), ts);
    assert!(std::fs::read_to_string(&p).unwrap().contains("\"Ngực to\""), "utf-8 thật, không \\u");
    std::fs::remove_file(&p).unwrap();
    ts.ti_le = f64::NAN;
    assert!(matches!(sang_json(&ts), Err(LoiNguon::KhongHoTro(_))));
}

/// So từng số với Python (`json` + `float()`), golden `vang/nguon/tham_so.npz`: lệch 0 (cùng bit f64).
#[test]
fn vang_gia_tri_python() {
    let Some(v) = xuong_vang::nap::nap("nguon", "tham_so").unwrap() else { return };
    let (tep, ca) = (v.chuoi("vao.tep").unwrap(), v.chuoi("vao.ca").unwrap());
    let (mut so_so, mut lech) = (0usize, 0usize);
    let mut dem = |a: &[f64], b: &[f64], khoa: &str| {
        assert_eq!(a.len(), b.len(), "{khoa}: số phần tử");
        so_so += a.len();
        lech += a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count();
    };
    for (t, c) in tep.iter().zip(&ca) {
        let ts = nap(&goc_du_an().join(t)).unwrap();
        let k = |x: &str| format!("ra.{c}.{x}");
        let ten_gt: Vec<&String> = ts.gia_tri.keys().collect();
        assert_eq!(ten_gt, v.chuoi(&k("gia_tri_ten")).unwrap().iter().collect::<Vec<_>>(), "{c}: tên thanh");
        dem(&ts.gia_tri.values().copied().collect::<Vec<_>>(), &v.f64(&k("gia_tri")).unwrap(), &k("gia_tri"));
        assert_eq!(ts.meta.keys().collect::<Vec<_>>(), v.chuoi(&k("meta_ten")).unwrap().iter().collect::<Vec<_>>());
        dem(&ts.meta.values().copied().collect::<Vec<_>>(), &v.f64(&k("meta")).unwrap(), &k("meta"));
        assert_eq!(vec![ts.kieu.clone()], v.chuoi(&k("kieu")).unwrap(), "{c}: kieu");
        dem(&[ts.ti_le], &v.f64(&k("ti_le")).unwrap(), &k("ti_le"));
        dem(&ts.tinh_tien, &v.f64(&k("tinh_tien")).unwrap(), &k("tinh_tien"));
        assert_eq!(ts.tu_the.keys().collect::<Vec<_>>(), v.chuoi(&k("tu_the_ten")).unwrap().iter().collect::<Vec<_>>());
        dem(&ts.tu_the.values().flatten().copied().collect::<Vec<_>>(), &v.f64(&k("tu_the")).unwrap(), &k("tu_the"));
        let pb: Vec<f64> = v.i64(&k("phien_ban")).unwrap().iter().map(|&x| x as f64).collect();
        dem(&[PHIEN_BAN as f64], &pb, &k("phien_ban"));
    }
    println!("tham_so vàng: {lech}/{so_so} số lệch Python (so từng bit f64, {} file)", tep.len());
    assert_eq!(lech, 0, "số đọc từ JSON phải trùng bit Python float()");
}

#[test]
fn dang_chu_indent_1() {
    let mut ts = ThamSo::default();
    ts.gia_tri.insert("a".into(), 0.5);
    ts.tu_the.insert("b".into(), [1.0, 0.0, -2.5]);
    let mong = "{\n \"dinh_dang\": \"newcharmorph.tham_so\",\n \"phien_ban\": 1,\n \"gia_tri\": {\n  \"a\": 0.5\n },\n \
                \"meta\": {},\n \"kieu\": \"\",\n \"ti_le\": 1.0,\n \"tinh_tien\": [\n  0.0,\n  0.0,\n  0.0\n ],\n \
                \"tu_the\": {\n  \"b\": [\n   1.0,\n   0.0,\n   -2.5\n  ]\n }\n}";
    assert_eq!(sang_json(&ts).unwrap(), mong);
}

#[test]
fn loi_va_mac_dinh() {
    let rong = tu_json(r#"{"dinh_dang": "newcharmorph.tham_so", "phien_ban": 1.0}"#, "t").unwrap();
    assert_eq!(rong, ThamSo::default());
    assert!(matches!(tu_json("[1]", "t"), Err(LoiNguon::DinhDang { .. })));
    assert!(matches!(tu_json(r#"{"dinh_dang": "x", "phien_ban": 1}"#, "t"), Err(LoiNguon::DinhDang { co, .. }) if co == "x"));
    let pb = tu_json(r#"{"dinh_dang": "newcharmorph.tham_so", "phien_ban": 2}"#, "t");
    assert!(matches!(pb, Err(LoiNguon::PhienBan { co: Some(2), can: 1, .. })));
    let pb = tu_json(r#"{"dinh_dang": "newcharmorph.tham_so"}"#, "t");
    assert!(matches!(pb, Err(LoiNguon::PhienBan { co: None, .. })));
    let hai = r#"{"dinh_dang": "newcharmorph.tham_so", "phien_ban": 1, "tinh_tien": [1, 2]}"#;
    assert!(matches!(tu_json(hai, "t"), Err(LoiNguon::Json(_, m)) if m.contains("cần 3")));
    let tt = r#"{"dinh_dang": "newcharmorph.tham_so", "phien_ban": 1, "tu_the": {"x": [1, 2, 3, 4]}}"#;
    assert!(matches!(tu_json(tt, "t"), Err(LoiNguon::Json(_, m)) if m.contains("tu_the['x']")));
    assert!(matches!(tu_json("{hỏng", "t"), Err(LoiNguon::Json(..))));
}
