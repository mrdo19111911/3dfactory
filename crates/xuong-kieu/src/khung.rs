//! Cây xương ở tư thế nghỉ (BoKhung). Hệ glTF; cột Y của ma trận nghỉ = hướng đầu→đuôi xương.

use crate::loi::LoiKieu;
use crate::ten_vrm::TenVrm;
use glam::{Mat4, Vec3};
use std::collections::HashMap;

/// Lớp xương (như `LOP` của Python): điều khiển chính / xoắn / sửa khớp / mặt / phần mềm (tóc, vải, lò xo).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LopXuong {
    #[default]
    Chinh,
    Xoan,
    Sua,
    Mat,
    Mem,
}

impl LopXuong {
    /// Tên như Python: "chinh" | "xoan" | "sua" | "mat" | "mem".
    pub fn ten(self) -> &'static str {
        match self {
            LopXuong::Chinh => "chinh",
            LopXuong::Xoan => "xoan",
            LopXuong::Sua => "sua",
            LopXuong::Mat => "mat",
            LopXuong::Mem => "mem",
        }
    }

    /// Tra ngược từ tên Python; tên lạ → None.
    pub fn tu_ten(s: &str) -> Option<LopXuong> {
        [LopXuong::Chinh, LopXuong::Xoan, LopXuong::Sua, LopXuong::Mat, LopXuong::Mem]
            .into_iter()
            .find(|l| l.ten() == s)
    }
}

/// Một xương. Bất biến: `cha < chỉ số của chính nó` (cha trước con).
#[derive(Clone, Debug, PartialEq)]
pub struct Xuong {
    pub ten: String,
    pub cha: Option<usize>,
    /// Ma trận xương → thế giới lúc nghỉ (mét): cột W = ĐẦU xương, cột Y = hướng đầu→đuôi. Không co giãn
    /// (trừ GLB lạ; khi đó dùng `BoKhung::nghich_gan`).
    pub nghi: Mat4,
    /// Độ dài đầu→đuôi (mét, ≥ 0).
    pub dai: f32,
    pub lop: LopXuong,
}

/// Bộ khung xương ở tư thế nghỉ.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoKhung {
    /// Danh sách xương, CHA TRƯỚC CON. Sửa trực tiếp thì gọi `dung_lai_tra()` sau đó.
    pub xuong: Vec<Xuong>,
    /// Xương VRM → chỉ số xương, theo thứ tự bảng VRM (KIEN_TRUC §6). Mỗi TenVrm xuất hiện tối đa một lần.
    pub ten_vrm: Vec<(TenVrm, usize)>,
    /// None = nghịch đảo của `nghi`; GLB có inverseBindMatrix khác thì giữ ở đây (dài = số xương).
    pub nghich_gan: Option<Vec<Mat4>>,
    /// Bảng tra tên → chỉ số, dựng trong `moi()`/`dung_lai_tra()`.
    tra: HashMap<String, usize>,
}

impl BoKhung {
    /// Dựng và kiểm. Từ chối: tên trùng, cha ≥ i, ten_vrm trỏ ngoài/trùng TenVrm, NaN, dai < 0.
    pub fn moi(xuong: Vec<Xuong>, ten_vrm: Vec<(TenVrm, usize)>) -> Result<Self, LoiKieu> {
        let n = xuong.len();
        let mut tra = HashMap::with_capacity(n);
        for (i, x) in xuong.iter().enumerate() {
            if tra.insert(x.ten.clone(), i).is_some() {
                return Err(LoiKieu::TenTrung(x.ten.clone()));
            }
            if let Some(c) = x.cha {
                if c >= i {
                    return Err(LoiKieu::ChaSau { xuong: i, cha: c });
                }
            }
            if !x.nghi.is_finite() || !x.dai.is_finite() {
                return Err(LoiKieu::KhongHuuHan(format!("xương {}", x.ten)));
            }
            if x.dai < 0.0 {
                return Err(LoiKieu::GiaTriAm(format!("độ dài xương {}", x.ten)));
            }
        }
        let mut da_co = Vec::with_capacity(ten_vrm.len());
        for (v, i) in &ten_vrm {
            if da_co.contains(v) {
                return Err(LoiKieu::TenVrmSai(format!("{} xuất hiện hai lần", v.ten())));
            }
            da_co.push(*v);
            if *i >= n {
                return Err(LoiKieu::ChiSoNgoai { vat: format!("ten_vrm {}", v.ten()), chi_so: *i, gioi_han: n });
            }
        }
        Ok(BoKhung { xuong, ten_vrm, nghich_gan: None, tra })
    }

