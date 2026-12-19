//! LBS theo da CSR (không giới hạn số xương/đỉnh), bản nhanh port từ `xuong-xem/src/da.rs`: trộn 4 cột ma trận
//! theo trọng số rồi nhân MỘT lần cho mỗi đỉnh, không cấp phát mỗi khung. Thứ tự phép tính giữ đúng bản xem
//! cũ (cộng dồn cột từ 0, rồi `c0·x + c1·y + c2·z + c3` từ trái sang phải) nên kết quả trùng bản cũ từng bit.
//! Kèm đường đủ một khung `gan_tu_the`: cộng nút gạt → ma trận thế giới → ma trận da → gắn da.

use xuong_kieu::kieu::{ma_tran_da, nghi_cuc_bo, BoKhung, Da, GanDa, Mat4, NhanVat, Trs, TuThe, Vec3};

/// Gắn da LBS. Giữ bản sao da CSR của nhân vật sau `chuan_bi` (không có da → mọi đỉnh đứng yên).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GanLbs {
    pub da: Da,
}

impl GanDa for GanLbs {
    fn chuan_bi(&mut self, nv: &NhanVat) {
        self.da = nv.da.clone().unwrap_or_default();
    }

    fn gan(&self, ma_tran_da: &[Mat4], dinh_nghi: &[Vec3], ra: &mut [Vec3]) {
        lbs_csr(&self.da, ma_tran_da, dinh_nghi, ra);
    }
}

/// ra[i] = (Σ_j w_ij · M[x_ij]) · dinh[i]. Đỉnh có hàng da rỗng (hoặc vượt số hàng của da, hoặc mọi xương
/// trỏ ngoài `ma_tran_da`) giữ nguyên. Cần `ra.len() == dinh.len()`. Không cấp phát.
pub fn lbs_csr(da: &Da, ma_tran_da: &[Mat4], dinh: &[Vec3], ra: &mut [Vec3]) {
    lbs_khoi(da, ma_tran_da, dinh, 0, ra);
}

/// Như `lbs_csr` nhưng chỉ cho khối đỉnh `[dau, dau + ra.len())` (để chia luồng): `ra[k]` ↔ đỉnh `dau + k`.
/// Mỗi đỉnh tính độc lập, cùng một dãy phép tính dù khối chia thế nào → kết quả không phụ thuộc cách chia.
pub fn lbs_khoi(da: &Da, ma_tran_da: &[Mat4], dinh: &[Vec3], dau: usize, ra: &mut [Vec3]) {
    let n_da = da.so_dinh();
    let dinh = &dinh[dau..dau + ra.len()];
    for (k, (r, &p)) in ra.iter_mut().zip(dinh).enumerate() {
        *r = p;
        let i = dau + k;
        if i >= n_da {
            continue;
        }
        let (a, b) = (da.con_tro[i] as usize, da.con_tro[i + 1] as usize);
        let (Some(xs), Some(ws)) = (da.xuong.get(a..b), da.trong_so.get(a..b)) else { continue };
        // Bốn cột Vec4 (SIMD); làn w bị bỏ ở cuối. Phép tính trên x, y, z giống hệt bản Vec3A của xem.
        let (mut c0, mut c1, mut c2, mut c3) = (glam::Vec4::ZERO, glam::Vec4::ZERO, glam::Vec4::ZERO, glam::Vec4::ZERO);
        let mut co = false;
        for (&x, &w) in xs.iter().zip(ws) {
            let Some(m) = ma_tran_da.get(x as usize) else { continue };
            c0 += m.x_axis * w;
            c1 += m.y_axis * w;
            c2 += m.z_axis * w;
            c3 += m.w_axis * w;
            co = true;
        }
        if co {
            *r = (c0 * p.x + c1 * p.y + c2 * p.z + c3).truncate();
        }
    }
}

/// Bộ nhớ dùng lại giữa các khung của `gan_tu_the` (đọc được sau mỗi lần gọi, vd để vẽ xương).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoDemLbs {
    /// Ma trận xương → thế giới của tư thế vừa tính.
    pub the_gioi: Vec<Mat4>,
    /// Ma trận da (`dong_hoc::ma_tran_da`).
    pub ma_tran_da: Vec<Mat4>,
    /// Lưới nghỉ đã cộng nút gạt.
    pub dinh: Vec<Vec3>,
}

/// Lưới nghỉ cộng nút gạt (như bản xem): `ra = nv.dinh + Σ w_h · delta_h` (thưa). Nút gạt bằng 0, thiếu trong
/// `gia_tri`, hoặc chỉ số đỉnh ngoài lưới thì bỏ qua (không panic).
pub fn cong_hinh(nv: &NhanVat, gia_tri: &[f32], ra: &mut Vec<Vec3>) {
    ra.clear();
    ra.extend_from_slice(&nv.dinh);
    for (h, &w) in nv.hinh.iter().zip(gia_tri) {
        if w == 0.0 {
            continue;
        }
        for (&i, &d) in h.chi_so.iter().zip(&h.delta) {
            if let Some(p) = ra.get_mut(i as usize) {
                *p += d * w;
            }
        }
    }
}

/// Ma trận thế giới mỗi xương; xương thiếu trong `tt.cuc_bo` lấy TRS nghỉ (`nghi_cuc_bo`, chỉ tính khi thiếu).
/// Đủ xương thì trùng `xuong_kieu::dong_hoc::the_gioi`.
pub fn the_gioi_du(k: &BoKhung, tt: &TuThe, ra: &mut Vec<Mat4>) {
    let nghi: Vec<Trs> = if tt.cuc_bo.len() < k.so_xuong() { nghi_cuc_bo(k) } else { Vec::new() };
    ra.clear();
    for (i, x) in k.xuong.iter().enumerate() {
        let l = tt.cuc_bo.get(i).unwrap_or_else(|| &nghi[i]).ma_tran();
        let w = match x.cha.and_then(|c| ra.get(c)) {
            Some(cha) => *cha * l,
            None => l,
        };
        ra.push(w);
    }
}

/// Lưới ở tư thế `tt`: cộng nút gạt → thế giới → ma trận da → LBS. Không da hoặc không xương → chỉ cộng nút
/// gạt. `ra` và `bd` dùng lại giữa các khung (không cấp phát khi đã đủ dung lượng).
pub fn gan_tu_the(nv: &NhanVat, tt: &TuThe, bd: &mut BoDemLbs, ra: &mut Vec<Vec3>) {
    cong_hinh(nv, &tt.hinh, &mut bd.dinh);
    ra.clear();
    ra.extend_from_slice(&bd.dinh);
    let Some(da) = nv.da.as_ref().filter(|_| nv.khung.so_xuong() > 0) else { return };
    the_gioi_du(&nv.khung, tt, &mut bd.the_gioi);
    ma_tran_da(&nv.khung, &bd.the_gioi, &mut bd.ma_tran_da);
    lbs_csr(da, &bd.ma_tran_da, &bd.dinh, ra);
}
