//! Trait `Plugin` và kho plugin.

use std::collections::BTreeMap;

use crate::kieu::{KetQua, Loi, MoTaLenh, YeuCau};

/// Một plugin của xưởng. Cài đặt có thể là chương trình ngoài (`xuong-tien-trinh`) hoặc mã Rust viết thẳng.
pub trait Plugin: Send + Sync {
    /// tên ngắn, duy nhất, chỉ gồm chữ thường, số và `_` (vd "sculta", "humancreator")
    fn ten(&self) -> &str;
    /// một dòng nói plugin làm gì
    fn mo_ta(&self) -> &str;
    /// các lệnh plugin có
    fn lenh(&self) -> Vec<MoTaLenh>;
    /// Chạy một lệnh. Cài đặt nên gọi `MoTaLenh::kiem` trước, và chỉ trả `Ok` khi mọi file ra đã có trên đĩa.
    fn chay(&self, lenh: &str, yc: &YeuCau) -> Result<KetQua, Loi>;

    /// Tìm mô tả của một lệnh theo tên.
    fn tim_lenh(&self, lenh: &str) -> Result<MoTaLenh, Loi> {
        self.lenh()
            .into_iter()
            .find(|l| l.ten == lenh)
            .ok_or_else(|| Loi::KhongThay(format!("plugin `{}` không có lệnh `{lenh}`", self.ten())))
    }
}

/// Kho plugin: nơi duy nhất các phần khác tra plugin theo tên.
#[derive(Default)]
pub struct KhoPlugin {
    ds: BTreeMap<String, Box<dyn Plugin>>,
}

impl KhoPlugin {
    pub fn moi() -> Self {
        Self::default()
    }

    /// Thêm plugin; trùng tên thì báo lỗi (không âm thầm ghi đè).
    pub fn dang_ky(&mut self, p: Box<dyn Plugin>) -> Result<(), Loi> {
        let ten = p.ten().to_string();
        let hop_le = !ten.is_empty() && ten.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !hop_le {
            return Err(Loi::MoTaSai(format!("tên plugin `{ten}` không hợp lệ (chỉ a-z, 0-9, _)")));
        }
        if self.ds.contains_key(&ten) {
            return Err(Loi::MoTaSai(format!("plugin `{ten}` đã được đăng ký")));
        }
        self.ds.insert(ten, p);
        Ok(())
    }

    pub fn tim(&self, ten: &str) -> Result<&dyn Plugin, Loi> {
        self.ds.get(ten).map(|p| p.as_ref()).ok_or_else(|| Loi::KhongThay(format!("không có plugin `{ten}`")))
    }

    /// Mọi plugin, xếp theo tên.
    pub fn tat_ca(&self) -> Vec<&dyn Plugin> {
        self.ds.values().map(|p| p.as_ref()).collect()
    }

    /// Chạy `plugin.lenh` (vd "sculta.eval").
    pub fn chay(&self, dung: &str, yc: &YeuCau) -> Result<KetQua, Loi> {
        let (p, l) = tach_dung(dung)?;
        self.tim(p)?.chay(l, yc)
    }
}

/// Tách "plugin.lenh" thành hai phần.
pub fn tach_dung(dung: &str) -> Result<(&str, &str), Loi> {
    match dung.split_once('.') {
        Some((p, l)) if !p.is_empty() && !l.is_empty() => Ok((p, l)),
        _ => Err(Loi::YeuCauSai(format!("`{dung}` phải có dạng plugin.lenh"))),
    }
}
