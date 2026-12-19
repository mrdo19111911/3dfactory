//! Thư viện mẫu (GD-5.1): quét `<gốc>/{than,mat,toc,do,dong}/*.json`; mẫu hỏng bị bỏ + trả lỗi để ghi nhật ký
//! (không panic, không dừng quét); áp mẫu = MỘT `Lenh::ApMau` (1 bước hoàn tác); lưu mẫu mới từ dự án hiện tại.
//! Ảnh nhỏ (chụp, nạp lười): `thu_vien_anh.rs`.
//!
//! Định dạng mẫu = ĐÚNG định dạng tệp dự án `.xuong.json` (`tep::TepDuAn`, đọc/nâng phiên bản/kiểm số hữu hạn
//! qua `tep`); khoá `mau` = tên hiển thị (vắng → tên tệp). Thư mục con quyết định phần nào được áp:
//! `than` → `than`, `mat` → `mat`, `toc` → `toc`, `do` → `do_mac`, `dong` → `clip`; phần khác trong tệp bị bỏ qua.
//! Nhờ vậy một tệp dự án bất kỳ thả vào thư viện là thành mẫu, và lưu mẫu = `tep::luu_tep` (ghi nguyên tử).
//!
//! Quét nhanh: mỗi thư mục con đọc danh sách MỘT lần (ảnh `.png` cạnh mẫu nhận ra từ chính danh sách đó — không
//! hỏi đĩa thêm, KHÔNG giải mã ảnh); tệp > `TOI_DA_BYTE` bị bỏ mà không đọc; bộ đệm chữ dùng lại giữa các tệp.
//! Thứ tự kết quả cố định: theo `LOAI`, trong một loại theo tên tệp.
use crate::kieu::{DuAn, DuAnTomTat, Lenh, LoiApp};
use crate::lich_su::LichSu;
use crate::loi::NhatKy;
use crate::tep::{self, TepDuAn};
use crate::thu_vien_ten::cat_duoi;
pub use crate::thu_vien_ten::{ten_tep, TOI_DA_TEN_TEP};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use xuong_bang::kieu::{MauXem, XemThuVien};

/// Các loại mẫu = tên thư mục con, theo thứ tự hiển thị.
pub const LOAI: [&str; 5] = ["than", "mat", "toc", "do", "dong"];

/// Tệp mẫu lớn hơn ngần này bị coi là hỏng (không đọc vào bộ nhớ).
pub const TOI_DA_BYTE: u64 = 1 << 20;

/// Một mẫu đã đọc.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mau {
    /// `<loai>/<tên tệp bỏ .json>` — duy nhất trong thư viện.
    pub id: String,
    pub ten: String,
    /// "than" | "mat" | "toc" | "do" | "dong" (tên thư mục con).
    pub loai: String,
    pub duong: PathBuf,
    pub noi_dung: DuAnTomTat,
    /// Ảnh nhỏ `.png` cạnh tệp mẫu (nếu có). Chỉ là đường dẫn: ảnh được nạp lười khi cần hiển thị.
    pub anh: Option<PathBuf>,
}

/// Quét thư mục gốc thư viện. Trả (mẫu đọc được, lỗi của mẫu hỏng). Gốc / thư mục con vắng = không có mẫu.
pub fn quet(goc: &Path) -> (Vec<Mau>, Vec<LoiApp>) {
    let (mut mau, mut loi) = (Vec::new(), Vec::new());
    let mut dem = String::new();
    for loai in LOAI {
        quet_loai(&goc.join(loai), loai, &mut dem, &mut mau, &mut loi);
    }
    (mau, loi)
}

/// Như `quet` nhưng ghi mỗi mẫu hỏng thành một dòng nhật ký.
pub fn quet_ghi(goc: &Path, nhat_ky: &mut NhatKy) -> Vec<Mau> {
    let (mau, loi) = quet(goc);
    loi.iter().for_each(|l| nhat_ky.ghi(l));
    mau
}

