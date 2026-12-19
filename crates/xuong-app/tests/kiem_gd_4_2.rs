//! Kiểm độc lập GD-4.2 (nang_cap.rs, tu_luu.rs): tệp v1 mẫu mở được ở v2; tự lưu đúng 1 tệp/60 s ± 1 s (đồng hồ giả);
//! `tu_luu` CHỈ xoá tệp đúng mẫu tên tự lưu (`tu_luu_<15 số>_<6 số>.xuong.json`). Tệp thử ghi vào kiem/anh_moi/kiem_dot3/ (không xoá).
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::nang_cap::{nang_cap_theo, BangNangCap, BuocNangCap};
use xuong_app::tep::{self, tep_tu_json_theo};
use xuong_app::tu_luu::{tep_tu_luu, TuLuu, CHU_KY};

fn thu_muc(ten: &str) -> PathBuf {
    let g = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot3");
    let d = g.join(format!("app_{ten}_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn du_an(i: u32) -> DuAn {
    let mut d = DuAn::default();
    d.than.insert("Chiều cao".into(), i as f32 * 0.001);
    d
}

// ---------- nâng phiên bản (mẫu v1 RIÊNG của người kiểm) ----------
const V1: &str = r#"{"phien_ban":1,"than":{"Eo":0.1},"mat":{},"toc":null,"do":["a","b"],"clip":"di","giay":0.5,
 "xoay_tay":{},"nut_gat_tay":{"n":0.2},"may_quay":[0,1,2,3,4,5],"mau":"m","bam_nguon":"h"}"#;

fn v1_v2(g: &mut Map<String, Value>) -> Result<(), String> {
    let d = g.remove("do").ok_or("thiếu do")?;
    g.insert("do_mac".into(), d);
    Ok(())
}
fn v2_v3(g: &mut Map<String, Value>) -> Result<(), String> {
    g.insert("giay".into(), json!(g["giay"].as_f64().ok_or("giay")? + 1.0));
    Ok(())
}
fn sai_phien_ban(g: &mut Map<String, Value>) -> Result<(), String> {
    g.insert("phien_ban".into(), json!(99)); // bước cố ý ghi bậy: cơ chế phải ghi đè đúng
    v1_v2(g)
}
const B2: &[BuocNangCap] = &[v1_v2];
const B3: &[BuocNangCap] = &[v1_v2, v2_v3];
const BSAI: &[BuocNangCap] = &[sai_phien_ban];
const BHONG: &[BuocNangCap] = &[hong];
const B_THIEU: &[BuocNangCap] = &[v1_v2];
const B_RONG: &[BuocNangCap] = &[];

fn hong(_: &mut Map<String, Value>) -> Result<(), String> {
    Err("không hiểu".into())
}

#[test]
fn tep_v1_mo_duoc_o_v2_v3_va_ca_xau() {
    let b2 = BangNangCap { dich: 2, buoc: B2 };
    let t = tep_tu_json_theo(V1, &b2).unwrap();
    assert_eq!((t.du_an.phien_ban, t.du_an.giay, t.du_an.clip.as_deref(), t.mau.as_deref(), t.bam_nguon.as_deref()), (2, 0.5, Some("di"), Some("m"), Some("h")));
    assert_eq!(t.du_an.do_mac.len(), 2);
    assert_eq!(t.du_an.may_quay, Some([0.0, 1.0, 2.0, 3.0, 4.0, 5.0]));
    let b3 = BangNangCap { dich: 3, buoc: B3 };
    assert_eq!(tep_tu_json_theo(V1, &b3).unwrap().du_an.giay, 1.5);
    // tệp v2 đã nâng, lưu rồi mở lại bằng bảng v3: chỉ chạy v2→v3
    let v2 = serde_json::to_string(&t).unwrap();
    assert_eq!(tep_tu_json_theo(&v2, &b3).unwrap().du_an.giay, 1.5);
    // bước ghi bậy phien_ban: cơ chế ghi đè lại → vẫn đúng 2
    assert_eq!(tep_tu_json_theo(V1, &BangNangCap { dich: 2, buoc: BSAI }).unwrap().du_an.phien_ban, 2);
    // phiên bản xấu
    for pb in [json!(0), json!(-1), json!(1.5), json!("1"), json!(null), json!(4294967296u64), json!(true), json!([1]), json!(3)] {
        let mut v: Value = serde_json::from_str(V1).unwrap();
        v["phien_ban"] = pb.clone();
        let r = nang_cap_theo(v, &b2);
        assert!(r.is_err(), "phien_ban {pb} phải lỗi");
    }
    let mut v: Value = serde_json::from_str(V1).unwrap();
    v.as_object_mut().unwrap().remove("phien_ban");
    assert!(nang_cap_theo(v, &b2).is_err());
    // bước lỗi: thông báo nêu phiên bản
    let e = tep_tu_json_theo(V1, &BangNangCap { dich: 2, buoc: BHONG }).unwrap_err();
    assert!(format!("{e}").contains("1 → 2") && format!("{e}").contains("không hiểu"), "{e}");
    // bảng hỏng (số bước sai) và dich = 0
    assert!(nang_cap_theo(serde_json::from_str(V1).unwrap(), &BangNangCap { dich: 3, buoc: B_THIEU }).is_err());
    assert!(nang_cap_theo(serde_json::from_str(V1).unwrap(), &BangNangCap { dich: 0, buoc: B_RONG }).is_err());
    // không phải đối tượng
    for s in ["[]", "1", "null", "\"x\"", ""] {
        assert!(tep_tu_json_theo(s, &b2).is_err(), "{s}");
    }
    // tệp thật trên đĩa v1 (bảng thật = v1) khứ hồi
    let d = thu_muc("nang_cap");
    let f = d.join("v1.xuong.json");
    tep::luu(&du_an(7), &f).unwrap();
    assert_eq!(tep::mo(&f).unwrap(), du_an(7));
    println!("[GD-4.2] nâng cấp: v1→v2, v1→v3, 9 phiên bản xấu, bước lỗi, bảng hỏng: đúng");
}

// ---------- tự lưu ----------
struct Ng(u64);
impl Ng {
    fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f64) / (1u64 << 24) as f64
    }
}

