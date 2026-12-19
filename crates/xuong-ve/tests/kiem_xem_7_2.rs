//! Kiểm độc lập XEM-7.2 (quay dãy ảnh) và XEM-7.3 (nhánh báo lỗi khi KHÔNG có ffmpeg + bộ đọc ffprobe giả).
//! Ghi vào xuong/kiem/anh_moi/kiem_dot4/quay_<nano>_*/ (tên mới mỗi lần, không xoá gì).

use std::path::PathBuf;

use xuong_ve::gia::UngDungGia;
use xuong_ve::kieu::MayQuay;
use xuong_ve::ngoai_man::{gpu_chung, ve_ngoai};
use xuong_ve::quay::{dt_khung, moc_giay, phan_tich_quay, quay, so_khung, ten_anh, SO_KHUNG_TOI_DA};
use xuong_ve::quay_video::{dem_khung, doi_so_ghep, ghep_video, ghep_video_bang, tim_chuong_trinh, tim_ffmpeg};

fn goc(ten: &str) -> PathBuf {
    let nano = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot4").join(format!("quay_{nano}_{ten}"))
}

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

fn dem_png(d: &std::path::Path) -> usize {
    std::fs::read_dir(d).map_or(0, |r| r.filter_map(|e| e.ok()).filter(|e| e.file_name().to_string_lossy().ends_with(".png")).count())
}

#[test]
fn hai_giay_30_fps_dung_60_file_trung_anh_don() {
    if !co_gpu() {
        return;
    }
    let (d, co, fps) = (goc("60").join("a").join("b"), (160u32, 100u32), 30.0f32);
    let kq = quay(&mut UngDungGia::moi(), &d, fps, 2.0, co).unwrap();
    let mut ten: Vec<String> = std::fs::read_dir(&d).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    ten.sort();
    assert_eq!(ten, (1..=60).map(ten_anh).collect::<Vec<_>>(), "đúng 60 file, tên liên tục anh_00001..60, không file thừa");
    assert_eq!(kq.so_khung, 60);
    let mut tong_lech = 0u64;
    let mut khac_nhau = std::collections::HashSet::new();
    for k in 1..=60u32 {
        let doc = xuong_anh::png::doc_png(&std::fs::read(d.join(ten_anh(k))).unwrap()).unwrap();
        assert_eq!((doc.rong, doc.cao), co, "ảnh {k} sai cỡ");
        // ảnh đơn độc lập: ve_ngoai chung, ứng dụng mới, MỘT bước dt = k/30
        let don = ve_ngoai(&mut UngDungGia::moi(), co.0, co.1, &MayQuay::default(), k as f32 / fps).unwrap();
        let lech = xuong_anh::so::so_anh(&doc, &don, 0).unwrap().so_diem_lech;
        tong_lech += lech;
        assert_eq!(lech, 0, "ảnh {k} lệch {lech} điểm so với chụp đơn t = {k}/30");
        khac_nhau.insert(doc.dl);
    }
    println!("[7.2] 60 file, tổng lệch so chụp đơn = {tong_lech} điểm; {} ảnh khác nhau (động thật)", khac_nhau.len());
    assert!(khac_nhau.len() > 30, "dãy ảnh gần như tĩnh");
    // chạy lại vào CÙNG thư mục → lỗi, không ghi đè, không đổi byte nào
    let truoc: Vec<_> = (1..=60).map(|k| std::fs::read(d.join(ten_anh(k))).unwrap()).collect();
    let e = quay(&mut UngDungGia::moi(), &d, fps, 2.0, co).unwrap_err();
    assert!(e.contains("không ghi đè"), "{e}");
    assert!((1..=60).all(|k| std::fs::read(d.join(ten_anh(k))).unwrap() == truoc[k as usize - 1]), "file cũ bị đổi");
    // dãy dài hơn trùng 1 phần (60 ảnh cũ + yêu cầu 90) → lỗi, không ghi anh_00061..90
    let e = quay(&mut UngDungGia::moi(), &d, fps, 3.0, co).unwrap_err();
    assert!(e.contains("không ghi đè") && !d.join(ten_anh(61)).exists(), "{e}");
    // dãy ngắn hơn (1 s = 30) vào thư mục đã có 60 → vẫn trùng → lỗi
    assert!(quay(&mut UngDungGia::moi(), &d, fps, 1.0, co).is_err());
    assert_eq!(dem_png(&d), 60);
}

