//! Collider cục bộ xương → thế giới theo ma trận xương mỗi khung (TOC-1.3), và phần GỘP dùng chung:
//! đo/đẩy qua một hình bất kỳ, `day_ra` theo nhóm, `TruongKc` cho cả bộ. Chủ file: TOC-1.3.

use crate::cau::{day_khoi_cau, kc_cau};
use crate::kieu::{BoVaCham, Cau, HinhVaCham, Mat4, TruongKc, VaChamTheGioi, Vec3, VienNang, KC_XA};
use crate::vien_nang::{day_khoi_vien_nang, kc_vien_nang};

/// Tỉ lệ co giãn của xương dùng để nhân bán kính: độ dài LỚN NHẤT của ba cột X/Y/Z của `m` (an toàn: không
/// làm collider nhỏ đi khi co giãn không đều). Ma trận không co giãn → 1.
pub fn ti_le_xuong(m: &Mat4) -> f32 {
    let sx = m.x_axis.truncate().length();
    let sy = m.y_axis.truncate().length();
    let sz = m.z_axis.truncate().length();
    sx.max(sy).max(sz)
}

/// Một hình hệ xương → hệ thế giới: điểm (tâm, a, b) nhân `m` như điểm; `r *= ti_le_xuong(m)`;
/// trường `xuong` giữ nguyên.
pub fn hinh_ra_the_gioi(h: &HinhVaCham, m: &Mat4) -> HinhVaCham {
    let s = ti_le_xuong(m);
    match h {
        HinhVaCham::Cau(c) => {
            HinhVaCham::Cau(Cau { xuong: c.xuong, tam: m.transform_point3(c.tam), r: c.r * s })
        }
        HinhVaCham::VienNang(v) => HinhVaCham::VienNang(VienNang {
            xuong: v.xuong,
            a: m.transform_point3(v.a),
            b: m.transform_point3(v.b),
            r: v.r * s,
        }),
    }
}

/// Chỉ số xương của một hình.
fn xuong_cua(h: &HinhVaCham) -> u32 {
    match h {
        HinhVaCham::Cau(c) => c.xuong,
        HinhVaCham::VienNang(v) => v.xuong,
    }
}

/// Ghi bộ collider thế giới vào `ra` (tái dùng bộ nhớ, không cấp phát mỗi khung khi cỡ không đổi).
/// `mt[i]` = ma trận xương → thế giới của xương i ở tư thế hiện tại (đủ dài cho mọi `xuong` trong `bo`).
/// Xương ngoài phạm vi `mt` (vi phạm điều kiện trên) → dùng ma trận đơn vị thay vì panic; muốn BIẾT có
/// lỗi dữ liệu đó thì gọi `ra_the_gioi_vao_dem` (trả số hình bị) hoặc `ra_the_gioi_kiem` (trả `Err`).
pub fn ra_the_gioi_vao(bo: &BoVaCham, mt: &[Mat4], ra: &mut VaChamTheGioi) {
    ra_the_gioi_vao_dem(bo, mt, ra);
}

/// Như `ra_the_gioi_vao` và trả số hình có chỉ số xương ngoài phạm vi `mt` (đã dùng ma trận đơn vị).
pub fn ra_the_gioi_vao_dem(bo: &BoVaCham, mt: &[Mat4], ra: &mut VaChamTheGioi) -> usize {
    let mut ngoai = 0;
    ra.hinh.clear();
    ra.hinh.extend(bo.hinh.iter().map(|h| {
        let m = mt.get(xuong_cua(h) as usize).unwrap_or_else(|| {
            ngoai += 1;
            &Mat4::IDENTITY
        });
        hinh_ra_the_gioi(h, m)
    }));
    ra.nhom.truncate(bo.nhom.len());
    ra.nhom.resize_with(bo.nhom.len(), Vec::new);
    for (dich, (_, nguon)) in ra.nhom.iter_mut().zip(&bo.nhom) {
        dich.clear();
        dich.extend_from_slice(nguon);
    }
    ngoai
}

/// Bản trả giá trị của `ra_the_gioi_vao`.
pub fn ra_the_gioi(bo: &BoVaCham, mt: &[Mat4]) -> VaChamTheGioi {
    let mut ra = VaChamTheGioi::default();
    ra_the_gioi_vao(bo, mt, &mut ra);
    ra
}

/// Bản có kiểm của `ra_the_gioi`: có hình trỏ xương ngoài phạm vi `mt` → `Err(số hình đó)`.
pub fn ra_the_gioi_kiem(bo: &BoVaCham, mt: &[Mat4]) -> Result<VaChamTheGioi, usize> {
    let mut ra = VaChamTheGioi::default();
    match ra_the_gioi_vao_dem(bo, mt, &mut ra) {
        0 => Ok(ra),
        n => Err(n),
    }
}

