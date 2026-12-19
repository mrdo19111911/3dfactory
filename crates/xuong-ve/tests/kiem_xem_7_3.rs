//! XEM-7.3 ghép video bằng ffmpeg THẬT — KIỂM ĐỘC LẬP đợt 7 (không phải tác giả). Cần:
//! `XUONG_FFMPEG=<ffmpeg.exe>`, `XUONG_FFPROBE=<ffprobe.exe>` (hoặc cả hai trong PATH), `XUONG_CAN_FFMPEG=1` (thiếu → TRƯỢT).
//! Không có `XUONG_CAN_FFMPEG=1` mà thiếu ffmpeg → in "BỎ QUA" và qua. Ảnh/video thử ghi vào `kiem/anh_moi/kiem_dot7/xem_7_3/`
//! (tệp video có hậu tố thời điểm — không bao giờ ghi đè; dãy ảnh thử là của riêng bài này, tạo lại mỗi lượt).
//! Chạy: `cargo test -p xuong-ve --offline --test kiem_xem_7_3 -- --test-threads=1 --nocapture`.

use std::path::{Path, PathBuf};
use std::process::Command;

use xuong_ve::kieu::AnhRgba8;
use xuong_ve::quay_video::{dem_khung, ghep_video_bang, tim_chuong_trinh, tim_ffmpeg, tim_ffprobe};

fn can() -> bool {
    std::env::var("XUONG_CAN_FFMPEG").is_ok_and(|v| v == "1")
}

/// (ffmpeg, ffprobe) của máy; thiếu → `None` (và panic nếu `XUONG_CAN_FFMPEG=1`).
fn cong_cu() -> Option<(PathBuf, PathBuf)> {
    match (tim_ffmpeg(), tim_ffprobe()) {
        (Some(f), Some(p)) => Some((f, p)),
        (f, p) => {
            assert!(!can(), "XUONG_CAN_FFMPEG=1 nhưng thiếu ffmpeg {f:?} / ffprobe {p:?}");
            println!("BỎ QUA: ffmpeg {f:?} / ffprobe {p:?}");
            None
        }
    }
}

fn goc() -> PathBuf {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot7/xem_7_3");
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn hau_to() -> String {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos().to_string()
}

/// Dãy `anh_00001..n.png` cỡ `w × h`, mỗi khung một dải màu dịch đi (ghi đè tệp của chính bài này).
fn dung_day(thu_muc: &Path, w: u32, h: u32, ds: impl Iterator<Item = u32>) {
    std::fs::create_dir_all(thu_muc).unwrap();
    for k in ds {
        let mut dl = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                dl.extend_from_slice(&[((x + 5 * k) % 256) as u8, (y * 255 / h.max(1)) as u8, (k * 4 % 256) as u8, 255]);
            }
        }
        std::fs::write(thu_muc.join(format!("anh_{k:05}.png")), xuong_anh::png::ghi_png(&AnhRgba8 { rong: w, cao: h, srgb: true, dl }).unwrap()).unwrap();
    }
}

/// Đọc (nb_read_frames, r_frame_rate, rộng, cao, codec, pix_fmt, thời lượng) bằng ffprobe.
fn thong_tin(probe: &Path, video: &Path) -> Vec<String> {
    let ra = Command::new(probe)
        .args(["-v", "error", "-select_streams", "v:0", "-count_frames", "-show_entries", "stream=nb_read_frames,r_frame_rate,width,height,codec_name,pix_fmt,duration", "-of", "csv=p=0"])
        .arg(video)
        .output()
        .unwrap();
    assert!(ra.status.success(), "ffprobe: {}", String::from_utf8_lossy(&ra.stderr));
    // thứ tự cột của ffprobe: codec_name,width,height,pix_fmt,r_frame_rate,duration,nb_read_frames
    String::from_utf8_lossy(&ra.stdout).trim().split(',').map(|s| s.to_string()).collect()
}

