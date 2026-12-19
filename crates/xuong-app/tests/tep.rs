//! Test GD-4.1: lưu/mở `.xuong.json`. Mọi tệp ghi vào thư mục tạm riêng của từng test trong thư mục tạm hệ thống;
//! test dọn thư mục của chính nó khi xong.
use std::fs;
use std::path::{Path, PathBuf};
use xuong_app::kieu::*;
use xuong_app::tep::{self, TepDuAn};

/// Thư mục tạm riêng cho một test; tự xoá khi ra khỏi phạm vi.
struct ThuMuc(PathBuf);

impl ThuMuc {
    fn moi(ten: &str) -> ThuMuc {
        let d = std::env::temp_dir().join(format!("xuong_app_tep_{ten}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        ThuMuc(d)
    }
    fn tep(&self, ten: &str) -> PathBuf {
        self.0.join(ten)
    }
}

impl Drop for ThuMuc {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Dự án đủ mọi ô, có số khó (dưới chuẩn, -0, f32::MAX, Unicode).
fn du_an_day() -> DuAn {
    let mut d = DuAn::default();
    d.than.insert("Chiều cao".into(), 0.123_456_79);
    d.than.insert("vai".into(), -0.0);
    d.than.insert("nhỏ".into(), f32::MIN_POSITIVE / 3.0);
    d.mat.insert("jawOpen".into(), f32::MAX);
    d.toc = Some("tóc_dài".into());
    d.do_mac.extend(["áo".to_string(), "váy".to_string()]);
    d.clip = Some("đi bộ".into());
    d.giay = 1.0 / 3.0;
    d.xoay_tay.insert("head".into(), Quat::from_rotation_y(0.3) * Quat::from_rotation_x(-1.1));
    d.nut_gat_tay.insert("eyeBlink_L".into(), 0.7);
    d.may_quay = Some([0.1, 1.5, -0.2, 0.7, -0.3, 2.5]);
    d
}

fn so_bit(a: &DuAn, b: &DuAn) {
    assert_eq!(a, b);
    // `==` coi -0.0 == 0.0: so thêm từng bit của thanh thân
    let bit = |d: &DuAn| d.than.values().map(|v| v.to_bits()).collect::<Vec<_>>();
    assert_eq!(bit(a), bit(b));
}

#[test]
fn luu_mo_khu_hoi() {
    let tm = ThuMuc::moi("khu_hoi");
    let p = tm.tep("a.xuong.json");
    for d in [DuAn::default(), du_an_day()] {
        tep::luu(&d, &p).unwrap();
        so_bit(&tep::mo(&p).unwrap(), &d);
        so_bit(&tep::tu_json(&tep::sang_json(&d).unwrap()).unwrap(), &d);
    }
    // kèm tên mẫu + băm nguồn
    let t = TepDuAn { du_an: du_an_day(), mau: Some("mẫu_gốc".into()), bam_nguon: Some("ab12".into()) };
    tep::luu_tep(&t, &p).unwrap();
    assert_eq!(tep::mo_tep(&p).unwrap(), t);
    // chỉ tham số: không có lưới/đỉnh trong tệp; mau/bam_nguon vắng = null
    let chu = fs::read_to_string(&p).unwrap();
    assert!(chu.contains("\"bam_nguon\"") && !chu.contains("vi_tri"));
    let mut v: serde_json::Value = serde_json::from_str(&chu).unwrap();
    v.as_object_mut().unwrap().remove("mau");
    assert_eq!(tep::tu_json(&v.to_string()).unwrap(), du_an_day());
    // chỉ còn đúng tệp đích (không sót tệp tạm)
    assert_eq!(fs::read_dir(&tm.0).unwrap().count(), 1);
}

/// Mở `p` vào dự án đang có; phải lỗi `DinhDang` có `chua` trong lời, dự án giữ nguyên.
fn mo_hong(p: &Path, chu: &str, chua: &str) {
    fs::write(p, chu).unwrap();
    let mut dang = du_an_day();
    let e = tep::mo_vao(&mut dang, p).unwrap_err();
    assert!(matches!(e, LoiApp::DinhDang(_)), "{chu:?} → {e:?}");
    let loi = e.to_string();
    assert!(loi.contains(chua), "lỗi {loi:?} phải nêu {chua:?}");
    assert_eq!(dang, du_an_day(), "lỗi thì giữ dự án cũ");
}

#[test]
fn tep_hong_thieu_khoa_loi_ro() {
    let tm = ThuMuc::moi("hong");
    let p = tm.tep("h.xuong.json");
    let tot = tep::sang_json(&du_an_day()).unwrap();
    mo_hong(&p, "", "JSON hỏng");
    mo_hong(&p, &tot[..tot.len() / 2], "JSON hỏng");
    mo_hong(&p, "[1, 2]", "đối tượng");
    let mut v: serde_json::Value = serde_json::from_str(&tot).unwrap();
    v.as_object_mut().unwrap().remove("than");
    mo_hong(&p, &v.to_string(), "than");
    let mut v2: serde_json::Value = serde_json::from_str(&tot).unwrap();
    v2["giay"] = serde_json::json!("một");
    mo_hong(&p, &v2.to_string(), "sai kiểu");
    v2["giay"] = serde_json::json!(1e39);
    mo_hong(&p, &v2.to_string(), "không hữu hạn");
    v2["giay"] = serde_json::json!(0.5);
    v2["phien_ban"] = serde_json::json!(PHIEN_BAN_DU_AN + 1);
    mo_hong(&p, &v2.to_string(), "phiên bản");
    // tệp không tồn tại → lỗi tệp
    let mut dang = du_an_day();
    let e = tep::mo_vao(&mut dang, &tm.tep("khong_co.xuong.json")).unwrap_err();
    assert!(matches!(e, LoiApp::Tep { .. }), "{e:?}");
    assert_eq!(dang, du_an_day());
}

#[test]
fn tat_ngang_khi_ghi_khong_hong_tep_cu() {
    let tm = ThuMuc::moi("tat_ngang");
    let p = tm.tep("c.xuong.json");
    let cu = du_an_day();
    tep::luu(&cu, &p).unwrap();
    // mô phỏng tắt ngang: tiến trình chết sau khi ghi DỞ tệp tạm, trước khi đổi tên
    let tam = tep::duong_tam(&p);
    let chu = tep::sang_json(&DuAn::default()).unwrap();
    fs::write(&tam, &chu[..chu.len() / 3]).unwrap();
    assert_eq!(tep::mo(&p).unwrap(), cu, "tệp cũ còn nguyên");
    // lần lưu sau vẫn được, tệp tạm dở không ảnh hưởng
    let moi = DuAn { giay: 2.0, ..DuAn::default() };
    tep::luu(&moi, &p).unwrap();
    assert_eq!(tep::mo(&p).unwrap(), moi);
    // ghi lỗi (thư mục đích không có) → LoiApp::Tep, không để lại tệp tạm, tệp cũ không đổi
    let sai = tm.tep("khong_co_thu_muc").join("d.xuong.json");
    assert!(matches!(tep::luu(&moi, &sai), Err(LoiApp::Tep { .. })));
    assert_eq!(fs::read_dir(&tm.0).unwrap().count(), 2, "chỉ còn tệp đích + tệp tạm dở do test tạo");
    assert_eq!(tep::mo(&p).unwrap(), moi);
}
