//! Test GD-4.2 (nâng phiên bản). App hiện mới có phiên bản 1, nên đường v1 → v2 được thử bằng MẪU THỬ giả định:
//! "phiên bản 1 cũ" dưới đây là định dạng BỊA ra để chứng minh cơ chế (đồ mặc lưu ở khoá `do` dạng mảng có thể
//! trùng, chưa có `nut_gat_tay`), KHÔNG phải định dạng thật của app.
use serde_json::{json, Map, Value};
use xuong_app::kieu::*;
use xuong_app::nang_cap::{nang_cap, nang_cap_theo, BangNangCap, BuocNangCap};
use xuong_app::tep::{self, tep_tu_json_theo};

/// MẪU THỬ: tệp "phiên bản 1 cũ" giả định.
const TEP_V1_MAU: &str = r#"{
  "phien_ban": 1,
  "than": { "Chiều cao": 0.25 },
  "mat": { "jawOpen": 0.5 },
  "toc": "toc_ngan",
  "do": ["ao_so_mi", "quan_jean", "ao_so_mi"],
  "clip": null,
  "giay": 1.5,
  "xoay_tay": { "Cổ": [0.0, 0.0, 0.0, 1.0] },
  "mau": "mau_mac_dinh"
}"#;

/// MẪU THỬ bước v1 → v2: `do` → `do_mac` (bỏ trùng), thêm `nut_gat_tay` rỗng.
fn v1_sang_v2(g: &mut Map<String, Value>) -> Result<(), String> {
    let do_cu = g.remove("do").ok_or("thiếu khoá do")?;
    let mut ds: Vec<Value> = do_cu.as_array().ok_or("do phải là mảng")?.clone();
    ds.sort_by_key(|v| v.to_string());
    ds.dedup();
    g.insert("do_mac".into(), Value::Array(ds));
    g.entry("nut_gat_tay").or_insert_with(|| json!({}));
    Ok(())
}

/// MẪU THỬ bước v2 → v3: nhân `giay` với 2 (đổi đơn vị giả định).
fn v2_sang_v3(g: &mut Map<String, Value>) -> Result<(), String> {
    let gi = g.get("giay").and_then(Value::as_f64).ok_or("giay phải là số")?;
    g.insert("giay".into(), json!(gi * 2.0));
    Ok(())
}

/// MẪU THỬ bước v3 → v4: đánh dấu đã qua (ghi vào `mau`).
fn v3_sang_v4(g: &mut Map<String, Value>) -> Result<(), String> {
    g.insert("mau".into(), json!("da_qua_v4"));
    Ok(())
}

fn hong(_: &mut Map<String, Value>) -> Result<(), String> {
    Err("dữ liệu cũ không hiểu được".into())
}

const BUOC_2: &[BuocNangCap] = &[v1_sang_v2];
const BUOC_4: &[BuocNangCap] = &[v1_sang_v2, v2_sang_v3, v3_sang_v4];

#[test]
fn tep_v1_mau_mo_duoc_o_phien_ban_2() {
    let bang = BangNangCap { dich: 2, buoc: BUOC_2 };
    let t = tep_tu_json_theo(TEP_V1_MAU, &bang).expect("tệp v1 mẫu phải mở được ở v2");
    assert_eq!(t.du_an.phien_ban, 2);
    assert_eq!(t.du_an.do_mac.iter().map(String::as_str).collect::<Vec<_>>(), ["ao_so_mi", "quan_jean"]);
    assert!(t.du_an.nut_gat_tay.is_empty());
    assert_eq!((t.du_an.than["Chiều cao"], t.du_an.mat["jawOpen"], t.du_an.giay), (0.25, 0.5, 1.5));
    assert_eq!(t.du_an.toc.as_deref(), Some("toc_ngan"));
    assert_eq!(t.du_an.xoay_tay["Cổ"], Quat::IDENTITY);
    assert_eq!(t.mau.as_deref(), Some("mau_mac_dinh"));
    // Có BOM (Notepad) cũng mở được; tệp đã ở v2 thì không chạy lại bước v1→v2.
    let bom = format!("\u{feff}{TEP_V1_MAU}");
    assert_eq!(tep_tu_json_theo(&bom, &bang).unwrap(), t);
    let v2 = serde_json::to_string(&t).unwrap();
    assert_eq!(tep_tu_json_theo(&v2, &bang).unwrap(), t);
    // Không nâng (bảng thật v1): tệp mẫu thiếu `do_mac` → lỗi rõ, không panic.
    assert!(tep::tep_tu_json(TEP_V1_MAU).is_err());
}