#[test]
fn file_trung_ten_le_loi_giua_day_va_thu_muc_khong_lien_quan() {
    if !co_gpu() {
        return;
    }
    // trùng ở ảnh CUỐI (k = n): không ảnh nào được ghi
    let d = goc("cuoi");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join(ten_anh(10)), b"cu10").unwrap();
    std::fs::write(d.join("ghi_chu.txt"), b"khong lien quan").unwrap();
    assert!(quay(&mut UngDungGia::moi(), &d, 10.0, 1.0, (16, 16)).is_err());
    assert_eq!(dem_png(&d), 1, "không được ghi ảnh nào");
    assert_eq!(std::fs::read(d.join(ten_anh(10))).unwrap(), b"cu10");
    // file khác tên (anh_00011.png, tên ngoài dãy) không cản
    let d = goc("ngoai_day");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join(ten_anh(11)), b"ngoai").unwrap();
    quay(&mut UngDungGia::moi(), &d, 10.0, 1.0, (16, 16)).unwrap();
    assert_eq!(dem_png(&d), 11);
    assert_eq!(std::fs::read(d.join(ten_anh(11))).unwrap(), b"ngoai");
}

#[test]
fn tham_so_xau() {
    let m = goc("xau");
    let ung = || UngDungGia::moi();
    for (fps, giay) in [(0.0f32, 2.0f32), (30.0, 0.0), (30.0, -1.0), (-30.0, 2.0), (f32::NAN, 2.0), (30.0, f32::NAN), (f32::INFINITY, 1.0), (30.0, f32::INFINITY), (1e-3, 1e-3), (1e5, 10.0), (SO_KHUNG_TOI_DA as f32, 1.5)] {
        let d = m.join(format!("{}_{}", fps, giay).replace(['.', '-'], "_"));
        let kq = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| quay(&mut ung(), &d, fps, giay, (16, 16))));
        let kq = kq.unwrap_or_else(|_| panic!("panic với fps {fps} giây {giay}"));
        assert!(kq.is_err(), "fps {fps} giây {giay} phải Err");
        assert!(!d.exists(), "fps {fps} giây {giay}: không được tạo thư mục khi tham số sai");
        assert!(so_khung(fps, giay).is_err());
    }
    // biên hợp lệ: 0,5 khung làm tròn lên 1; 1 khung; 29,97 × 1 = 30
    assert_eq!(so_khung(1.0, 0.5), Ok(1));
    assert_eq!(so_khung(29.97, 1.0), Ok(30));
    assert_eq!(so_khung(30.0, 2.0), Ok(60));
    assert_eq!(so_khung(1.0, 0.49), Err(so_khung(1.0, 0.49).unwrap_err()));
    // phân tích chuỗi môi trường
    for s in ["", ";;", "a;b;c", "d;30", "d;NaN;2", "d;30;inf", "d;30;0", "  ;30;2"] {
        assert!(phan_tich_quay(s).is_err(), "'{s}'");
    }
    assert!(phan_tich_quay("d:/ảnh ★/q;30;2").is_ok());
    // dt cộng dồn đúng từng bit mốc, kể cả k lớn
    for fps in [24.0f32, 30.0, 59.94, 60.0] {
        let mut g = 0.0f32;
        for k in 1..=3000 {
            g += dt_khung(k, fps);
            assert_eq!(g.to_bits(), moc_giay(k, fps).to_bits());
        }
    }
    // cỡ ảnh không hợp lệ: Err, không ảnh nào; đường dẫn hỏng: Err không panic
    if co_gpu() {
        let d = m.join("co0");
        assert!(quay(&mut ung(), &d, 10.0, 1.0, (0, 0)).is_err());
        assert_eq!(dem_png(&d), 0, "cỡ 0: không được có ảnh");
        let tep = m.join("la_tep.txt");
        std::fs::create_dir_all(&m).unwrap();
        std::fs::write(&tep, b"x").unwrap();
        assert!(quay(&mut ung(), &tep, 10.0, 1.0, (8, 8)).is_err(), "đích là tệp");
        assert!(quay(&mut ung(), &tep.join("con"), 10.0, 1.0, (8, 8)).is_err(), "đích nằm dưới một tệp");
        assert!(quay(&mut ung(), &m.join("co?hai*ky:tu"), 10.0, 1.0, (8, 8)).is_err(), "tên cấm trên Windows");
        // sau tất cả: bộ vẽ chung còn dùng được
        quay(&mut ung(), &m.join("sau_loi"), 10.0, 0.3, (8, 8)).unwrap();
        assert_eq!(dem_png(&m.join("sau_loi")), 3);
    }
}

