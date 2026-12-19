//! Ghép dãy `anh_00001.png…` thành video bằng ffmpeg NGOÀI (XEM-7.3). Không tải, không mã hoá video trong
//! crate: chỉ gọi chương trình `ffmpeg` có sẵn trên máy (`XUONG_FFMPEG` → `ngoai/ffmpeg/*/bin/` → PATH).
//! Cùng đối số với lệnh `ghep` của plugin `xuong/plugins/ffmpeg/plugin.toml`.
//! Không tìm thấy ffmpeg → lỗi nói rõ "không tìm thấy ffmpeg"; dãy ảnh không bị đụng tới.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Tìm chương trình `ten` (vd `ffmpeg`): đường dẫn trong biến `bien` (nếu đặt và tồn tại), không thì từng thư
/// mục của PATH (`duong_path`), thêm đuôi `.exe` trên Windows. Thuần: nhận giá trị biến từ ngoài.
pub fn tim_chuong_trinh(ten: &str, bien: Option<&OsStr>, duong_path: Option<&OsStr>) -> Option<PathBuf> {
    if let Some(p) = bien.map(PathBuf::from).filter(|p| p.is_file()) {
        return Some(p);
    }
    let cac_ten: Vec<String> = if cfg!(windows) { vec![format!("{ten}.exe"), ten.to_string()] } else { vec![ten.to_string()] };
    std::env::split_paths(duong_path?).flat_map(|d| cac_ten.iter().map(move |t| d.join(t))).find(|p| p.is_file())
}

/// Thư mục gốc `xuong` ứng viên, theo thứ tự: biến `XUONG_GOC`; tổ tiên đầu tiên của `exe` có `ngoai/ffmpeg`;
/// `manifest/../..` (hằng biên dịch) làm phương án cuối. Thuần: nhận giá trị từ ngoài.
pub fn cac_goc_ung_vien(bien_goc: Option<&OsStr>, exe: Option<&Path>, manifest: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = bien_goc.map(PathBuf::from).into_iter().collect();
    if let Some(g) = exe.and_then(|e| e.ancestors().skip(1).find(|d| d.join("ngoai").join("ffmpeg").is_dir())) {
        v.push(g.to_path_buf());
    }
    v.push(manifest.join("..").join(".."));
    v
}

/// Tìm `ten` trong `<goc>/ngoai/ffmpeg/*/bin/`: lần lượt từng gốc, thư mục con theo thứ tự tên, lấy cái đầu có đủ file.
pub fn tim_trong_goc(ten: &str, cac_goc: &[PathBuf]) -> Option<PathBuf> {
    let cac_ten: Vec<String> = if cfg!(windows) { vec![format!("{ten}.exe")] } else { vec![ten.to_string()] };
    for goc in cac_goc {
        let Ok(rd) = std::fs::read_dir(goc.join("ngoai").join("ffmpeg")) else { continue };
        let mut con: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.is_dir()).collect();
        con.sort();
        if let Some(p) = con.iter().flat_map(|c| cac_ten.iter().map(move |t| c.join("bin").join(t))).find(|p| p.is_file()) {
            return Some(p);
        }
    }
    None
}

fn goc_may() -> Vec<PathBuf> {
    let exe = std::env::current_exe().ok();
    cac_goc_ung_vien(std::env::var_os("XUONG_GOC").as_deref(), exe.as_deref(), Path::new(env!("CARGO_MANIFEST_DIR")))
}

/// `ffmpeg` của máy: `XUONG_FFMPEG` → `ngoai/ffmpeg/*/bin/` dưới gốc xuong → PATH (không phụ thuộc thư mục hiện hành).
pub fn tim_ffmpeg() -> Option<PathBuf> {
    tim_chuong_trinh("ffmpeg", std::env::var_os("XUONG_FFMPEG").as_deref(), None)
        .or_else(|| tim_trong_goc("ffmpeg", &goc_may()))
        .or_else(|| tim_chuong_trinh("ffmpeg", None, std::env::var_os("PATH").as_deref()))
}

/// `ffprobe` của máy: `XUONG_FFPROBE` → cạnh ffmpeg đã tìm ra → `ngoai/ffmpeg/*/bin/` → PATH.
pub fn tim_ffprobe() -> Option<PathBuf> {
    if let Some(p) = tim_chuong_trinh("ffprobe", std::env::var_os("XUONG_FFPROBE").as_deref(), None) {
        return Some(p);
    }
    if let Some(d) = tim_ffmpeg().and_then(|f| f.parent().map(Path::to_path_buf)) {
        if let Some(p) = tim_chuong_trinh("ffprobe", None, Some(d.as_os_str())) {
            return Some(p);
        }
    }
    tim_trong_goc("ffprobe", &goc_may()).or_else(|| tim_chuong_trinh("ffprobe", None, std::env::var_os("PATH").as_deref()))
}

