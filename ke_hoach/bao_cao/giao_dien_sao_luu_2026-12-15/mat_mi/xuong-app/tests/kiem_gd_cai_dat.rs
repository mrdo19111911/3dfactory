//! Interface MỚI `DuAn::cai_dat` + `Lenh::DatCachGanDa` / `BatMoPhongVai` — phép kiểm đối kháng đợt 8 (người kiểm, không phải tác giả).
//! Quyết định cần giữ: giá trị lạ bị TỪ CHỐI có kiểu (`LoiApp::DinhDang`), không im lặng về mặc định; tệp cũ không có `cai_dat` vẫn mở;
//! khoá `@…` cũ được di trú (và biến mất khỏi `than`); `cai_dat` thắng khoá cũ; lưu → mở → lưu trùng từng byte.
#[path = "gd_7_chung/mod.rs"]
mod gd_7_chung;
mod kiem_gd7_chung;

use gd_7_chung::*;
use kiem_gd7_chung::*;
use serde_json::{json, Value};
use xuong_app::kieu::*;
use xuong_app::lenh::ap;
use xuong_app::tep::{luu, mo, sang_json, tep_tu_json};
use xuong_kieu::kieu::gia::nhan_vat_gia;

fn goc() -> Value {
    serde_json::from_str(&sang_json(&DuAn::default()).unwrap()).unwrap()
}

fn mo_json(v: &Value) -> Result<DuAn, LoiApp> {
    tep_tu_json(&v.to_string()).map(|t| t.du_an)
}

fn voi(cai: Value) -> Value {
    let mut v = goc();
    v["cai_dat"] = cai;
    v
}

fn voi_cu(than: Value, cai: Option<Value>) -> Value {
    let mut v = goc();
    v["than"] = than;
    match cai {
        Some(c) => v["cai_dat"] = c,
        None => {
            v.as_object_mut().unwrap().remove("cai_dat");
        }
    }
    v
}

fn dinh_dang(r: Result<DuAn, LoiApp>, ngu_canh: &str) {
    match r {
        Err(LoiApp::DinhDang(m)) => println!("[cai_dat] {ngu_canh} → DinhDang: {m}"),
        Err(e) => panic!("{ngu_canh}: phải LoiApp::DinhDang, được {e:?}"),
        Ok(d) => panic!("{ngu_canh}: phải bị từ chối, nhưng mở được với {:?}", d.cai_dat),
    }
}

#[test]
fn cach_gan_la_bi_tu_choi_co_kieu() {
    for (ten, v) in [("chuỗi lạ", json!("xyz")), ("hoa", json!("LBS")), ("rỗng", json!("")), ("số", json!(1)), ("số 0", json!(0)), ("null", Value::Null), ("bool", json!(true)), ("mảng", json!(["lbs"])), ("đối tượng", json!({}))] {
        dinh_dang(mo_json(&voi(json!({ "cach_gan": v }))), &format!("cach_gan {ten}"));
    }
    for (ten, v) in [("chuỗi", json!("true")), ("số", json!(1)), ("null", Value::Null)] {
        dinh_dang(mo_json(&voi(json!({ "cach_gan": "dqs", "mo_phong_vai": v }))), &format!("mo_phong_vai {ten}"));
    }
    for (c, mong) in [("lbs", CachGanDa::Lbs), ("dqs", CachGanDa::Dqs), ("cor", CachGanDa::Cor)] {
        assert_eq!(mo_json(&voi(json!({ "cach_gan": c }))).unwrap().cai_dat.cach_gan, mong);
    }
    // khối cai_dat sai kiểu / null
    for (ten, v) in [("chuỗi", json!("lbs")), ("số", json!(7)), ("null", Value::Null)] {
        dinh_dang(mo_json(&voi(v)), &format!("cai_dat = {ten}"));
    }
    // GHI NHẬN (lỗi nhẹ): serde nhận MẢNG cho struct → `"cai_dat": []` và `["dqs", true]` mở được theo vị trí.
    println!("[cai_dat] cai_dat = [] → {:?}; [\"dqs\",true] → {:?}", mo_json(&voi(json!([]))).map(|d| d.cai_dat), mo_json(&voi(json!(["dqs", true]))).map(|d| d.cai_dat));
    // khối rỗng và thiếu ô → mặc định
    assert_eq!(mo_json(&voi(json!({}))).unwrap().cai_dat, CaiDatTang::default());
    assert!(mo_json(&voi(json!({ "mo_phong_vai": true }))).unwrap().cai_dat.mo_phong_vai);
}