#[test]
fn sau_muoi_anh_ra_mp4_dung_khung_fps_kich_thuoc() {
    let Some((_, probe)) = cong_cu() else { return };
    let d = goc().join("day_60_320x200");
    dung_day(&d, 320, 200, 1..=60);
    let v = goc().join(format!("v60_{}.mp4", hau_to()));
    xuong_ve::quay_video::ghep_video(&d, 30.0, &v).unwrap();
    let t = thong_tin(&probe, &v);
    println!("[kiem_7_3] ffprobe (codec,rộng,cao,pix_fmt,r_frame_rate,duration,nb_read_frames) = {t:?}");
    assert_eq!(dem_khung(&probe, &v).unwrap(), 60);
    assert_eq!(t[0], "h264");
    assert_eq!((t[1].as_str(), t[2].as_str(), t[3].as_str(), t[4].as_str()), ("320", "200", "yuv420p", "30/1"));
    assert_eq!(t[6], "60");
    assert!((t[5].parse::<f64>().unwrap() - 2.0).abs() < 0.05, "thời lượng {}", t[5]);
}

#[test]
fn kich_thuoc_le_duoc_dem_chan_va_khong_mat_khung() {
    let Some((_, probe)) = cong_cu() else { return };
    let d = goc().join("day_le_321x201");
    dung_day(&d, 321, 201, 1..=10);
    let v = goc().join(format!("vle_{}.mp4", hau_to()));
    xuong_ve::quay_video::ghep_video(&d, 24.0, &v).unwrap();
    let t = thong_tin(&probe, &v);
    println!("[kiem_7_3] 321×201 → {}×{}, {} khung, {}", t[1], t[2], t[6], t[4]);
    assert_eq!((t[1].as_str(), t[2].as_str(), t[6].as_str(), t[4].as_str()), ("322", "202", "10", "24/1"));
}

#[test]
fn tep_dich_co_san_khong_bi_ghi_de() {
    let Some((_, _)) = cong_cu() else { return };
    let d = goc().join("day_60_320x200");
    dung_day(&d, 320, 200, 1..=60);
    let v = goc().join(format!("vsan_{}.mp4", hau_to()));
    std::fs::write(&v, b"NOI DUNG CU - KHONG DUOC GHI DE").unwrap();
    let e = xuong_ve::quay_video::ghep_video(&d, 30.0, &v).unwrap_err();
    println!("[kiem_7_3] đích có sẵn → {e}");
    assert!(e.contains("không ghi đè"), "{e}");
    assert_eq!(std::fs::read(&v).unwrap(), b"NOI DUNG CU - KHONG DUOC GHI DE", "tệp cũ bị đổi");
    // ghép thành công lần đầu rồi lần hai cùng đích: byte không đổi
    let v2 = goc().join(format!("vhai_{}.mp4", hau_to()));
    xuong_ve::quay_video::ghep_video(&d, 30.0, &v2).unwrap();
    let truoc = std::fs::read(&v2).unwrap();
    assert!(xuong_ve::quay_video::ghep_video(&d, 30.0, &v2).is_err());
    assert_eq!(std::fs::read(&v2).unwrap(), truoc, "video bị ghi đè ở lần hai");
}

#[test]
fn fps_la_khong_panic_khong_dung_gia() {
    let Some((_, probe)) = cong_cu() else { return };
    let d = goc().join("day_20_160x100");
    dung_day(&d, 160, 100, 1..=20);
    for (i, fps) in [0.0f32, -5.0, f32::NAN, f32::INFINITY, 1e9, 29.97, 0.5, 120.0].into_iter().enumerate() {
        let v = goc().join(format!("vfps{i}_{}.mp4", hau_to()));
        let r = xuong_ve::quay_video::ghep_video(&d, fps, &v);
        match &r {
            Ok(()) => {
                let t = thong_tin(&probe, &v);
                println!("[kiem_7_3] fps {fps}: Ok → {} khung, r_frame_rate {}", t[6], t[4]);
                assert_eq!(t[6], "20", "fps {fps}: mất/thừa khung");
            }
            Err(e) => println!("[kiem_7_3] fps {fps}: Err {}", e.chars().take(120).collect::<String>()),
        }
        // fps vô nghĩa (≤ 0, NaN, ∞) mà vẫn Ok là sai
        if !(fps.is_finite() && fps > 0.0) {
            assert!(r.is_err(), "fps {fps} vô nghĩa mà ghép vẫn Ok");
        }
    }
}