/// Khoảng cách có dấu + pháp tuyến tới một hình (đã ở hệ thế giới).
pub fn kc_hinh(p: Vec3, h: &HinhVaCham) -> (f32, Vec3) {
    match h {
        HinhVaCham::Cau(c) => kc_cau(p, c),
        HinhVaCham::VienNang(v) => kc_vien_nang(p, v),
    }
}

/// Đẩy điểm bán kính `r_hat` ra khỏi một hình (đã ở hệ thế giới).
pub fn day_khoi_hinh(p: Vec3, r_hat: f32, h: &HinhVaCham) -> Vec3 {
    match h {
        HinhVaCham::Cau(c) => day_khoi_cau(p, r_hat, c),
        HinhVaCham::VienNang(v) => day_khoi_vien_nang(p, r_hat, v),
    }
}

/// Trần số lượt đẩy của `day_ra` / `day_ra_dem`.
pub const SO_LUOT_DAY_TOI_DA: u32 = 8;
/// Dung sai "đã ra ngoài": kc(hình) − r_hat ≥ −DUNG_SAI_DAY.
pub const DUNG_SAI_DAY: f32 = 1e-6;

/// Các hình thuộc các nhóm `nhom`, theo thứ tự nhóm rồi thứ tự hình (chỉ số ngoài phạm vi bị bỏ qua).
fn hinh_cua_nhom<'a>(vc: &'a VaChamTheGioi, nhom: &'a [u32]) -> impl Iterator<Item = &'a HinhVaCham> + 'a {
    nhom.iter()
        .filter_map(|&g| vc.nhom.get(g as usize))
        .flat_map(|ds| ds.iter().filter_map(|&i| vc.hinh.get(i as usize)))
}

/// Đẩy như `day_ra` và trả kèm `(điểm, số lượt có đẩy, còn trong)`. Mỗi lượt đẩy lần lượt khỏi mọi hình
/// của các nhóm (thứ tự cố định → xác định từng bit, như three-vrm); lặp cho tới khi điểm ở ngoài MỌI
/// hình (dung sai `DUNG_SAI_DAY`) hoặc đủ `SO_LUOT_DAY_TOI_DA` lượt. Lượt đầu không đẩy gì → trả nguyên
/// bit `p`, số lượt 0. `con_trong` = sau lượt cuối điểm vẫn trong ít nhất một hình (ca không thoát được,
/// ví dụ điểm đúng trên trục nối hai cầu giao nhau: bị đẩy qua lại). `nhom` rỗng = không va chạm.
pub fn day_ra_dem(p: Vec3, r_hat: f32, vc: &VaChamTheGioi, nhom: &[u32]) -> (Vec3, u32, bool) {
    let mut q = p;
    for luot in 1..=SO_LUOT_DAY_TOI_DA {
        let mut doi = false;
        for h in hinh_cua_nhom(vc, nhom) {
            let m = day_khoi_hinh(q, r_hat, h);
            doi |= m != q;
            q = m;
        }
        if !doi {
            return (q, luot - 1, false);
        }
        if !con_trong(q, r_hat, vc, nhom) {
            return (q, luot, false);
        }
    }
    (q, SO_LUOT_DAY_TOI_DA, true)
}

/// Điểm còn trong (quá dung sai) ít nhất một hình của các nhóm.
fn con_trong(q: Vec3, r_hat: f32, vc: &VaChamTheGioi, nhom: &[u32]) -> bool {
    hinh_cua_nhom(vc, nhom).any(|h| kc_hinh(q, h).0 - r_hat < -DUNG_SAI_DAY)
}

/// Đẩy điểm bán kính `r_hat` ra khỏi mọi hình thuộc các nhóm `nhom` (chỉ số vào `vc.nhom`): lặp các lượt
/// như three-vrm cho tới khi ra ngoài mọi hình hoặc chạm trần lượt — xem `day_ra_dem`. `nhom` rỗng = không
/// va chạm (đúng VRM: spring không khai colliderGroups thì không va chạm).
/// Hàm này BỎ cờ "còn kẹt" (điểm vẫn trong hình sau `SO_LUOT_DAY_TOI_DA` lượt, ca collider chồng nhau):
/// nơi gọi cần biết/xử lý ca kẹt (TOC-2.4 lò xo, VAI-1.6 vải) phải dùng `day_ra_dem` và đọc phần tử thứ ba.
pub fn day_ra(p: Vec3, r_hat: f32, vc: &VaChamTheGioi, nhom: &[u32]) -> Vec3 {
    day_ra_dem(p, r_hat, vc, nhom).0
}

impl TruongKc for HinhVaCham {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        kc_hinh(p, self)
    }
}

/// Khoảng cách nhỏ nhất qua MỌI hình (không xét nhóm); hoà thì giữ hình đứng trước. Rỗng → `(KC_XA, +Y)`.
impl TruongKc for VaChamTheGioi {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        let mut tot = (KC_XA, Vec3::Y);
        for h in &self.hinh {
            let k = kc_hinh(p, h);
            if k.0 < tot.0 {
                tot = k;
            }
        }
        tot
    }
}
