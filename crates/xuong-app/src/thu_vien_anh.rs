//! Ảnh nhỏ của thư viện mẫu (GD-5.1): chụp bằng `xuong_ve::ve_ngoai` (không cửa sổ) từ một `UngDung` bất kỳ,
//! ghi PNG (nguyên tử: tệp tạm + đổi tên) cạnh tệp mẫu; nạp LƯỜI khi bảng cần hiển thị, mỗi ảnh giải mã một lần.
//!
//! Giải mã PNG do nơi gọi đưa vào (`giai_ma`): `xuong-app` không phụ thuộc thẳng `xuong-anh`; app ghép
//! `xuong_anh::png::doc_png` vào đây (test dùng bộ giải mã giả).
use crate::kieu::{DuAn, LoiApp};
use crate::loi::NhatKy;
use crate::tep;
use crate::thu_vien::{xem, Mau};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use xuong_bang::kieu::{AnhRgba8, XemThuVien};
use xuong_ve::kieu::{MayQuay, UngDung};

/// Bộ giải mã ảnh: byte tệp → ảnh.
pub type GiaiMa<'a> = &'a dyn Fn(&[u8]) -> Result<AnhRgba8, String>;

/// Đường ảnh nhỏ của mẫu: cạnh tệp mẫu, đuôi `.png` (`a.json` → `a.png`).
pub fn duong_anh(mau: &Mau) -> PathBuf {
    mau.duong.with_extension("png")
}

/// Chạy một khung của `u`, vẽ ngoài màn hình `co × co` (máy quay mặc định; cảnh tự đòi vừa khung nếu muốn),
/// ghi PNG cạnh tệp mẫu và đặt `mau.anh`. Trả ảnh đã chụp. Ghi đè ảnh cũ (nguyên tử).
pub fn chup_anh_nho(u: &mut dyn UngDung, mau: &mut Mau, co: u32) -> Result<AnhRgba8, LoiApp> {
    let dich = duong_anh(mau);
    let loi = |s: String| LoiApp::Tep { duong: dich.display().to_string(), noi_dung: s };
    let anh = xuong_ve::ve_ngoai(u, co, co, &MayQuay::default(), 1.0 / 60.0).map_err(loi)?;
    let tam = tep::duong_tam(&dich);
    let kq = xuong_ve::chup_lon::ghi_png(&anh, &tam).and_then(|_| fs::rename(&tam, &dich).map_err(|e| e.to_string()));
    xuong_nhat_ky::buoc!("tep", "ảnh nhỏ mẫu → {} (ghi đè ảnh cũ nếu có): {kq:?}", dich.display());
    if let Err(e) = kq {
        let _ = fs::remove_file(&tam);
        return Err(loi(e));
    }
    mau.anh = Some(dich);
    Ok(anh)
}

/// Bộ nhớ đệm ảnh nhỏ đã giải mã, theo đường dẫn. Ảnh hỏng/thiếu nhớ là `None` (không thử lại, ghi nhật ký
/// một lần) cho tới khi `quen`.
#[derive(Clone, Debug, Default)]
pub struct KhoAnhNho {
    da_nap: HashMap<PathBuf, Option<AnhRgba8>>,
    /// Số lần đã đọc đĩa + giải mã (để kiểm nạp lười).
    pub so_lan_giai_ma: usize,
}

impl KhoAnhNho {
    /// Ảnh ở `duong`: lần đầu đọc + giải mã, các lần sau lấy từ đệm.
    pub fn lay(&mut self, duong: &Path, giai_ma: GiaiMa, nhat_ky: &mut NhatKy) -> Option<&AnhRgba8> {
        if !self.da_nap.contains_key(duong) {
            self.so_lan_giai_ma += 1;
            let kq = fs::read(duong).map_err(|e| e.to_string()).and_then(|b| giai_ma(&b));
            let anh = kq
                .map_err(|e| nhat_ky.ghi(&LoiApp::Tep { duong: duong.display().to_string(), noi_dung: format!("ảnh nhỏ: {e}") }))
                .ok();
            self.da_nap.insert(duong.to_path_buf(), anh);
        }
        self.da_nap.get(duong).and_then(Option::as_ref)
    }

    /// Bỏ ảnh `duong` khỏi đệm (vd. sau khi chụp lại).
    pub fn quen(&mut self, duong: &Path) {
        self.da_nap.remove(duong);
    }
}

/// Như `thu_vien::xem` nhưng kèm ảnh nhỏ (nạp lười qua `kho`).
pub fn xem_kem_anh(mau: &[Mau], du_an: &DuAn, kho: &mut KhoAnhNho, giai_ma: GiaiMa, nhat_ky: &mut NhatKy) -> XemThuVien {
    let mut x = xem(mau, du_an);
    for (mx, m) in x.mau.iter_mut().zip(mau) {
        if let Some(d) = &m.anh {
            mx.anh_nho = kho.lay(d, giai_ma, nhat_ky).cloned();
        }
    }
    x
}