/// Quét một thư mục con.
fn quet_loai(thu_muc: &Path, loai: &str, dem: &mut String, mau: &mut Vec<Mau>, loi: &mut Vec<LoiApp>) {
    let Ok(ds) = fs::read_dir(thu_muc) else { return };
    // (phần tên bỏ đuôi, tên tệp đầy đủ) — đuôi nhận không phân biệt hoa thường (Windows: `HOA.JSON` = `hoa.json`)
    let (mut json, mut png) = (Vec::<(String, String)>::new(), Vec::<(String, String)>::new());
    for muc in ds.flatten() {
        if muc.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let ten_os = muc.file_name();
        let Some(ten) = ten_os.to_str() else {
            if cat_duoi(&ten_os.to_string_lossy(), ".json").is_some() {
                let noi_dung = "tên tệp không phải UTF-8 — bỏ qua mẫu này (hãy đổi tên tệp)".to_owned();
                loi.push(LoiApp::Tep { duong: muc.path().display().to_string(), noi_dung });
            }
            continue;
        };
        if let Some(goc) = cat_duoi(ten, ".json") {
            json.push((goc.to_owned(), ten.to_owned()));
        } else if let Some(goc) = cat_duoi(ten, ".png") {
            png.push((goc.to_owned(), ten.to_owned()));
        }
    }
    json.sort_unstable();
    png.sort_unstable();
    for (goc, ten) in json {
        let duong = thu_muc.join(ten);
        match doc_mau(&duong, loai, dem) {
            Ok(tep) => {
                let anh = png.binary_search_by(|(s, _)| s.as_str().cmp(&goc)).ok().map(|i| thu_muc.join(&png[i].1));
                let ten = tep.mau.unwrap_or_else(|| goc.clone());
                let noi_dung = phan_cua(loai, &tep.du_an);
                mau.push(Mau { id: format!("{loai}/{goc}"), ten, loai: loai.to_owned(), duong, noi_dung, anh });
            }
            Err(e) => loi.push(e),
        }
    }
}

/// Đọc + kiểm một tệp mẫu (dùng lại bộ đệm `dem`).
fn doc_mau(duong: &Path, loai: &str, dem: &mut String) -> Result<TepDuAn, LoiApp> {
    // Tệp bị chương trình khác khoá (Windows: lỗi 32/33): báo rõ + bỏ ngay, KHÔNG thử lại.
    let loi_tep = |e: std::io::Error| {
        let khoa = cfg!(windows) && matches!(e.raw_os_error(), Some(32 | 33));
        let noi_dung = if khoa { format!("tệp đang bị chương trình khác khoá — bỏ qua mẫu này ({e})") } else { e.to_string() };
        LoiApp::Tep { duong: duong.display().to_string(), noi_dung }
    };
    let mut f = fs::File::open(duong).map_err(loi_tep)?;
    let co = f.metadata().map_err(loi_tep)?.len();
    if co > TOI_DA_BYTE {
        return Err(LoiApp::DinhDang(format!("mẫu {}: tệp quá lớn ({co} byte > {TOI_DA_BYTE})", duong.display())));
    }
    dem.clear();
    f.read_to_string(dem).map_err(loi_tep)?;
    tep::tep_tu_json(dem).map_err(|e| LoiApp::DinhDang(format!("mẫu {loai} {} hỏng: {e}", duong.display())))
}

/// Phần của dự án mà mẫu loại `loai` thay (loại lạ → không thay gì).
pub fn phan_cua(loai: &str, d: &DuAn) -> DuAnTomTat {
    let mut t = DuAnTomTat::default();
    match loai {
        "than" => t.than = Some(d.than.clone()),
        "mat" => t.mat = Some(d.mat.clone()),
        "toc" => t.toc = Some(d.toc.clone()),
        "do" => t.do_mac = Some(d.do_mac.clone()),
        "dong" => t.clip = Some(d.clip.clone()),
        _ => {}
    }
    t
}