#[test]
fn dung_mot_tep_moi_60_giay_buoc_khung_bat_deu() {
    let d = thu_muc("chu_ky_bat_deu");
    let mut tl = TuLuu::moi(d.clone(), CHU_KY);
    tl.giu = 100_000;
    let goc = Instant::now();
    let mut ng = Ng(11);
    let (mut t, mut moc, mut k) = (0.0f64, vec![], 0u32);
    while t < 3600.0 {
        k += 1;
        if let Some(_) = tl.buoc(goc + Duration::from_secs_f64(t), &du_an(k)).unwrap() {
            moc.push(t);
        }
        t += 0.001 + ng.f() * 0.9; // khung 1 ms … 0,9 s
    }
    println!("[GD-4.2] 1 giờ giả, khung 1ms–0,9s: {} tệp (kỳ vọng 60), khoảng nhỏ nhất/lớn nhất {:.3}/{:.3} s", moc.len(), moc.windows(2).map(|w| w[1] - w[0]).fold(1e9, f64::min), moc.windows(2).map(|w| w[1] - w[0]).fold(0.0, f64::max));
    assert_eq!(moc.len(), 59, "bắt đầu tính giờ ở lần gọi đầu → 59 hoặc 60 tệp trong 3600 s");
    for w in moc.windows(2) {
        assert!(w[1] - w[0] >= 60.0 - 1e-6 && w[1] - w[0] <= 61.0, "khoảng {:.3} s", w[1] - w[0]);
    }
    assert_eq!(tep_tu_luu(&d).len(), 59);
    // chưa đủ 59,999 s: không lưu; đúng 60 s: lưu
    let mut a = TuLuu::moi(thu_muc("bien_60"), CHU_KY);
    a.buoc(goc, &du_an(0)).unwrap();
    assert_eq!(a.buoc(goc + Duration::from_millis(59_999), &du_an(1)).unwrap(), None);
    assert!(a.buoc(goc + Duration::from_secs(60), &du_an(1)).unwrap().is_some());
}

#[test]
fn dong_ho_lui_chu_ky_khong_va_loi_ghi() {
    let goc = Instant::now() + Duration::from_secs(1000);
    let mut a = TuLuu::moi(thu_muc("lui"), CHU_KY);
    a.buoc(goc, &du_an(0)).unwrap();
    assert_eq!(a.buoc(goc - Duration::from_secs(500), &du_an(1)).unwrap(), None, "đồng hồ lùi: không lưu, không panic");
    // chu kỳ 0: lưu mỗi khung khi dự án đổi, không panic
    let mut z = TuLuu::moi(thu_muc("zero"), Duration::ZERO);
    z.giu = 1000;
    z.buoc(goc, &du_an(0)).unwrap();
    for i in 1..=20 {
        assert!(z.buoc(goc, &du_an(i)).unwrap().is_some());
    }
    assert_eq!(tep_tu_luu(&z.thu_muc).len(), 20, "20 lần lưu cùng một thời điểm phải ra 20 tệp khác tên");
    // dự án chứa số xấu (NaN): ghi không panic (serde_json ghi null → lỗi hoặc ok), không treo
    let mut x = du_an(0);
    x.giay = f32::NAN;
    let mut n = TuLuu::moi(thu_muc("nan"), CHU_KY);
    n.buoc(goc, &du_an(0)).unwrap();
    let r = n.buoc(goc + Duration::from_secs(61), &x);
    println!("[GD-4.2] tự lưu dự án có giay = NaN → {:?}", r.as_ref().map(|o| o.is_some()).map_err(|e| e.to_string()));
}

