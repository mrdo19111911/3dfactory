//! Khe hai môi theo cột 1 mm (x khung miệng) + luật BỎ CỘT trong vùng lưới nghỉ đã cài sẵn (Điều 1 (i)):
//! cột [k, k + 1) mm bị bỏ nếu điểm giao của MỘT cặp cạnh–tam giác cắt sẵn ở lưới nghỉ (kiểu nhãn lẫn không nhãn)
//! có x trong [k − R, k + 1 + R), R = `R_BO` × rộng miệng (rộng = khoảng cách hai khoé). Không x cứng.
#![allow(dead_code, unused_imports)] // module đo dùng chung qua #[path]/mod: mỗi test chỉ dùng một phần

use super::{gan_mat, Cap, DoCat};
use std::collections::{BTreeMap, HashMap};
use xuong_kieu::kieu::Vec3;
use xuong_mat_vung::moi_ep_cat::cat_canh;

/// Bán kính nới mỗi bên của luật bỏ cột (phần rộng miệng). Giữ đúng 0,02 (quyết định người dùng).
pub const R_BO: f32 = 0.02;
/// Cảnh báo (in, không hỏng) khi tỉ lệ cột bị bỏ vượt mức này.
pub const BO_CANH_BAO: f32 = 0.5;

/// Kết quả khe theo cột: (cột mm, khe m, bị bỏ?) + tổng hợp.
#[derive(Debug, Default, Clone)]
pub struct KheCot {
    pub cot: Vec<(i32, f32, bool)>,
}

impl KheCot {
    /// Khe lớn nhất các cột GIỮ (m); 0 nếu không còn cột.
    pub fn giu(&self) -> f32 {
        self.cot.iter().filter(|c| !c.2).map(|c| c.1).fold(0.0, f32::max)
    }
    /// Khe lớn nhất các cột BỊ BỎ (m), chỉ để tra.
    pub fn bo(&self) -> f32 {
        self.cot.iter().filter(|c| c.2).map(|c| c.1).fold(0.0, f32::max)
    }
    /// Tỉ lệ cột bị bỏ.
    pub fn ti_le_bo(&self) -> f32 {
        self.cot.iter().filter(|c| c.2).count() as f32 / self.cot.len().max(1) as f32
    }
    /// Một dòng tra: tỉ lệ bỏ, max giữ/bỏ, từng cột (* = bị bỏ), cảnh báo khi bỏ > 50 %.
    pub fn dong(&self) -> String {
        let bo = self.cot.iter().filter(|c| c.2).count();
        let canh = if self.ti_le_bo() > BO_CANH_BAO { " CẢNH BÁO: bỏ > 50 % cột" } else { "" };
        let cot: Vec<String> = self.cot.iter().map(|c| format!("{}:{:.3}{}", c.0, c.1 * 1e3, if c.2 { "*" } else { "" })).collect();
        format!("giữ {:.3} mm, bỏ {bo}/{} cột ({:.0} %, khe cột bỏ max {:.3} mm){canh} | {}", self.giu() * 1e3, self.cot.len(), 100.0 * self.ti_le_bo(), self.bo() * 1e3, cot.join(" "))
    }
}

/// Điểm giao của cạnh [pa, pb] với tam giác (None nếu không cắt).
fn diem_cat(pa: Vec3, pb: Vec3, q: [Vec3; 3]) -> Option<Vec3> {
    cat_canh(pa, pb, q)?;
    let n = (q[1] - q[0]).cross(q[2] - q[0]);
    let mau = (pb - pa).dot(n);
    (mau.abs() > 1e-30).then(|| pa + (pb - pa) * ((q[0] - pa).dot(n) / mau).clamp(0.0, 1.0))
}

impl DoCat {
    /// x khung (m) các điểm giao của cặp cắt sẵn ở lưới nghỉ (cả hai kiểu).
    pub(super) fn tinh_x_cai(&self, cap: &[&HashMap<Cap, f32>]) -> Vec<f32> {
        let q = |i: u32| self.nghi[i as usize];
        cap.iter().flat_map(|m| m.keys()).filter_map(|&(a, b, t, _)| diem_cat(q(a), q(b), t.map(q))).map(|p| (p - self.tam).dot(self.truc[0])).collect()
    }

    /// Cột [k, k + 1) mm bị bỏ theo luật (xem đầu tệp).
    pub fn cot_bo(&self, k: i32) -> bool {
        let r = R_BO * 2.0 * self.nua_rong * 1e3;
        self.x_cai.iter().any(|&x| (k as f32 - r..(k + 1) as f32 + r).contains(&(x * 1e3)))
    }

    /// Khe theo cột 1 mm: mỗi cột min khoảng cách đỉnh `gan0` (u ∈ [ua, ub)) tới mặt môi kia.
    pub fn khe_cot(&self, p: &[Vec3], ua: f32, ub: f32) -> KheCot {
        let mut cot: BTreeMap<i32, f32> = BTreeMap::new();
        for i in (0..p.len()).filter(|&i| self.gan0[i] && (ua..ub).contains(&self.u(i))) {
            let d = gan_mat(p[i], &self.tam_moi[2 - self.nhan[i] as usize], p);
            let k = ((self.nghi[i] - self.tam).dot(self.truc[0]) * 1e3).floor() as i32;
            let e = cot.entry(k).or_insert(f32::INFINITY);
            *e = e.min(d);
        }
        KheCot { cot: cot.into_iter().filter(|c| c.1.is_finite()).map(|(k, d)| (k, d, self.cot_bo(k))).collect() }
    }

    /// Khe (m) đã chấm: max các cột GIỮ theo luật bỏ cột.
    pub fn khe(&self, p: &[Vec3], ua: f32, ub: f32) -> f32 {
        self.khe_cot(p, ua, ub).giu()
    }
}