/// Lệnh áp `mau` lên `du_an` (cu = phần hiện tại tương ứng).
pub fn lenh_ap(mau: &Mau, du_an: &DuAn) -> Lenh {
    Lenh::ApMau { cu: Box::new(du_an.tom_tat(&mau.noi_dung)), moi: Box::new(mau.noi_dung.clone()) }
}

/// Áp `mau` qua lịch sử: đúng MỘT bước hoàn tác (không bước nào nếu mẫu không đổi gì).
pub fn ap(mau: &Mau, du_an: &mut DuAn, lich_su: &mut LichSu) {
    let l = lenh_ap(mau, du_an);
    lich_su.thuc_hien(du_an, &l);
}

/// Lưu dự án hiện tại thành mẫu mới loại `loai`, tên hiển thị `ten`, vào `<goc>/<loai>/<tên tệp>.json`
/// (ghi nguyên tử qua `tep::luu_tep`). Tên tệp suy từ `ten` (chỉ giữ a-z 0-9 - _); trùng thì thêm `_2`, `_3`…
/// — KHÔNG ghi đè mẫu có sẵn.
pub fn luu_mau(goc: &Path, loai: &str, ten: &str, du_an: &DuAn) -> Result<Mau, LoiApp> {
    if !LOAI.contains(&loai) {
        return Err(LoiApp::DinhDang(format!("loại mẫu lạ: {loai} (cần một trong {LOAI:?})")));
    }
    let thu_muc = goc.join(loai);
    fs::create_dir_all(&thu_muc)
        .map_err(|e| LoiApp::Tep { duong: thu_muc.display().to_string(), noi_dung: e.to_string() })?;
    let goc_ten = ten_tep(ten);
    let mut stem = goc_ten.clone();
    let mut k = 2;
    while thu_muc.join(format!("{stem}.json")).exists() {
        stem = format!("{goc_ten}_{k}");
        k += 1;
    }
    let duong = thu_muc.join(format!("{stem}.json"));
    let tep = TepDuAn { du_an: du_an.clone(), mau: Some(ten.to_owned()), bam_nguon: None };
    tep::luu_tep(&tep, &duong).map_err(|e| {
        let noi_dung = format!("không lưu được mẫu \"{}\" thành tệp {stem}.json: {e}", ten.chars().take(40).collect::<String>());
        LoiApp::Tep { duong: duong.display().to_string(), noi_dung }
    })?;
    let noi_dung = phan_cua(loai, du_an);
    Ok(Mau { id: format!("{loai}/{stem}"), ten: ten.to_owned(), loai: loai.to_owned(), duong, noi_dung, anh: None })
}

/// Dự án → phần tóm tắt đủ mọi phần (cho `XemThuVien::hien_tai`).
pub fn tom_tat_du(du_an: &DuAn) -> DuAnTomTat {
    DuAnTomTat {
        than: Some(du_an.than.clone()),
        mat: Some(du_an.mat.clone()),
        toc: Some(du_an.toc.clone()),
        do_mac: Some(du_an.do_mac.clone()),
        clip: Some(du_an.clip.clone()),
    }
}

/// Dữ liệu xem cho bảng thư viện, KHÔNG kèm ảnh nhỏ (`anh_nho: None`; muốn ảnh dùng
/// `thu_vien_anh::xem_kem_anh`).
pub fn xem(mau: &[Mau], du_an: &DuAn) -> XemThuVien {
    let mau = mau
        .iter()
        .map(|m| MauXem { id: m.id.clone(), ten: m.ten.clone(), loai: m.loai.clone(), anh_nho: None, noi_dung: m.noi_dung.clone() })
        .collect();
    XemThuVien { mau, hien_tai: tom_tat_du(du_an) }
}
