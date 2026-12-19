//! Lưu / mở dự án `.xuong.json` (GD-4.1, serde_json): chỉ tham số (`DuAn`) + tên mẫu + băm nguồn, KHÔNG có lưới.
//!
//! Dạng tệp (một đối tượng phẳng): mọi khoá của `DuAn` (`phien_ban`, `than`, `mat`, `toc`, `do_mac`, `clip`, `giay`,
//! `xoay_tay` [x,y,z,w], `nut_gat_tay`, `may_quay`, `cai_dat`, `co_nguoi`) + `mau` (tên mẫu gốc, có thể null) + `bam_nguon` (băm dữ liệu
//! nguồn lúc lưu, có thể null). Thiếu khoá BẮT BUỘC của `DuAn` (`phien_ban`, `than`, `mat`, `do_mac`, `giay`,
//! `xoay_tay`, `nut_gat_tay`) → lỗi; khoá TUỲ CHỌN (`toc`, `clip`, `may_quay`, `cai_dat`, `co_nguoi`, `mau`, `bam_nguon`) vắng = `None`
//! (cố ý: serde coi `Option` vắng là `None`); khoá lạ bị bỏ qua. BOM UTF-8 đầu tệp (Notepad hay thêm) được bỏ.
//!
//! Ghi an toàn: ghi đủ vào tệp tạm CÙNG thư mục, `sync_all`, rồi đổi tên đè tệp đích (đổi tên là nguyên tử trên cùng
//! ổ đĩa). Tắt ngang lúc ghi chỉ để lại tệp tạm dở (`*.tam*`), tệp cũ còn nguyên.
//! Đọc: JSON → `nang_cap` (GD-4.2) → kiểu; sai cú pháp / thiếu khoá / sai kiểu / phiên bản lạ / số không hữu hạn
//! → `LoiApp::DinhDang` (nêu dòng, cột, khoá); lỗi hệ thống tệp → `LoiApp::Tep`. Lỗi thì nơi gọi giữ dự án cũ
//! (xem `mo_vao`).
use crate::cai_dat::di_tru_khoa_cu;
use crate::kieu::{DuAn, LoiApp};
use crate::lenh::CO_NGUOI;
use crate::nang_cap::{nang_cap_theo, BangNangCap};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Đuôi tệp dự án.
pub const DUOI: &str = ".xuong.json";

/// Nội dung đầy đủ của một tệp dự án.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TepDuAn {
    #[serde(flatten)]
    pub du_an: DuAn,
    /// Tên mẫu thư viện đã dùng làm gốc (nếu có).
    #[serde(default)]
    pub mau: Option<String>,
    /// Băm dữ liệu nguồn hình người lúc lưu (để báo khi nguồn đổi).
    #[serde(default)]
    pub bam_nguon: Option<String>,
}

/// Ghi `du_an` ra `duong` an toàn (tệp tạm + đổi tên), không kèm tên mẫu / băm nguồn.
pub fn luu(du_an: &DuAn, duong: &Path) -> Result<(), LoiApp> {
    luu_tep(&TepDuAn { du_an: du_an.clone(), ..Default::default() }, duong)
}

/// Ghi cả tệp dự án ra `duong` an toàn (tệp tạm + đổi tên).
pub fn luu_tep(tep: &TepDuAn, duong: &Path) -> Result<(), LoiApp> {
    let chu = serde_json::to_string_pretty(tep).map_err(|e| LoiApp::DinhDang(format!("không ghi được JSON: {e}")))?;
    ghi_nguyen_tu(duong, chu.as_bytes())
}

/// Đọc dự án (đã nâng phiên bản qua `nang_cap`).
pub fn mo(duong: &Path) -> Result<DuAn, LoiApp> {
    mo_tep(duong).map(|t| t.du_an)
}

/// Đọc cả tệp dự án (kèm tên mẫu, băm nguồn).
pub fn mo_tep(duong: &Path) -> Result<TepDuAn, LoiApp> {
    let chu = fs::read_to_string(duong).map_err(|e| loi_tep(duong, e))?;
    tep_tu_json(&chu).map_err(|e| match e {
        LoiApp::DinhDang(s) => LoiApp::DinhDang(format!("{}: {s}", duong.display())),
        khac => khac,
    })
}

/// Mở `duong` vào `du_an`: chỉ thay khi đọc được trọn vẹn; lỗi thì `du_an` giữ nguyên.
pub fn mo_vao(du_an: &mut DuAn, duong: &Path) -> Result<(), LoiApp> {
    *du_an = mo(duong)?;
    Ok(())
}

/// Dự án → chuỗi JSON (dùng cho `luu` và thư viện mẫu).
pub fn sang_json(du_an: &DuAn) -> Result<String, LoiApp> {
    let tep = TepDuAn { du_an: du_an.clone(), ..Default::default() };
    serde_json::to_string_pretty(&tep).map_err(|e| LoiApp::DinhDang(format!("không ghi được JSON: {e}")))
}

