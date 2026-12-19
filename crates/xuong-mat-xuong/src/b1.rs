//! Luật chặn B1 (MAT-7.3): đo LBS của da toàn thân (thân + xương mặt) khi xoay đầu × há hàm, so với biến đổi CỨNG
//! `head∘ham`. Đầu xoay quanh khớp `head` của thân theo trục CỦA ĐẦU (ma trận nghỉ thế giới `nghi_dau`); hàm xoay
//! quanh đầu xương `jaw` theo trục x của đầu (há = cằm đi xuống). Xương mặt thuộc cây con `jaw` (theo `cha`) đi theo
//! head∘ham, xương mặt khác theo head; xương thân: `head` xoay, mọi xương thân khác đứng yên (cổ không theo).
//! Một đỉnh đi đúng cứng ⇔ mọi trọng số của nó nằm trên xương cùng một nhóm (cùng head∘ham, hoặc cùng head khi
//! hàm không há); trọng số cổ hoặc trộn hàm/đầu làm đỉnh lệch.

use crate::cay::HAM;
use crate::kieu::{Da, LoiMat, Vec3, XuongMat, KHONG_CHA};
use glam::{Mat4, Quat};

/// Một tư thế thử: xoay đầu (trong hệ trục của đầu) + góc há hàm (rad, ≥ 0).
#[derive(Clone, Debug, PartialEq)]
pub struct TuTheB1 {
    pub ten: String,
    pub xoay_dau: Quat,
    pub goc_ham: f32,
}

/// Đầu vào đo B1. Da: chỉ số `< so_than` = xương thân, `so_than + b` = `xuong[b]` (như `DaMat::da`).
pub struct VaoB1<'a> {
    pub dinh: &'a [Vec3],
    pub da: &'a Da,
    pub so_than: usize,
    /// Chỉ số xương thân `head`.
    pub dau: usize,
    /// Ma trận nghỉ thế giới của `head` (gốc = khớp đầu, trục = trục đầu).
    pub nghi_dau: Mat4,
    pub xuong: &'a [XuongMat],
}

/// Tư thế chuẩn MAT-7.3: cúi 35°, ngửa 30°, nghiêng 20° (hai bên), xoay 45° (hai bên); mỗi tư thế × há {0; `goc_ham`}.
/// Trục đầu (glTF): x sang trái nhân vật, y lên, z ra trước; cúi = +x (mặt đi xuống).
pub fn tu_the_chuan(goc_ham: f32) -> Vec<TuTheB1> {
    let d = |g: f32| g.to_radians();
    let dau = [
        ("cúi 35°", Quat::from_rotation_x(d(35.0))),
        ("ngửa 30°", Quat::from_rotation_x(-d(30.0))),
        ("nghiêng 20° L", Quat::from_rotation_z(d(20.0))),
        ("nghiêng 20° R", Quat::from_rotation_z(-d(20.0))),
        ("xoay 45° L", Quat::from_rotation_y(d(45.0))),
        ("xoay 45° R", Quat::from_rotation_y(-d(45.0))),
    ];
    let mut ra = Vec::new();
    for (ten, q) in dau {
        for g in [0.0, goc_ham] {
            ra.push(TuTheB1 { ten: format!("{ten} × há {:.1}°", g.to_degrees()), xoay_dau: q, goc_ham: g });
        }
    }
    ra
}

/// Xương thuộc cây con `jaw` (gồm `jaw`) theo `cha`. Cha hỏng/vòng: dừng sau số xương bước, coi như không thuộc.
pub fn cay_con_ham(xuong: &[XuongMat]) -> Vec<bool> {
    let theo = |mut b: usize| {
        for _ in 0..=xuong.len() {
            if xuong[b].ten == HAM {
                return true;
            }
            match xuong[b].cha {
                c if c == KHONG_CHA || c as usize >= xuong.len() => return false,
                c => b = c as usize,
            }
        }
        false
    };
    (0..xuong.len()).map(theo).collect()
}

