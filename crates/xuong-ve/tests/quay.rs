//! XEM-7.2 (quay dãy ảnh) + XEM-7.3 (ghép video bằng ffmpeg ngoài). Ghi vào thư mục tạm hệ thống, dọn đúng
//! các file test tự tạo. Không có GPU → phần vẽ in "BỎ QUA". Đo thời gian: chạy thêm bằng `--release`.

use std::path::{Path, PathBuf};

use xuong_ve::gia::UngDungGia;
use xuong_ve::kieu::MayQuay;
use xuong_ve::ngoai_man::{gpu_chung, NgoaiMan};
use xuong_ve::quay::{dt_khung, moc_giay, phan_tich_quay, quay, quay_voi, so_khung, ten_anh};
use xuong_ve::quay_video::{dem_khung, ghep_video, ghep_video_bang, tim_chuong_trinh, tim_ffmpeg, tim_ffprobe};
use xuong_ve::tat_dinh::CauHinhChup;

/// Thư mục tạm riêng của một test (chưa tạo).
fn tam(ten: &str) -> PathBuf {
    std::env::temp_dir().join(format!("xuong_ve_quay_{}_{ten}", std::process::id()))
}

/// Xoá các file test đã tạo (anh_*.png, file thêm) rồi các thư mục rỗng từ `la` ngược lên tới `goc`.
fn don(goc: &Path, la: &Path, them: &[&Path]) {
    for k in 1..=99 {
        let _ = std::fs::remove_file(la.join(ten_anh(k)));
    }
    for p in them {
        let _ = std::fs::remove_file(p);
    }
    for d in la.ancestors().take_while(|d| d.starts_with(goc)) {
        let _ = std::fs::remove_dir(d);
    }
}

#[test]
fn phan_tich_ten_va_so_khung() {
    let c = phan_tich_quay("D:/a;b/quay; 30 ;2").unwrap();
    assert_eq!((c.thu_muc, c.fps, c.giay), (PathBuf::from("D:/a;b/quay"), 30.0, 2.0));
    for sai in ["", "d;30", "d;0;2", "d;30;-1", ";30;2", "d;x;2", "d;100000;1"] {
        assert!(phan_tich_quay(sai).is_err(), "'{sai}' phải lỗi");
    }
    assert_eq!(so_khung(30.0, 2.0), Ok(60));
    assert_eq!(ten_anh(1), "anh_00001.png");
    assert_eq!(ten_anh(60), "anh_00060.png");
    let (c, cb) = CauHinhChup::doc_tu(|t| (t == "XUONG_XEM_QUAY").then(|| "q;24;1.5".to_string()));
    assert!(cb.is_empty());
    assert_eq!(c.quay.map(|q| (q.fps, q.giay)), Some((24.0, 1.5)));
    let (c, cb) = CauHinhChup::doc_tu(|t| (t == "XUONG_XEM_QUAY").then(|| "q;24".to_string()));
    assert!(c.quay.is_none() && cb.len() == 1, "sai cú pháp → cảnh báo + bỏ qua");
}

#[test]
fn dt_cong_don_dung_tung_bit_moc_giay() {
    for fps in [24.0f32, 25.0, 30.0, 60.0, 29.97] {
        let mut gio = 0.0f32;
        for k in 1..=5000 {
            let dt = dt_khung(k, fps);
            assert!((dt - 1.0 / fps).abs() <= 1e-6 * (1.0 + k as f32 / fps), "dt bước {k} lệch xa 1/fps");
            gio += dt;
            assert_eq!(gio.to_bits(), moc_giay(k, fps).to_bits(), "fps {fps} bước {k}");
        }
    }
}

#[test]
fn co_anh_cu_trung_ten_thi_bao_loi_khong_ghi_de() {
    let goc = tam("cu");
    std::fs::create_dir_all(&goc).unwrap();
    let cu = goc.join(ten_anh(3));
    std::fs::write(&cu, b"anh cu").unwrap();
    let e = quay(&mut UngDungGia::moi(), &goc, 30.0, 0.2, (32, 32)).unwrap_err();
    println!("[quay] lỗi mong đợi: {e}");
    assert!(e.contains("không ghi đè") && e.contains("anh_00003.png"), "{e}");
    assert_eq!(std::fs::read(&cu).unwrap(), b"anh cu", "file cũ phải còn nguyên");
    assert!(!goc.join(ten_anh(1)).exists(), "không được ghi ảnh nào khi có trùng tên");
    don(&goc, &goc, &[]);
}

/// `XUONG_CAN_FFMPEG=1` (cổng XEM-7.3): thiếu GPU / ffmpeg / ffprobe thì TRƯỢT thay vì in "BỎ QUA".
fn can_ffmpeg() -> bool {
    std::env::var("XUONG_CAN_FFMPEG").is_ok_and(|v| v == "1")
}

