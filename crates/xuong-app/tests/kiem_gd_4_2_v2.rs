//! KIỂM ĐỘC LẬP GD-4.2 vòng 2: ca MỚI cho 2 lỗi đã sửa (xoá nhầm tệp không phải của tự lưu; mốc tương lai làm tệp vừa ghi
//! bị xoá). Đồng hồ giả (không ngủ). Thư mục thử ở thư mục tạm hệ thống, không xoá.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::tu_luu::{tep_tu_luu, TuLuu};

fn thu_muc(ten: &str) -> PathBuf {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let p = std::env::temp_dir().join(format!("kiem_gd_4_2_v2_{ten}_{}_{s}", std::process::id()));
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn du_an(v: f32) -> DuAn {
    let mut d = DuAn::default();
    d.than.insert("Chiều cao".into(), v);
    d
}

/// Lưu `n` lần (mỗi lần dự án khác, đồng hồ giả cách `chu_ky`); trả các đường dẫn đã ghi.
fn luu_n(tl: &mut TuLuu, n: usize, t0: Instant) -> Vec<PathBuf> {
    let mut ra = vec![];
    assert!(tl.buoc(t0, &du_an(0.0)).unwrap().is_none(), "lần đầu chỉ bắt đầu tính giờ");
    for k in 1..=n {
        let p = tl.buoc(t0 + tl.chu_ky * k as u32, &du_an(k as f32)).unwrap().unwrap_or_else(|| panic!("lần {k} phải lưu"));
        assert!(p.is_file(), "tệp vừa ghi (lần {k}) không còn: {p:?}");
        ra.push(p);
    }
    ra
}

fn ten(p: &Path) -> String {
    p.file_name().unwrap().to_string_lossy().into_owned()
}

#[test]
fn khong_xoa_tep_gan_giong_ten_tu_luu() {
    let d = thu_muc("gan_giong");
    let moc = "001796991401447";
    let gan_giong = [
        format!("tu_luu_{moc}_00001.xuong.json"),         // 5 chữ số thứ tự
        format!("tu_luu_{moc}_0000001.xuong.json"),       // 7 chữ số
        format!("tu_luu_0{moc}_000001.xuong.json"),       // mốc 16 chữ số
        format!("tu_luu_{moc}_000001.xuong.json.bak"),
        format!("tu_luu_{moc}_000001.XUONG.JSON"),
        format!("TU_LUU_{moc}_000001.xuong.json"),
        format!("tu_luu_{moc}_00000a.xuong.json"),
        format!("tu_luu_{moc}_٠٠٠٠٠١.xuong.json"),          // chữ số Ả Rập-Ấn Độ (không phải ASCII)
        format!("tu_luu_{moc}_000001.xuong.json "),        // dấu cách cuối (Windows tự cắt?) — chỉ tạo được khi hệ thống cho
        "tu_luu_0.xuong.json".into(),
        "tu_luu_.xuong.json".into(),
        "tu_luu_a.xuong.json".into(),
        "tu_luu__.xuong.json".into(),
        "du_an_ban_than.xuong.json".into(),
        format!("tu_luu_{moc}_000001.txt"),
    ];
    let mut co = vec![];
    for t in &gan_giong {
        if std::fs::write(d.join(t), b"cua nguoi dung").is_ok() {
            co.push(t.clone());
        }
    }
    // thư mục mang đúng tên mẫu: không phải tệp thường → không được động tới
    let thu_muc_gia = d.join(format!("tu_luu_{moc}_000009.xuong.json"));
    std::fs::create_dir(&thu_muc_gia).unwrap();
    std::fs::write(thu_muc_gia.join("ben_trong.txt"), b"x").unwrap();
    let mut tl = TuLuu::moi(d.clone(), Duration::from_secs(60));
    tl.giu = 3;
    let ra = luu_n(&mut tl, 30, Instant::now());
    let con = tep_tu_luu(&d);
    println!("[GD-4.2 v2] {} tệp gần giống tên đã tạo; sau 30 lần tự lưu (giu=3) còn {} tệp tự lưu", co.len(), con.len());
    assert_eq!(con.len(), 3);
    assert_eq!(&con[..], &ra[27..], "phải giữ đúng 3 tệp mới nhất");
    for t in &co {
        assert!(d.join(t).is_file(), "tệp của người dùng bị xoá: {t:?}");
    }
    assert!(thu_muc_gia.join("ben_trong.txt").is_file(), "thư mục mang tên mẫu bị động tới");
    assert!(co.len() >= 12, "chỉ tạo được {} tệp gần giống", co.len());
}

#[test]
fn moc_tuong_lai_tep_vua_ghi_luon_song_va_la_moi_nhat() {
    for giu in [1usize, 2, 20] {
        let d = thu_muc(&format!("tuong_lai_{giu}"));
        // 4 tệp "tương lai" (năm ~33 000) do phiên cũ để lại, và 1 tệp mốc MAX
        let tl_cu = ["999999999999000_000001", "999999999999000_000002", "999999999999500_000001", "999999999999990_000007", "999999999999999_999999"];
        for t in tl_cu {
            std::fs::write(d.join(format!("tu_luu_{t}.xuong.json")), b"{}").unwrap();
        }
        let mut tl = TuLuu::moi(d.clone(), Duration::from_secs(60));
        tl.giu = giu;
        let ra = luu_n(&mut tl, 12, Instant::now());
        let con = tep_tu_luu(&d);
        println!("[GD-4.2 v2] giu={giu}, mốc tương lai: còn {} tệp; 12 tệp mới ghi đều tồn tại lúc ghi; tệp mới nhất {}", con.len(), ten(ra.last().unwrap()));
        assert!(con.len() <= giu.max(1) + 1, "giu={giu} mà còn {} tệp", con.len());
        assert!(ra.last().unwrap().is_file(), "tệp ghi sau cùng phải còn");
        // lần ghi sau luôn xếp sau lần ghi trước (trừ khi chạm MAX_MOC)
        for w in ra.windows(2) {
            assert!(ten(&w[0]) != ten(&w[1]), "trùng tên liên tiếp");
        }
    }
}

#[test]
fn hai_phien_cung_thu_muc_khong_ghi_de_nhau_va_loi_ghi_khong_panic() {
    let d = thu_muc("hai_phien");
    let t0 = Instant::now();
    let (mut a, mut b) = (TuLuu::moi(d.clone(), Duration::from_secs(60)), TuLuu::moi(d.clone(), Duration::from_secs(60)));
    (a.giu, b.giu) = (100, 100);
    assert!(a.buoc(t0, &du_an(0.0)).unwrap().is_none() && b.buoc(t0, &du_an(0.0)).unwrap().is_none());
    let mut tat = vec![];
    for k in 1..=25u32 {
        for tl in [&mut a, &mut b] {
            let p = tl.buoc(t0 + Duration::from_secs(60) * k, &du_an(k as f32 + tat.len() as f32)).unwrap().expect("phải lưu");
            assert!(!tat.contains(&p), "hai phiên ghi đè cùng một tên: {p:?}");
            assert!(p.is_file());
            tat.push(p);
        }
    }
    assert_eq!(tep_tu_luu(&d).len(), 50, "50 lần ghi phải ra 50 tệp (giu=100)");
    // thư mục đích là một TỆP: lỗi rõ, không panic; thử lại sau đúng một chu kỳ (không mỗi khung)
    let tep_chan = d.join("la_mot_tep");
    std::fs::write(&tep_chan, b"x").unwrap();
    let mut x = TuLuu::moi(tep_chan.clone(), Duration::from_secs(60));
    assert!(x.buoc(t0, &du_an(0.0)).unwrap().is_none());
    assert!(x.buoc(t0 + Duration::from_secs(61), &du_an(1.0)).is_err(), "đích là tệp phải báo lỗi");
    assert!(x.buoc(t0 + Duration::from_secs(62), &du_an(1.0)).unwrap().is_none(), "sau lỗi phải đợi tới chu kỳ sau, không thử mỗi khung");
    assert!(x.buoc(t0 + Duration::from_secs(125), &du_an(1.0)).is_err(), "hết chu kỳ thì thử lại");
    // tệp cũ chỉ-đọc nằm trong diện bị dọn: không panic, tệp mới vẫn còn
    let d2 = thu_muc("chi_doc");
    let cu = d2.join("tu_luu_000000000000001_000001.xuong.json");
    std::fs::write(&cu, b"{}").unwrap();
    let mut pm = std::fs::metadata(&cu).unwrap().permissions();
    pm.set_readonly(true);
    std::fs::set_permissions(&cu, pm).unwrap();
    let mut tl = TuLuu::moi(d2.clone(), Duration::from_secs(60));
    tl.giu = 1;
    let ra = luu_n(&mut tl, 3, t0);
    assert!(ra.last().unwrap().is_file());
    println!("[GD-4.2 v2] 2 phiên × 25 lần: 50 tệp, không ghi đè; đích lỗi không panic; tệp chỉ-đọc cũ: tệp cũ còn = {}", cu.exists());
}