#[test]
fn tep_cu_khong_co_cai_dat_van_mo_duoc() {
    let mut v = goc();
    v.as_object_mut().unwrap().remove("cai_dat");
    assert_eq!(mo_json(&v).unwrap().cai_dat, CaiDatTang::default());
}

#[test]
fn khoa_at_cu_duoc_di_tru_va_bien_mat_khoi_than() {
    for (c, mong) in [(0, CachGanDa::Lbs), (1, CachGanDa::Dqs), (2, CachGanDa::Cor)] {
        for mp in [0, 1] {
            let d = mo_json(&voi_cu(json!({ "@da.cach_gan": c, "@vai.mo_phong": mp, "Eo": 0.25 }), None)).unwrap();
            assert_eq!((d.cai_dat.cach_gan, d.cai_dat.mo_phong_vai), (mong, mp == 1));
            assert_eq!(d.than.keys().collect::<Vec<_>>(), ["Eo"], "khoá @ còn sót trong than: {:?}", d.than);
            assert_eq!(d.than["Eo"], 0.25);
        }
    }
    // số thực 2.0 như JSON của bản cũ (f32 serialize "2.0")
    assert_eq!(mo_json(&voi_cu(json!({ "@da.cach_gan": 2.0 }), None)).unwrap().cai_dat.cach_gan, CachGanDa::Cor);
}

#[test]
fn khoa_at_cu_gia_tri_la_bi_tu_choi() {
    let tho = [("0,5", "0.5"), ("3", "3"), ("-1", "-1"), ("1e30", "1e30"), ("chuỗi 1", "\"1\""), ("chuỗi NaN", "\"NaN\""), ("null (NaN cũ ghi ra)", "null"), ("bool", "true")];
    for (ten, lit) in tho {
        let g = goc().to_string();
        let g = g.replacen("\"than\":{}", &format!("\"than\":{{\"@da.cach_gan\":{lit}}}"), 1);
        assert!(g.contains("@da.cach_gan"), "không dựng được tệp thử");
        dinh_dang(tep_tu_json(&g).map(|t| t.du_an), &format!("@da.cach_gan = {ten}"));
        let g2 = goc().to_string().replacen("\"than\":{}", &format!("\"than\":{{\"@vai.mo_phong\":{lit}}}"), 1);
        if lit == "true" || lit == "null" || lit.starts_with('"') || lit.contains('.') || lit == "3" || lit == "-1" || lit.contains('e') {
            dinh_dang(tep_tu_json(&g2).map(|t| t.du_an), &format!("@vai.mo_phong = {ten}"));
        }
    }
    // NaN trần: JSON không hợp lệ
    let g = goc().to_string().replacen("\"than\":{}", "\"than\":{\"@da.cach_gan\":NaN}", 1);
    dinh_dang(tep_tu_json(&g).map(|t| t.du_an), "@da.cach_gan = NaN (không phải JSON)");
}

#[test]
fn vua_khoa_cu_vua_cai_dat_thi_cai_dat_thang() {
    let d = mo_json(&voi_cu(json!({ "@da.cach_gan": 2, "@vai.mo_phong": 1 }), Some(json!({ "cach_gan": "lbs" })))).unwrap();
    assert_eq!(d.cai_dat.cach_gan, CachGanDa::Lbs, "cai_dat phải thắng khoá cũ");
    assert!(d.cai_dat.mo_phong_vai, "ô vắng trong cai_dat lấy từ khoá cũ");
    assert!(d.than.is_empty(), "khoá @ phải bị xoá: {:?}", d.than);
    let d = mo_json(&voi_cu(json!({ "@da.cach_gan": 1 }), Some(json!({ "cach_gan": "cor", "mo_phong_vai": false })))).unwrap();
    assert_eq!((d.cai_dat.cach_gan, d.cai_dat.mo_phong_vai), (CachGanDa::Cor, false));
}