#[test]
fn chuoi_buoc_chay_dung_thu_tu_tu_phien_ban_cua_tep() {
    let bang = BangNangCap { dich: 4, buoc: BUOC_4 };
    let v: Value = serde_json::from_str(TEP_V1_MAU).unwrap();
    let ra = nang_cap_theo(v.clone(), &bang).unwrap();
    assert_eq!((ra["phien_ban"].clone(), ra["giay"].clone(), ra["mau"].clone()), (json!(4), json!(3.0), json!("da_qua_v4")));
    // tệp đang ở v3: chỉ chạy bước v3→v4 (giay KHÔNG nhân đôi)
    let mut v3 = ra.clone();
    v3["phien_ban"] = json!(3);
    v3["mau"] = json!(null);
    let ra3 = nang_cap_theo(v3, &bang).unwrap();
    assert_eq!((ra3["giay"].clone(), ra3["mau"].clone()), (json!(3.0), json!("da_qua_v4")));
    // tệp đã ở đích: giữ nguyên
    assert_eq!(nang_cap_theo(ra.clone(), &bang).unwrap(), ra);
}

#[test]
fn phien_ban_la_bao_loi_ro() {
    let bang = BangNangCap { dich: 2, buoc: BUOC_2 };
    let voi = |pb: Value| {
        let mut v: Value = serde_json::from_str(TEP_V1_MAU).unwrap();
        v["phien_ban"] = pb;
        nang_cap_theo(v, &bang).unwrap_err().to_string()
    };
    let e = voi(json!(3));
    assert!(e.contains("phiên bản 3") && e.contains("cập nhật app"), "{e}");
    for sai in [json!(0), json!(-1), json!(1.5), json!("1"), json!(null)] {
        assert!(voi(sai.clone()).contains("phien_ban"), "{sai}");
    }
    let mut v: Value = serde_json::from_str(TEP_V1_MAU).unwrap();
    v.as_object_mut().unwrap().remove("phien_ban");
    assert!(nang_cap_theo(v, &bang).unwrap_err().to_string().contains("thiếu khoá phien_ban"));
    assert!(nang_cap_theo(json!([1]), &bang).is_err());
    // bước hỏng: lỗi nêu bước nào
    let e = nang_cap_theo(serde_json::from_str(TEP_V1_MAU).unwrap(), &BangNangCap { dich: 2, buoc: &[hong] });
    let e = e.unwrap_err().to_string();
    assert!(e.contains("1 → 2") && e.contains("không hiểu được"), "{e}");
    // bảng sai số bước
    assert!(nang_cap_theo(json!({"phien_ban": 1}), &BangNangCap { dich: 3, buoc: BUOC_2 }).is_err());
}

#[test]
fn bang_that_cua_app() {
    // Phiên bản hiện tại: nâng = giữ nguyên; tệp mới hơn → lỗi qua đường mở thật.
    let goc = tep::sang_json(&DuAn::default()).unwrap();
    let v: Value = serde_json::from_str(&goc).unwrap();
    assert_eq!(nang_cap(v.clone()).unwrap(), v);
    let mut moi = v;
    moi["phien_ban"] = json!(PHIEN_BAN_DU_AN + 1);
    let e = tep::tu_json(&moi.to_string()).unwrap_err().to_string();
    assert!(e.contains("cập nhật app"), "{e}");
    assert_eq!(BangNangCap::hien_tai().dich, PHIEN_BAN_DU_AN);
}
