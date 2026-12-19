//! Thao tác trên `DuAn` ngoài lệnh: chiếu dự án lên phần một mẫu thay (`tom_tat`), áp phần tóm tắt (`ap_tom_tat`).
//! Mục GD-1.1 (cùng `lenh.rs`).
//!
//! Quy ước giá trị (chung với `lenh.rs`): bảng `than`/`mat`/`nut_gat_tay` KHÔNG BAO GIỜ chứa NaN/vô cực
//! (NaN ≠ NaN sẽ làm hỏng phép so `==` của hoàn tác, và JSON không ghi được NaN — GD-4.1).
use crate::kieu::{DuAn, DuAnTomTat};
use std::collections::BTreeMap;

impl DuAn {
    /// Dự án mới, mọi tham số mặc định (= `Default`).
    pub fn moi() -> Self {
        DuAn::default()
    }

    /// Lấy giá trị HIỆN TẠI của đúng các phần mà `mau` thay (phần `None` của `mau` cũng `None` ở kết quả),
    /// để dựng `Lenh::ApMau { cu }`. Phần `Some` lấy NGUYÊN phần đó của dự án (cả bảng `than`, cả tập đồ…),
    /// nên `ap_tom_tat(tom_tat(mau))` đưa dự án về đúng từng bit.
    pub fn tom_tat(&self, mau: &DuAnTomTat) -> DuAnTomTat {
        DuAnTomTat {
            than: mau.than.as_ref().map(|_| self.than.clone()),
            mat: mau.mat.as_ref().map(|_| self.mat.clone()),
            toc: mau.toc.as_ref().map(|_| self.toc.clone()),
            do_mac: mau.do_mac.as_ref().map(|_| self.do_mac.clone()),
            clip: mau.clip.as_ref().map(|_| self.clip.clone()),
        }
    }

    /// Ghi các phần `Some` của `tt` vào dự án: phần đó được THAY CẢ (không trộn với giá trị cũ).
    /// Mục có giá trị NaN/vô cực trong `than`/`mat` bị bỏ (khoá đó coi như "chưa có" = mặc định của thanh).
    pub fn ap_tom_tat(&mut self, tt: &DuAnTomTat) {
        if let Some(m) = &tt.than {
            self.than = loc_huu_han(m);
        }
        if let Some(m) = &tt.mat {
            self.mat = loc_huu_han(m);
        }
        if let Some(t) = &tt.toc {
            self.toc = t.clone();
        }
        if let Some(s) = &tt.do_mac {
            self.do_mac = s.clone();
        }
        if let Some(c) = &tt.clip {
            self.clip = c.clone();
        }
    }
}

/// Chép bảng, bỏ mục không hữu hạn.
fn loc_huu_han(m: &BTreeMap<String, f32>) -> BTreeMap<String, f32> {
    m.iter().filter(|(_, v)| v.is_finite()).map(|(k, v)| (k.clone(), *v)).collect()
}
