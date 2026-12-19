//! Xuất ra tệp MỚI trong một thư mục, an toàn khi nhiều app/tiến trình cùng bấm cùng lúc: dựng byte MỘT lần, chọn tên chưa
//! có, ghi KHÔNG đè (liên kết cứng); nếu tên bị chiếm giữa chừng thì thử tên kế (`_2`, `_3`…), có trần số lần thử.
use super::xuat::{ghi_tep_loai, xuat_byte_voi, CachXuat};
use crate::ung_dung_xuat::duong_xuat_moi;
use std::path::{Path, PathBuf};
use xuong_kieu::kieu::{ChuyenDong, NhanVat};
use xuong_xuat::kieu::KetQuaXuat;

/// Số lần thử tối đa khi tên liên tục bị chiếm trước.
pub const TRAN_THU: u32 = 64;

/// Xuất `nv` (+ `cd`) bằng bộ `dang` ("glb" | "vrm") thành `<goc>[_n].<dang>` trong `thu_muc`. Trả (đường dẫn đã ghi, kết quả).
pub fn xuat_tep_moi(thu_muc: &Path, goc: &str, dang: &str, nv: &NhanVat, cd: &[ChuyenDong], cach: &CachXuat) -> Result<(PathBuf, KetQuaXuat), String> {
    let kq = xuat_byte_voi(cach.dang.as_deref().unwrap_or(dang), nv, cd, None, cach.k)?;
    for _ in 0..TRAN_THU {
        let duong = duong_xuat_moi(thu_muc, goc, dang).ok_or("hết tên xuất không trùng")?;
        match ghi_tep_loai(&duong, &kq.byte, false) {
            Ok(()) => return Ok((duong, kq)),
            Err(e) if e.trung => continue, // bị chiếm giữa chừng: chọn lại tên kế
            Err(e) => return Err(e.noi_dung),
        }
    }
    Err(format!("tên xuất liên tục bị chiếm sau {TRAN_THU} lần thử trong {}", thu_muc.display()))
}