/// Tệp KHÔNG do tự lưu tạo (nhưng tên giống) không bao giờ bị xoá.
#[test]
fn khong_bao_gio_xoa_tep_khong_phai_cua_minh() {
    let d = thu_muc("khong_xoa");
    let la = [
        "cua_nguoi_dung.xuong.json", "tu_luu_cua_toi.xuong.json", "tu_luu_.xuong.json", "tu_luu_0.xuong.json",
        "tu_luu_000000000000001_000001.xuong.json.tam1_2", "tu_luu_000000000000001_000001.xuong.json.bak", "tu_luu_123.txt",
        "tu_luu_00000000000000a_000001.xuong.json", "tu_luu_000000000000001_00001.xuong.json", "Tu_Luu_000000000000001_000001.xuong.json",
        "tu_luu_000000000000001_000001_x.xuong.json", "ghi_chu.md",
    ];
    for t in la {
        std::fs::write(d.join(t), "du lieu cua nguoi dung").unwrap();
    }
    std::fs::create_dir_all(d.join("tu_luu_000000000000002_000001.xuong.json.thu_muc")).unwrap();
    let mut tl = TuLuu::moi(d.clone(), Duration::from_secs(1));
    tl.giu = 2;
    let goc = Instant::now();
    tl.buoc(goc, &du_an(0)).unwrap();
    for i in 1..=12 {
        tl.buoc(goc + Duration::from_secs(i), &du_an(i as u32)).unwrap().unwrap();
    }
    let mat: Vec<&str> = la.iter().copied().filter(|t| !d.join(t).exists()).collect();
    println!("[GD-4.2] tệp lạ bị tự lưu xoá: {mat:?}");
    let cua_minh = tep_tu_luu(&d);
    println!("[GD-4.2] tệp tự lưu còn lại: {} (giu = 2)", cua_minh.len());
    assert!(mat.is_empty(), "tự lưu đã xoá tệp không do nó tạo: {mat:?}");
}

/// Mẫu tên đúng (không tính tệp của người dùng): giu = N → còn đúng N tệp mới nhất, xoá đúng tệp cũ nhất.
#[test]
fn giu_20_tep_moi_nhat_xoa_dung_tep_cu() {
    let d = thu_muc("giu20");
    let mut tl = TuLuu::moi(d.clone(), Duration::from_secs(1));
    let goc = Instant::now();
    tl.buoc(goc, &du_an(0)).unwrap();
    let tat: Vec<PathBuf> = (1..=45).map(|i| tl.buoc(goc + Duration::from_secs(i), &du_an(i as u32)).unwrap().unwrap()).collect();
    assert_eq!(tl.giu, 20);
    assert_eq!(tep_tu_luu(&d), tat[25..].to_vec(), "đúng 20 tệp mới nhất");
    for p in &tat[..25] {
        assert!(!p.exists());
    }
}

/// Tệp tự lưu của phiên trước có mốc thời gian TƯƠNG LAI (đồng hồ chỉnh lại): tệp mới (mốc nhỏ hơn) bị coi là "cũ".
#[test]
fn tep_moi_khong_bi_xoa_ngay_khi_co_tep_mốc_tuong_lai() {
    let d = thu_muc("tuong_lai");
    std::fs::write(d.join("tu_luu_999999999999999_000001.xuong.json"), "{}").unwrap();
    let mut tl = TuLuu::moi(d.clone(), Duration::from_secs(1));
    tl.giu = 1;
    let goc = Instant::now();
    tl.buoc(goc, &du_an(0)).unwrap();
    let p = tl.buoc(goc + Duration::from_secs(2), &du_an(1)).unwrap().unwrap();
    println!("[GD-4.2] giu=1 + tệp tương lai: tệp vừa ghi còn tồn tại? {}", p.exists());
    assert!(p.exists(), "tệp tự lưu vừa ghi bị xoá ngay (xếp theo tên, mốc tương lai coi là mới hơn)");
}

/// Hai phiên bản TuLuu cùng thư mục lưu trong cùng một ms: tên có thể trùng → tệp này ghi đè tệp kia.
#[test]
fn hai_phien_cung_thu_muc_khong_ghi_de_nhau() {
    let d = thu_muc("hai_phien");
    let goc = Instant::now();
    let mut mat = 0;
    for r in 0..100 {
        let mut a = TuLuu::moi(d.clone(), Duration::from_secs(1));
        let mut b = TuLuu::moi(d.clone(), Duration::from_secs(1));
        a.giu = 100_000;
        b.giu = 100_000;
        a.buoc(goc, &du_an(0)).unwrap();
        b.buoc(goc, &du_an(0)).unwrap();
        let pa = a.buoc(goc + Duration::from_secs(2), &du_an(1 + r)).unwrap().unwrap();
        let pb = b.buoc(goc + Duration::from_secs(2), &du_an(1000 + r)).unwrap().unwrap();
        if pa == pb {
            mat += 1;
        }
    }
    println!("[GD-4.2] 100 cặp phiên lưu gần như cùng lúc: {mat} cặp trùng tên tệp (ghi đè nhau)");
    assert_eq!(mat, 0, "{mat}/100 cặp trùng tên tệp tự lưu");
}