/// Dãy ảnh thủng (thiếu anh_00021) — ffmpeg dừng ở chỗ thủng: ghi nhận có báo lỗi hay lặng lẽ cắt cụt.
#[test]
fn day_anh_thung_co_bao_hay_cat_cut() {
    let Some((_, probe)) = cong_cu() else { return };
    let d = goc().join("day_thung");
    dung_day(&d, 160, 100, (1..=20).chain(22..=40));
    let v = goc().join(format!("vthung_{}.mp4", hau_to()));
    let r = xuong_ve::quay_video::ghep_video(&d, 30.0, &v);
    let n = if r.is_ok() { dem_khung(&probe, &v).unwrap() } else { 0 };
    println!("[kiem_7_3] dãy thủng (1..20, 22..40): {r:?}; mp4 có {n} khung (đủ là 39)");
    assert!(r.is_err() || n == 39, "cắt cụt LẶNG LẼ: Ok nhưng chỉ {n}/39 khung");
}

#[test]
fn ffmpeg_thieu_hoac_hong_loi_ro_day_anh_con() {
    let d = goc().join("day_20_160x100");
    dung_day(&d, 160, 100, 1..=20);
    let v = goc().join(format!("vloi_{}.mp4", hau_to()));
    let e = ghep_video_bang(None, &d, 30.0, &v).unwrap_err();
    assert!(e.contains("không tìm thấy ffmpeg") && e.contains("XUONG_FFMPEG"), "{e}");
    let khong = goc().join("khong_co_ffmpeg.exe");
    let e = ghep_video_bang(Some(&khong), &d, 30.0, &v).unwrap_err();
    println!("[kiem_7_3] ffmpeg không tồn tại: {e}");
    assert!(e.contains("không chạy được") || e.contains("ffmpeg"), "{e}");
    let van_ban = goc().join("gia_ffmpeg.txt");
    std::fs::write(&van_ban, "không phải chương trình").unwrap();
    assert!(ghep_video_bang(Some(&van_ban), &d, 30.0, &v).is_err());
    assert!(!v.exists() && d.join("anh_00001.png").is_file() && d.join("anh_00020.png").is_file());
    // biến trỏ tệp không có → rơi về PATH (rỗng) → None
    assert!(tim_chuong_trinh("ffmpeg", Some(khong.as_os_str()), Some(std::ffi::OsStr::new(""))).is_none());
}

#[test]
fn duong_dan_co_dau_va_khoang_trang_va_dich_khong_ton_tai() {
    let Some((_, probe)) = cong_cu() else { return };
    let d = goc().join("thư mục có dấu và khoảng trắng");
    dung_day(&d, 160, 100, 1..=12);
    let v = d.join(format!("video ra {}.mp4", hau_to()));
    xuong_ve::quay_video::ghep_video(&d, 30.0, &v).unwrap();
    assert_eq!(dem_khung(&probe, &v).unwrap(), 12);
    let ngoai = goc().join("khong_co_thu_muc_nay").join("v.mp4");
    let r = xuong_ve::quay_video::ghep_video(&d, 30.0, &ngoai);
    println!("[kiem_7_3] đích trong thư mục chưa có: {:?}", r.as_ref().err().map(|e| e.chars().take(140).collect::<String>()));
    assert!(r.is_err() && !ngoai.exists());
}

/// LỖI đã biết từ lượt test 3: chỉ đặt `XUONG_FFMPEG` thì không tìm ra ffprobe dù nó nằm cùng thư mục.
/// Mong đợi: suy `ffprobe` từ thư mục của `XUONG_FFMPEG` khi `XUONG_FFPROBE` không đặt.
#[test]
fn suy_ffprobe_tu_thu_muc_cua_ffmpeg() {
    let (Some(ff), None) = (std::env::var_os("XUONG_FFMPEG"), std::env::var_os("XUONG_FFPROBE")) else {
        return println!("[kiem_7_3] bỏ qua: cần ĐẶT XUONG_FFMPEG và KHÔNG đặt XUONG_FFPROBE để tái hiện");
    };
    let anh_em = Path::new(&ff).parent().map(|p| p.join("ffprobe.exe")).filter(|p| p.is_file());
    println!("[kiem_7_3] XUONG_FFMPEG={ff:?}; ffprobe cùng thư mục: {anh_em:?}; tim_ffprobe() = {:?}", tim_ffprobe());
    assert!(anh_em.is_none() || tim_ffprobe().is_some(), "ffprobe có cạnh ffmpeg nhưng tim_ffprobe() = None");
}
