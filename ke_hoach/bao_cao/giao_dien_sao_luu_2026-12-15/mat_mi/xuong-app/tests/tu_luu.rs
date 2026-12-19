//! Test GD-4.2 (tự lưu): đồng hồ GIẢ (Instant gốc + bước khung 16 ms), không ngủ thật; ghi vào thư mục tạm hệ
//! thống của riêng test (KHÔNG đụng `~/.xuong`), dọn sau khi xong.
use std::path::PathBuf;
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::tep;
use xuong_app::tu_luu::{tep_tu_luu, TuLuu, CHU_KY};

/// Thư mục tạm riêng của một test; tự dọn (chỉ thư mục do chính test tạo).
struct ThuMuc(PathBuf);
impl ThuMuc {
    fn moi(ten: &str) -> Self {
        let d = std::env::temp_dir().join(format!("xuong_app_tu_luu_{ten}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        ThuMuc(d)
    }
}
impl Drop for ThuMuc {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const KHUNG: Duration = Duration::from_millis(16);

fn du_an(i: u32) -> DuAn {
    let mut d = DuAn::default();
    d.than.insert("Chiều cao".into(), i as f32 * 0.001);
    d
}

#[test]
fn dung_1_tep_moi_60_giay_dong_ho_gia() {
    let tm = ThuMuc::moi("chu_ky");
    let mut tl = TuLuu::moi(tm.0.join("tu_luu"), CHU_KY);
    tl.giu = 1000;
    let goc = Instant::now();
    let mut moc = Vec::new();
    // 10 phút giả, dự án đổi MỖI khung
    let so_khung = 600_000 / 16;
    for k in 0..=so_khung {
        let t = goc + KHUNG * k;
        if let Some(p) = tl.buoc(t, &du_an(k)).unwrap() {
            moc.push((t - goc, p));
        }
    }
    let giay: Vec<f64> = moc.iter().map(|(t, _)| t.as_secs_f64()).collect();
    println!("mốc tự lưu (s): {giay:?}");
    assert_eq!(moc.len(), 10, "10 phút → đúng 10 tệp");
    let mut truoc = 0.0;
    for g in &giay {
        assert!((g - truoc - 60.0).abs() <= 1.0, "khoảng {:.3} s lệch quá 1 s", g - truoc);
        truoc = *g;
    }
    let ds = tep_tu_luu(&tm.0.join("tu_luu"));
    assert_eq!(ds, moc.iter().map(|(_, p)| p.clone()).collect::<Vec<_>>(), "đúng các tệp đã báo, đúng thứ tự");
    // tệp cuối đọc lại được và là dự án lúc lưu
    let k_cuoi = (moc[9].0.as_millis() / 16) as u32;
    assert_eq!(tep::mo(&moc[9].1).unwrap(), du_an(k_cuoi));
    // không để lại tệp tạm
    let tam = std::fs::read_dir(tm.0.join("tu_luu")).unwrap().count();
    assert_eq!(tam, 10);
}

#[test]
fn chi_luu_khi_du_an_doi() {
    let tm = ThuMuc::moi("chi_doi");
    let mut tl = TuLuu::moi(tm.0.clone(), CHU_KY);
    let goc = Instant::now();
    let d0 = du_an(0);
    // 5 phút không đổi: 0 tệp, thư mục cũng chưa được tạo
    for k in 0..=(300_000 / 16) {
        assert_eq!(tl.buoc(goc + KHUNG * k, &d0).unwrap(), None);
    }
    assert!(!tm.0.exists());
    // đổi ở phút thứ 5: lưu ngay khung đó (đã quá chu kỳ)
    let t = goc + Duration::from_secs(300) + KHUNG;
    assert!(tl.buoc(t, &du_an(1)).unwrap().is_some());
    // đổi tiếp nhưng chưa đủ 60 s: chưa lưu; trở về đúng bản đã lưu lúc đủ 60 s: không lưu
    assert_eq!(tl.buoc(t + Duration::from_secs(30), &du_an(2)).unwrap(), None);
    assert_eq!(tl.buoc(t + Duration::from_secs(61), &du_an(1)).unwrap(), None);
    assert!(tl.buoc(t + Duration::from_secs(62), &du_an(3)).unwrap().is_some());
    // dat_da_luu (vừa lưu tay): chưa đổi thì không tự lưu
    tl.dat_da_luu(&du_an(4));
    assert_eq!(tl.buoc(t + Duration::from_secs(200), &du_an(4)).unwrap(), None);
    assert_eq!(tep_tu_luu(&tm.0).len(), 2);
}

#[test]
fn chi_giu_n_tep_moi_nhat_va_loi_ghi_khong_sap() {
    let tm = ThuMuc::moi("giu");
    let mut tl = TuLuu::moi(tm.0.clone(), Duration::from_secs(1));
    tl.giu = 3;
    let goc = Instant::now();
    tl.buoc(goc, &du_an(0)).unwrap();
    // tệp lạ trong thư mục không bị đụng
    std::fs::create_dir_all(&tm.0).unwrap();
    std::fs::write(tm.0.join("cua_nguoi_dung.xuong.json"), "{}").unwrap();
    let mut cuoi = Vec::new();
    for i in 1..=7 {
        cuoi.push(tl.buoc(goc + Duration::from_secs(i), &du_an(i as u32)).unwrap().unwrap());
    }
    assert_eq!(tep_tu_luu(&tm.0), cuoi[4..].to_vec(), "giữ đúng 3 tệp mới nhất");
    assert!(tm.0.join("cua_nguoi_dung.xuong.json").exists());
    // thư mục đích là một TỆP → lỗi rõ, lần sau (chưa đủ chu kỳ) không thử lại mỗi khung
    let chan = tm.0.join("la_tep");
    std::fs::write(&chan, "x").unwrap();
    let mut hong = TuLuu::moi(chan, Duration::from_secs(1));
    hong.buoc(goc, &du_an(0)).unwrap();
    assert!(matches!(hong.buoc(goc + Duration::from_secs(1), &du_an(1)), Err(LoiApp::Tep { .. })));
    assert_eq!(hong.buoc(goc + Duration::from_millis(1500), &du_an(2)).unwrap(), None);
}

#[test]
fn chi_xoa_tep_dung_mau_ten_tu_sinh() {
    let tm = ThuMuc::moi("mau_ten");
    std::fs::create_dir_all(&tm.0).unwrap();
    // Tên gần giống mẫu nhưng KHÔNG do tự lưu sinh (sai số chữ số, chữ cái, đuôi thừa, hoa/thường...).
    let la = [
        "tu_luu_.xuong.json", "tu_luu_0.xuong.json", "tu_luu_x.xuong.json", "tu_luu_cua_toi.xuong.json",
        "tu_luu_00000000000000a_000001.xuong.json", "tu_luu_000000000000001_00001.xuong.json",
        "tu_luu_0000000000000001_000001.xuong.json", "tu_luu_000000000000001_0000001.xuong.json",
        "tu_luu_000000000000001_000001_x.xuong.json", "tu_luu_+00000000000001_000001.xuong.json",
        "Tu_Luu_000000000000001_000001.xuong.json", "tu_luu_000000000000001_000001.xuong.json.bak",
    ];
    for t in la {
        std::fs::write(tm.0.join(t), "cua nguoi dung").unwrap();
    }
    // Thư mục mang đúng mẫu tên: không phải tệp thường → không đụng.
    let thu_muc_gia = tm.0.join("tu_luu_000000000000001_000002.xuong.json");
    std::fs::create_dir_all(&thu_muc_gia).unwrap();
    // Tệp tự lưu cũ đúng mẫu (của phiên trước) → được phép xoá.
    // (số thứ tự 000003: Windows không phân biệt hoa/thường, tránh trùng tệp "Tu_Luu_..._000001" ở trên)
    let cu = tm.0.join("tu_luu_000000000000001_000003.xuong.json");
    std::fs::write(&cu, "{}").unwrap();
    assert_eq!(tep_tu_luu(&tm.0), vec![cu.clone()]);
    let mut tl = TuLuu::moi(tm.0.clone(), Duration::from_secs(1));
    tl.giu = 2;
    let goc = Instant::now();
    tl.buoc(goc, &du_an(0)).unwrap();
    let ghi: Vec<PathBuf> = (1..=6).map(|i| tl.buoc(goc + Duration::from_secs(i), &du_an(i as u32)).unwrap().unwrap()).collect();
    let mat: Vec<&str> = la.iter().copied().filter(|t| !tm.0.join(t).exists()).collect();
    assert!(mat.is_empty(), "xoá nhầm tệp không do tự lưu tạo: {mat:?}");
    assert!(thu_muc_gia.is_dir());
    assert!(!cu.exists(), "tệp tự lưu cũ đúng mẫu vẫn bị dọn");
    assert_eq!(tep_tu_luu(&tm.0), ghi[4..].to_vec(), "giữ đúng 2 tệp mới nhất");
}

#[test]
fn tep_vua_ghi_khong_bi_xoa_khi_co_tep_moc_tuong_lai() {
    let tm = ThuMuc::moi("tuong_lai");
    std::fs::create_dir_all(&tm.0).unwrap();
    // Mốc tương lai (đồng hồ hệ thống bị chỉnh lùi), kể cả mốc/số thứ tự lớn nhất có thể.
    let tl_xa = tm.0.join("tu_luu_900000000000000_000007.xuong.json");
    let tran = tm.0.join("tu_luu_999999999999999_999999.xuong.json");
    std::fs::write(&tl_xa, "{}").unwrap();
    let goc = Instant::now();
    let mut tl = TuLuu::moi(tm.0.clone(), Duration::from_secs(1));
    tl.giu = 1;
    tl.buoc(goc, &du_an(0)).unwrap();
    let p = tl.buoc(goc + Duration::from_secs(2), &du_an(1)).unwrap().unwrap();
    assert!(p.exists(), "tệp vừa ghi bị xoá");
    assert_eq!(tep_tu_luu(&tm.0), vec![p.clone()], "tệp mới xếp sau tệp mốc tương lai");
    assert!(!tl_xa.exists());
    // Hết chỗ xếp sau (mốc + số đều kịch trần): vẫn không xoá tệp vừa ghi, buoc trả tệp có thật.
    std::fs::write(&tran, "{}").unwrap();
    for i in 3..6 {
        let p = tl.buoc(goc + Duration::from_secs(i), &du_an(i as u32)).unwrap().unwrap();
        assert!(p.exists(), "lượt {i}: tệp vừa ghi bị xoá");
    }
}

#[test]
fn thu_muc_mac_dinh_la_xuong_tu_luu() {
    // Chỉ đọc đường dẫn, không tạo gì trong thư mục nhà.
    if let Some(p) = TuLuu::thu_muc_mac_dinh() {
        assert!(p.ends_with(PathBuf::from(".xuong").join("tu_luu")), "{p:?}");
    }
}