    /// Khung rỗng (0 xương) — hợp lệ.
    pub fn rong() -> Self {
        BoKhung::default()
    }

    /// Gắn ma trận nghịch gắn của GLB; sai độ dài → lỗi.
    pub fn dat_nghich_gan(&mut self, m: Option<Vec<Mat4>>) -> Result<(), LoiKieu> {
        if let Some(v) = &m {
            if v.len() != self.xuong.len() {
                return Err(LoiKieu::KichThuoc { vat: "nghich_gan".into(), can: self.xuong.len(), co: v.len() });
            }
        }
        self.nghich_gan = m;
        Ok(())
    }

    /// Dựng lại bảng tra tên sau khi sửa trực tiếp `xuong`.
    pub fn dung_lai_tra(&mut self) {
        self.tra = self.xuong.iter().enumerate().map(|(i, x)| (x.ten.clone(), i)).collect();
    }

    pub fn so_xuong(&self) -> usize {
        self.xuong.len()
    }

    /// Chỉ số xương theo tên; không có → None.
    pub fn vi_tri(&self, ten: &str) -> Option<usize> {
        if self.tra.len() == self.xuong.len() {
            self.tra.get(ten).copied()
        } else {
            self.xuong.iter().position(|x| x.ten == ten)
        }
    }

    /// Chỉ số xương mang tên VRM dạng chuỗi ("hips"…); tên lạ hoặc chưa gán → None.
    pub fn vrm(&self, ten_vrm: &str) -> Option<usize> {
        TenVrm::tu_ten(ten_vrm).and_then(|t| self.vrm_xuong(t))
    }

    /// Chỉ số xương mang tên VRM `t` (chiều VRM → xương).
    pub fn vrm_xuong(&self, t: TenVrm) -> Option<usize> {
        self.ten_vrm.iter().find(|(v, _)| *v == t).map(|(_, i)| *i)
    }

    /// Tên VRM của xương `i` (chiều xương → VRM); không có → None.
    pub fn vrm_cua(&self, i: usize) -> Option<TenVrm> {
        self.ten_vrm.iter().find(|(_, j)| *j == i).map(|(t, _)| *t)
    }

    /// Đầu xương `i` lúc nghỉ (thế giới, mét).
    pub fn dau(&self, i: usize) -> Vec3 {
        self.xuong[i].nghi.w_axis.truncate()
    }

    /// Đuôi xương `i` lúc nghỉ = đầu + cột Y · dai.
    pub fn duoi(&self, i: usize) -> Vec3 {
        let x = &self.xuong[i];
        self.dau(i) + x.nghi.y_axis.truncate() * x.dai
    }

    /// Ma trận nghịch gắn của xương `i`: `nghich_gan[i]` nếu có, không thì `nghi⁻¹`.
    pub fn nghich_gan_cua(&self, i: usize) -> Mat4 {
        match &self.nghich_gan {
            Some(v) => v[i],
            None => self.xuong[i].nghi.inverse(),
        }
    }

    /// Các con trực tiếp của xương `i`, theo thứ tự chỉ số.
    pub fn con(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        self.xuong.iter().enumerate().filter(move |(_, x)| x.cha == Some(i)).map(|(j, _)| j)
    }
}

#[cfg(test)]
#[path = "khung_thu.rs"]
mod thu;