#[test]
fn xem_7_3_khong_ffmpeg_bao_loi_ro_va_giu_day_anh() {
    println!("[7.3] tim_ffmpeg() trên máy = {:?}", tim_ffmpeg());
    let d = goc("v");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join(ten_anh(1)), b"x").unwrap();
    let video = d.join("ra.mp4");
    // không có ffmpeg
    let e = ghep_video_bang(None, &d, 30.0, &video).unwrap_err();
    println!("[7.3] không có ffmpeg → {e}");
    assert!(e.contains("không tìm thấy ffmpeg") && e.contains("XUONG_FFMPEG") && e.contains("dãy ảnh vẫn còn"), "{e}");
    assert!(!video.exists() && d.join(ten_anh(1)).exists());
    // tìm chương trình: biến trỏ tới tệp không có + PATH rỗng/không có → None
    let khong = d.join("khong_co.exe");
    assert!(tim_chuong_trinh("ffmpeg", Some(khong.as_os_str()), Some(std::ffi::OsStr::new(""))).is_none());
    assert!(tim_chuong_trinh("ffmpeg", None, None).is_none());
    // biến trỏ vào thư mục (không phải tệp) → bỏ
    assert!(tim_chuong_trinh("ffmpeg", Some(d.as_os_str()), None).is_none());
    // chương trình "ffmpeg" là tệp không chạy được → Err không panic, không tạo video
    let gia = d.join("ffmpeg_gia.txt");
    std::fs::write(&gia, b"khong phai chuong trinh").unwrap();
    let e = ghep_video_bang(Some(&gia), &d, 30.0, &video).unwrap_err();
    println!("[7.3] ffmpeg giả không chạy được → {}", &e[..e.len().min(120)]);
    assert!(!video.exists());
    // thiếu anh_00001.png
    let rong = goc("v_rong");
    std::fs::create_dir_all(&rong).unwrap();
    assert!(ghep_video_bang(Some(&gia), &rong, 30.0, &rong.join("ra.mp4")).unwrap_err().contains("anh_00001.png"));
    // đã có video ra → không ghi đè
    std::fs::write(&video, b"cu").unwrap();
    assert!(ghep_video_bang(Some(&gia), &d, 30.0, &video).unwrap_err().contains("không ghi đè"));
    assert_eq!(std::fs::read(&video).unwrap(), b"cu");
    // đường chung: ghep_video() thực sự gọi tim_ffmpeg
    if tim_ffmpeg().is_none() {
        assert!(ghep_video(&d, 30.0, &d.join("ra2.mp4")).unwrap_err().contains("không tìm thấy ffmpeg"));
    }
    // đối số ghép: có mẫu tên, fps, pad chẵn, -n (không ghi đè)
    let a = doi_so_ghep(&d, 24.0, &video);
    let s = a.join(" ");
    assert!(s.contains("anh_%05d.png") && s.contains("-framerate 24") && s.contains("-start_number 1") && s.contains("pad=ceil(iw/2)*2:ceil(ih/2)*2") && s.contains(" -n "), "{s}");
    assert!(a.last().unwrap().ends_with("ra.mp4"));
}

#[test]
fn xem_7_3_bo_doc_ffprobe_bang_tep_cmd_gia() {
    if !cfg!(windows) {
        return;
    }
    let d = goc("probe");
    std::fs::create_dir_all(&d).unwrap();
    let mk = |ten: &str, noi: &str| {
        let p = d.join(ten);
        std::fs::write(&p, format!("@echo off\r\n{noi}\r\n")).unwrap();
        p
    };
    let v = d.join("x.mp4");
    assert_eq!(dem_khung(&mk("p60.cmd", "echo 60,"), &v), Ok(60));
    assert_eq!(dem_khung(&mk("p0.cmd", "echo 0"), &v), Ok(0));
    assert!(dem_khung(&mk("pchu.cmd", "echo N/A"), &v).unwrap_err().contains("không phải số khung"));
    assert!(dem_khung(&mk("prong.cmd", "rem"), &v).is_err());
    let e = dem_khung(&mk("ploi.cmd", "echo hong 1>&2 & exit /b 3"), &v).unwrap_err();
    assert!(e.contains("hong"), "stderr phải có trong lỗi: {e}");
    assert!(dem_khung(&d.join("khong_co.cmd"), &v).is_err());
}

#[test]
fn plugin_toml_va_doi_so_khop_nhau() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../plugins/ffmpeg/plugin.toml");
    let s = std::fs::read_to_string(p).unwrap();
    // tài liệu của quay_video nói "cùng đối số với plugin": so tập cờ
    let co = |c: &str| s.contains(&format!("\"{c}\""));
    println!("[7.3] plugin: -y = {}, -n = {} (quay_video dùng -n)", co("-y"), co("-n"));
    for c in ["-framerate", "-start_number", "-pix_fmt", "yuv420p", "-vf", "-c:v"] {
        assert!(co(c), "plugin thiếu {c}");
    }
    assert!(s.contains("[[lenh]]") && s.contains("ten = \"ghep\"") && s.contains("loai = \"mp4\""));
}