/// Chuỗi JSON → dự án.
pub fn tu_json(s: &str) -> Result<DuAn, LoiApp> {
    tep_tu_json(s).map(|t| t.du_an)
}

/// Chuỗi JSON → tệp dự án: cú pháp → nâng phiên bản → kiểu → kiểm phiên bản + số hữu hạn.
pub fn tep_tu_json(s: &str) -> Result<TepDuAn, LoiApp> {
    tep_tu_json_theo(s, &BangNangCap::hien_tai())
}

/// Như `tep_tu_json` nhưng nâng theo `bang` (phiên bản đích `bang.dich`); dùng để thử đường nâng ở test.
pub fn tep_tu_json_theo(s: &str, bang: &BangNangCap) -> Result<TepDuAn, LoiApp> {
    let s = s.strip_prefix('\u{feff}').unwrap_or(s);
    let tho: serde_json::Value = serde_json::from_str(s).map_err(|e| LoiApp::DinhDang(format!("JSON hỏng: {e}")))?;
    if !tho.is_object() {
        return Err(LoiApp::DinhDang("tệp dự án phải là một đối tượng JSON".into()));
    }
    let mut tho = nang_cap_theo(tho, bang)?;
    di_tru_khoa_cu(&mut tho)?; // khoá cũ `@da.cach_gan` / `@vai.mo_phong` → `cai_dat`
    let tep: TepDuAn = serde_json::from_value(tho)
        .map_err(|e| LoiApp::DinhDang(format!("thiếu khoá hoặc sai kiểu: {e}")))?;
    if tep.du_an.phien_ban != bang.dich {
        let pb = tep.du_an.phien_ban;
        return Err(LoiApp::DinhDang(format!("phiên bản {pb} không đọc được (bản hiện tại {})", bang.dich)));
    }
    kiem_huu_han(&tep.du_an)?;
    Ok(tep)
}

/// Mọi số trong dự án phải hữu hạn (số quá lớn như 1e39 đọc vào f32 thành vô cực).
fn kiem_huu_han(d: &DuAn) -> Result<(), LoiApp> {
    let bang = [("than", &d.than), ("mat", &d.mat), ("nut_gat_tay", &d.nut_gat_tay)];
    for (ten, b) in bang {
        if let Some((k, _)) = b.iter().find(|(_, v)| !v.is_finite()) {
            return Err(LoiApp::DinhDang(format!("{ten}.{k}: số không hữu hạn")));
        }
    }
    if let Some((k, _)) = d.xoay_tay.iter().find(|(_, q)| !q.is_finite()) {
        return Err(LoiApp::DinhDang(format!("xoay_tay.{k}: số không hữu hạn")));
    }
    let may = d.may_quay.is_some_and(|m| m.iter().any(|v| !v.is_finite()));
    if !d.giay.is_finite() || may {
        return Err(LoiApp::DinhDang("giay/may_quay: số không hữu hạn".into()));
    }
    if !CO_NGUOI.contains(&d.co_nguoi) {
        return Err(LoiApp::DinhDang(format!("co_nguoi = {}: ngoài khoảng {CO_NGUOI:?}", d.co_nguoi)));
    }
    if !d.ngoai_hinh.hop_le() {
        return Err(LoiApp::DinhDang("ngoai_hinh: màu hoặc mức ngoài khoảng 0..1".into()));
    }
    Ok(())
}

/// Đường dẫn tệp tạm cho `duong`: cùng thư mục, tên `<tên>.tam<pid>_<số>` (không trùng giữa các lần ghi).
pub fn duong_tam(duong: &Path) -> PathBuf {
    static DEM: AtomicU64 = AtomicU64::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let mut ten = duong.file_name().map(|t| t.to_os_string()).unwrap_or_else(|| "du_an".into());
    ten.push(format!(".tam{}_{n}", std::process::id()));
    duong.with_file_name(ten)
}

/// Ghi `du_lieu` vào tệp tạm, `sync_all`, rồi đổi tên đè `duong`. Lỗi: xoá tệp tạm, tệp đích không đổi.
fn ghi_nguyen_tu(duong: &Path, du_lieu: &[u8]) -> Result<(), LoiApp> {
    let tam = duong_tam(duong);
    let kq = (|| {
        let mut f = fs::File::create(&tam)?;
        f.write_all(du_lieu)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tam, duong)
    })();
    kq.map_err(|e| {
        let _ = fs::remove_file(&tam);
        loi_tep(duong, e)
    })
}

fn loi_tep(duong: &Path, e: std::io::Error) -> LoiApp {
    LoiApp::Tep { duong: duong.display().to_string(), noi_dung: e.to_string() }
}