/// Đối số ffmpeg: `thu_muc/anh_%05d.png` (từ 1) ở `fps` → H.264 yuv420p (cỡ lẻ được đệm lên chẵn), `-n` = không
/// ghi đè file ra đã có.
pub fn doi_so_ghep(thu_muc: &Path, fps: f32, ra: &Path) -> Vec<String> {
    let mau = thu_muc.join("anh_%05d.png");
    [
        "-hide_banner", "-loglevel", "error", "-n", "-framerate", &fps.to_string(), "-start_number", "1", "-i",
        &mau.to_string_lossy(), "-c:v", "libx264", "-pix_fmt", "yuv420p", "-vf", "pad=ceil(iw/2)*2:ceil(ih/2)*2",
        &ra.to_string_lossy(),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

/// Chạy `chuong_trinh` với `doi_so`, lỗi kèm 2000 ký tự cuối của stderr.
fn chay(chuong_trinh: &Path, doi_so: &[String]) -> Result<String, String> {
    let ra = Command::new(chuong_trinh).args(doi_so).output().map_err(|e| format!("không chạy được {}: {e}", chuong_trinh.display()))?;
    if !ra.status.success() {
        let loi = String::from_utf8_lossy(&ra.stderr);
        let cuoi: String = loi.chars().rev().take(2000).collect::<Vec<_>>().into_iter().rev().collect();
        return Err(format!("{} thoát với {}: {cuoi}", chuong_trinh.display(), ra.status));
    }
    Ok(String::from_utf8_lossy(&ra.stdout).into_owned())
}

/// Dãy `anh_00001.png…` phải liên tục: tìm số ảnh lớn nhất rồi báo ảnh đầu tiên bị thiếu.
fn kiem_day_lien_tuc(thu_muc: &Path) -> Result<(), String> {
    let cac_so: std::collections::BTreeSet<u32> = std::fs::read_dir(thu_muc)
        .map_err(|e| format!("ghép video: không đọc được {}: {e}", thu_muc.display()))?
        .filter_map(|e| {
            let ten = e.ok()?.file_name().into_string().ok()?;
            ten.strip_prefix("anh_")?.strip_suffix(".png")?.parse::<u32>().ok()
        })
        .collect();
    let Some(&cuoi) = cac_so.last() else { return Ok(()) };
    match (1..=cuoi).find(|i| !cac_so.contains(i)) {
        Some(thieu) => Err(format!("ghép video: dãy ảnh thủng — thiếu anh_{thieu:05}.png (có {} ảnh, lớn nhất anh_{cuoi:05}.png) trong {}", cac_so.len(), thu_muc.display())),
        None => Ok(()),
    }
}

/// Ghép bằng `ffmpeg` cho trước (`None` = không có trên máy → lỗi rõ, không đụng dãy ảnh).
pub fn ghep_video_bang(ffmpeg: Option<&Path>, thu_muc: &Path, fps: f32, ra: &Path) -> Result<(), String> {
    let Some(ffmpeg) = ffmpeg else {
        return Err(format!(
            "không tìm thấy ffmpeg (thêm vào PATH hoặc đặt XUONG_FFMPEG=<đường dẫn ffmpeg>) — dãy ảnh vẫn còn ở {}",
            thu_muc.display()
        ));
    };
    if !thu_muc.join("anh_00001.png").is_file() {
        return Err(format!("ghép video: {} không có anh_00001.png", thu_muc.display()));
    }
    kiem_day_lien_tuc(thu_muc)?;
    if ra.exists() {
        return Err(format!("ghép video: {} đã có — không ghi đè", ra.display()));
    }
    chay(ffmpeg, &doi_so_ghep(thu_muc, fps, ra)).map(|_| ())
}

/// Ghép bằng ffmpeg của máy (`tim_ffmpeg`).
pub fn ghep_video(thu_muc: &Path, fps: f32, ra: &Path) -> Result<(), String> {
    ghep_video_bang(tim_ffmpeg().as_deref(), thu_muc, fps, ra)
}

/// Đếm số khung hình của luồng video đầu bằng `ffprobe -count_frames`.
pub fn dem_khung(ffprobe: &Path, video: &Path) -> Result<u64, String> {
    let ds = ["-v", "error", "-select_streams", "v:0", "-count_frames", "-show_entries", "stream=nb_read_frames", "-of", "csv=p=0"];
    let mut doi_so: Vec<String> = ds.iter().map(|s| s.to_string()).collect();
    doi_so.push(video.to_string_lossy().into_owned());
    let ra = chay(ffprobe, &doi_so)?;
    ra.trim().trim_end_matches(',').parse::<u64>().map_err(|_| format!("ffprobe trả '{}' — không phải số khung", ra.trim()))
}