/// Ma trận da từng xương (thân rồi mặt) + biến đổi cứng head∘ham của tư thế.
pub fn ma_tran_da(vao: &VaoB1, tt: &TuTheB1) -> Result<(Vec<Mat4>, Mat4), LoiMat> {
    let jaw = vao.xuong.iter().position(|x| x.ten == HAM).ok_or_else(|| LoiMat::ThieuDuLieu(format!("xương `{HAM}`")))?;
    if vao.dau >= vao.so_than {
        return Err(LoiMat::KichThuoc { vat: "chỉ số head".into(), can: vao.so_than, co: vao.dau });
    }
    vao.xuong[jaw].dau.kiem(vao.dinh.len())?;
    let h = vao.nghi_dau * Mat4::from_quat(tt.xoay_dau) * vao.nghi_dau.inverse();
    let p = vao.xuong[jaw].dau.vi_tri(vao.dinh);
    let truc = vao.nghi_dau.x_axis.truncate().normalize();
    let j = Mat4::from_translation(p) * Mat4::from_axis_angle(truc, tt.goc_ham) * Mat4::from_translation(-p);
    let hj = h * j;
    let ham = cay_con_ham(vao.xuong);
    let mut m: Vec<Mat4> = (0..vao.so_than).map(|b| if b == vao.dau { h } else { Mat4::IDENTITY }).collect();
    m.extend(ham.iter().map(|&t| if t { hj } else { h }));
    Ok((m, hj))
}

/// Lệch (m) giữa LBS và biến đổi cứng head∘ham ở các đỉnh `tap`.
pub fn lech_cung(vao: &VaoB1, tt: &TuTheB1, tap: &[u32]) -> Result<Vec<f32>, LoiMat> {
    let (m, cung) = ma_tran_da(vao, tt)?;
    let mut ra = Vec::with_capacity(tap.len());
    for &i in tap {
        let i = i as usize;
        if i >= vao.dinh.len() || i >= vao.da.so_dinh() {
            return Err(LoiMat::KichThuoc { vat: "đỉnh B1".into(), can: vao.dinh.len().min(vao.da.so_dinh()), co: i });
        }
        let v = vao.dinh[i];
        let (x, w) = vao.da.hang(i);
        let mut s = Vec3::ZERO;
        for (&b, &wb) in x.iter().zip(w) {
            let mb = m.get(b as usize).ok_or_else(|| LoiMat::KichThuoc { vat: "xương da".into(), can: m.len(), co: b as usize })?;
            s += wb * mb.transform_point3(v);
        }
        ra.push((s - cung.transform_point3(v)).length());
    }
    Ok(ra)
}

/// y trong hệ đầu ở tư thế nghỉ.
pub fn y_he_dau(nghi_dau: &Mat4, p: Vec3) -> f32 {
    nghi_dau.inverse().transform_point3(p).y
}

/// y (hệ đầu, nghỉ) cao nhất của đỉnh có trọng số xương thân `co` > 0; None nếu không đỉnh nào.
pub fn y_co_cao_nhat(vao: &VaoB1, co: usize) -> Option<f32> {
    let nghich = vao.nghi_dau.inverse();
    (0..vao.dinh.len().min(vao.da.so_dinh()))
        .filter(|&i| vao.da.hang(i).0.iter().zip(vao.da.hang(i).1).any(|(&b, &w)| b as usize == co && w > 0.0))
        .map(|i| nghich.transform_point3(vao.dinh[i]).y)
        .max_by(f32::total_cmp)
}

/// (p95, max) của dãy không rỗng; rỗng → (0, 0).
pub fn p95_max(x: &[f32]) -> (f32, f32) {
    if x.is_empty() {
        return (0.0, 0.0);
    }
    let mut v = x.to_vec();
    v.sort_by(f32::total_cmp);
    let k = ((v.len() as f32 * 0.95).ceil() as usize).clamp(1, v.len()) - 1;
    (v[k], v[v.len() - 1])
}

#[cfg(test)]
#[path = "b1_thu.rs"]
mod thu;