#[test]
fn quay_60_anh_trung_chup_don_va_ghep_video() {
    if let Err(e) = gpu_chung() {
        assert!(!can_ffmpeg(), "XUONG_CAN_FFMPEG=1 nhưng không có GPU ({e}) — chưa xác nhận được XEM-7.3");
        return println!("BỎ QUA: không có GPU ({e})");
    }
    let (goc, co, fps) = (tam("du"), (320u32, 200u32), 30.0f32);
    let thu_muc = goc.join("chua_co").join("quay");
    assert!(!thu_muc.exists());
    let kq = quay(&mut UngDungGia::moi(), &thu_muc, fps, 2.0, co).unwrap();
    let ban = if cfg!(debug_assertions) { "debug" } else { "tối ưu" };
    println!("[quay] {}×{} ×60, luồng ghi phụ: {:.1} ms/khung (vẽ+đọc {:.1}) ({ban})", co.0, co.1, kq.ms_moi_khung, kq.ms_ve_moi_khung);
    let mut ten: Vec<String> = std::fs::read_dir(&thu_muc).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    ten.sort();
    assert_eq!(ten, (1..=60).map(ten_anh).collect::<Vec<_>>(), "2 s × 30 fps = đúng 60 file anh_00001..60");

    // ảnh k trùng ảnh chụp đơn (ứng dụng mới, một bước dt = k/30) — so từng byte
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    for k in 1..=60u32 {
        let don = nm.ve_tu_dong(&mut UngDungGia::moi(), co.0, co.1, &mut MayQuay::default(), k as f32 / fps).unwrap();
        let doc = xuong_anh::png::doc_png(&std::fs::read(thu_muc.join(ten_anh(k))).unwrap()).unwrap();
        let so = xuong_anh::so::so_anh(&doc, &don, 0).unwrap();
        assert_eq!(so.so_diem_lech, 0, "ảnh {k} lệch {:.4} % so với chụp đơn t = {k}/30", so.ti_le_lech * 100.0);
    }
    assert!(kq.tep.iter().all(|p| p.is_file()));

    // XEM-7.3: nhánh KHÔNG có ffmpeg → lỗi rõ, dãy ảnh còn nguyên
    let video = goc.join("quay.mp4");
    assert!(tim_chuong_trinh("ffmpeg", None, Some(std::ffi::OsStr::new(""))).is_none());
    let e = ghep_video_bang(None, &thu_muc, fps, &video).unwrap_err();
    println!("[quay] không có ffmpeg: {e}");
    assert!(e.contains("không tìm thấy ffmpeg"), "{e}");
    assert_eq!(std::fs::read_dir(&thu_muc).unwrap().count(), 60, "dãy ảnh vẫn còn");
    // nhánh CÓ ffmpeg (chỉ khi máy có cả ffmpeg và ffprobe)
    match (tim_ffmpeg(), tim_ffprobe()) {
        (Some(_), Some(probe)) => {
            ghep_video(&thu_muc, fps, &video).unwrap();
            let n = dem_khung(&probe, &video).unwrap();
            println!("[quay] ffmpeg: mp4 {n} khung");
            assert_eq!(n, 60, "60 ảnh → mp4 60 khung");
        }
        (f, p) => {
            assert!(!can_ffmpeg(), "XUONG_CAN_FFMPEG=1 nhưng thiếu ffmpeg {f:?} / ffprobe {p:?} (PATH hoặc XUONG_FFMPEG, XUONG_FFPROBE)");
            println!("BỎ QUA nhánh có ffmpeg: ffmpeg {:?}, ffprobe {:?} — chưa xác nhận được", f, p)
        }
    }
    don(&goc, &thu_muc, &[&video]);
}

#[test]
fn do_luong_ghi_phu_so_voi_ghi_ngay() {
    if let Err(e) = gpu_chung() {
        return println!("BỎ QUA: không có GPU ({e})");
    }
    let goc = tam("do");
    let co = (1280u32, 720u32);
    let ban = if cfg!(debug_assertions) { "debug" } else { "tối ưu" };
    for (ten, so_luong) in [("ngay", 0usize), ("phu", xuong_ve::quay_ghi::so_luong_ghi_mac_dinh())] {
        let d = goc.join(ten);
        let kq = quay_voi(&mut UngDungGia::moi(), &d, 30.0, 1.0, co, so_luong).unwrap();
        assert_eq!(kq.so_khung, 30);
        println!("[quay] {}×{} ×30, {so_luong} luồng ghi: {:.1} ms/khung (vẽ+đọc {:.1}) ({ban})", co.0, co.1, kq.ms_moi_khung, kq.ms_ve_moi_khung);
        don(&goc, &d, &[]);
    }
}

#[test]
fn plugin_ffmpeg_khai_dung_mau_ten_anh() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../plugins/ffmpeg/plugin.toml");
    let s = std::fs::read_to_string(&p).unwrap();
    assert!(s.contains("ten = \"ffmpeg\"") && s.contains("${cha:vao.anh}/anh_%05d.png") && s.contains("${ra.video}"));
    // cùng hành vi với quay_video::doi_so_ghep: không ghi đè video ra
    assert!(s.contains("\"-n\"") && !s.contains("\"-y\""), "plugin phải dùng -n (không ghi đè) như quay_video");
}

#[test]
fn co_anh_sai_khong_tao_thu_muc() {
    if xuong_ve::ngoai_man::gpu_chung().is_err() {
        return println!("BỎ QUA: không có GPU");
    }
    let d = std::env::temp_dir().join(format!("xuong_quay_co0_{}", std::process::id()));
    for co in [(0, 0), (0, 10), (10, 0), (u32::MAX, 10)] {
        assert!(quay(&mut UngDungGia::moi(), &d, 10.0, 1.0, co).is_err(), "cỡ {co:?} phải Err");
        assert!(!d.exists(), "cỡ {co:?}: thư mục đích bị tạo dù tham số sai");
    }
}