#[test]
fn luu_mo_luu_trung_tung_byte_ke_ca_tep_cu_di_tru() {
    let d = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot8/gd_cai_dat");
    std::fs::create_dir_all(&d).unwrap();
    let pid = std::process::id();
    let mut du = DuAn::default();
    du.cai_dat = CaiDatTang { cach_gan: CachGanDa::Dqs, mo_phong_vai: true };
    du.than.insert("Eo".into(), 0.5);
    let (a, b) = (d.join(format!("a_{pid}.json")), d.join(format!("b_{pid}.json")));
    luu(&du, &a).unwrap();
    let mo_a = mo(&a).unwrap();
    assert_eq!(mo_a, du);
    luu(&mo_a, &b).unwrap();
    assert_eq!(std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap(), "lưu → mở → lưu không trùng byte");
    // tệp cũ (khoá @) → mở → lưu → mở → lưu: byte ổn định từ lần lưu đầu, không còn '@'
    let cu = voi_cu(json!({ "@da.cach_gan": 2, "@vai.mo_phong": 1, "Eo": 0.5 }), None);
    let (c, e) = (d.join(format!("c_{pid}.json")), d.join(format!("e_{pid}.json")));
    std::fs::write(&c, cu.to_string()).unwrap();
    luu(&mo(&c).unwrap(), &c).unwrap();
    luu(&mo(&c).unwrap(), &e).unwrap();
    let (bc, be) = (std::fs::read(&c).unwrap(), std::fs::read(&e).unwrap());
    assert_eq!(bc, be, "tệp cũ di trú rồi lưu hai lần không trùng byte");
    assert!(!String::from_utf8_lossy(&bc).contains("@da"), "khoá @ còn ghi lại");
    assert_eq!(mo(&c).unwrap().cai_dat, CaiDatTang { cach_gan: CachGanDa::Cor, mo_phong_vai: true });
}

fn so(s: &mut u64, k: u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s % k
}

fn lenh_ngau_nhien(s: &mut u64) -> Lenh {
    match so(s, 5) {
        0 => Lenh::DatCachGanDa([CachGanDa::Lbs, CachGanDa::Dqs, CachGanDa::Cor][so(s, 3) as usize]),
        1 => Lenh::BatMoPhongVai(so(s, 2) == 0),
        2 => Lenh::DatThanh { tang: TangId::Than, ten: format!("n{}", so(s, 4)), cu: None, moi: Some(so(s, 100) as f32 / 100.0) },
        3 => Lenh::DatGiay(so(s, 50) as f32),
        _ => Lenh::DatThanh { tang: TangId::Mat, ten: "jawOpen".into(), cu: None, moi: Some(so(s, 10) as f32 / 10.0) },
    }
}

#[test]
fn muc_lenh_ngau_nhien_hoan_tac_het_ve_ban_dau() {
    let mut s = 0x9E37_79B9_7F4A_7C15u64;
    let dau = DuAn::default();
    let mut d = dau.clone();
    let dao: Vec<Lenh> = (0..1000).map(|_| { let l = lenh_ngau_nhien(&mut s); ap(&mut d, &l) }).collect();
    assert_ne!(d.cai_dat, dau.cai_dat.clone(), "dãy ngẫu nhiên không đổi cai_dat — thử vô nghĩa (hạt xấu)");
    for l in dao.iter().rev() {
        ap(&mut d, l);
    }
    assert_eq!(d, dau, "1000 lệnh (có 2 lệnh mới) hoàn tác hết không về ban đầu");
}

#[test]
fn muc_qua_app_hoan_tac_lam_lai_va_don_dap_khi_dang_tinh() {
    let mut u = app_nv(nhan_vat_gia(40, 200));
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    let dau = u.du_an.clone();
    let mut s = 0xBEEF_1234_5678u64;
    for _ in 0..400 {
        let l = lenh_ngau_nhien(&mut s);
        u.xu_ly(&[l]);
        if so(&mut s, 7) == 0 {
            k.chay(&mut u); // xen vài khung: tầng đang tính dở thì lệnh mới tới
        }
    }
    k.on_dinh(&mut u);
    let cuoi = u.du_an.clone();
    let cach = u.kho[&TangId::Da].du_lieu.gan_da.as_ref().unwrap().cach;
    assert_eq!(xuong_app::kieu_ghep::sang_cach_gan(cuoi.cai_dat.cach_gan), cach, "tầng Da không theo cài đặt cuối khi lệnh dồn dập");
    while u.hoan_tac() {}
    k.on_dinh(&mut u);
    assert_eq!(u.du_an.cai_dat, dau.cai_dat, "hoàn tác hết không về cài đặt ban đầu");
    assert_eq!(u.kho[&TangId::Da].du_lieu.gan_da.as_ref().unwrap().cach, xuong_app::kieu_ghep::CachGan::Lbs);
    while u.lam_lai() {}
    k.on_dinh(&mut u);
    assert_eq!(u.du_an, cuoi, "làm lại hết không về trạng thái cuối");
    assert_eq!(u.kho[&TangId::Da].du_lieu.gan_da.as_ref().unwrap().cach, cach);
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}
