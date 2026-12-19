//! Hoạt ảnh glTF (Python: `_glb_hoat_anh`): mỗi ChuyenDong một animation, LINEAR, thời gian = f / fps,
//! giá trị TUYỆT ĐỐI cục bộ (nghỉ ∘ độ lệch), cùng bán cầu, bỏ kênh đứng yên, một trục thời gian chung.
//!
//! Đổi hệ trục: KHÔNG cần ở đây. Vào (`BoKhung`, `ChuyenDong`) đã ở quy ước Rust (`nghi_r = C4·nghi_py`, độ lệch xoay
//! giữ hệ xương, tịnh tiến gốc đã đổi), nên `r = q_nghi_r ∘ xoay`, `t = t_nghi_r + tinh_tien` chính là giá trị
//! glTF (= `L_r` của `vang/xuat/KHOA.md`). Toán làm ở f64, hạ f32 ở cuối.
//! Tốc độ: một lượt O(F·B) chọn kênh; chỉ tính quaternion/tịnh tiến cho xương có kênh.

#[path = "hoat_anh_ghi.rs"]
mod hoat_anh_ghi;
pub use hoat_anh_ghi::ghi;

use crate::cay_nut::trs_nghi_f64;
use crate::kieu::{HoatAnhXuat, LoiXuat, ThongKeHoatAnh};
use glam::DQuat;
use std::collections::HashMap;
use xuong_kieu::kieu::{BoKhung, ChuyenDong, Quat, Vec3};

/// |phần véc-tơ quaternion lệch| dưới mức này coi là không xoay (Python `NGUONG_XOAY`).
pub const NGUONG_XOAY: f32 = 1e-7;
/// Mét (Python `NGUONG_TINH_TIEN`).
pub const NGUONG_TINH_TIEN: f32 = 1e-9;
/// Python `NGUONG_HINH`.
pub const NGUONG_HINH: f32 = 1e-9;

fn dq(q: Quat) -> DQuat {
    q.as_dquat()
}

/// Dấu khung `f` theo luật Python: s_f = s_{f−1} · (−1 nếu q_f·q_{f−1} < 0) — tích vô hướng trên giá trị GỐC.
fn lat_dau(truoc: DQuat, nay: DQuat, dau: f64) -> f64 {
    if nay.dot(truoc) < 0.0 {
        -dau
    } else {
        dau
    }
}

/// XUAT-2.8 — đổi dấu tại chỗ để mỗi khung cùng bán cầu với khung trước (`q` là F×B phẳng theo khung).
/// Pass: q_f · q_{f−1} ≥ 0 mọi f. `so_xuong` = 0 hoặc độ dài không chia hết → không đổi gì.
pub fn cung_ban_cau(q: &mut [Quat], so_xuong: usize) {
    if so_xuong == 0 || !q.len().is_multiple_of(so_xuong) {
        return;
    }
    for b in 0..so_xuong {
        let (mut dau, mut truoc) = (1.0f64, dq(q[b]));
        for o in (b + so_xuong..q.len()).step_by(so_xuong) {
            let nay = dq(q[o]);
            dau = lat_dau(truoc, nay, dau);
            truoc = nay;
            if dau < 0.0 {
                q[o] = -q[o];
            }
        }
    }
}

fn sai(cd: &ChuyenDong, m: impl std::fmt::Display) -> LoiXuat {
    LoiXuat::DauVaoSai(format!("chuyển động '{}': {m}", cd.ten))
}

/// Kiểm đầu vào (như Python + độ dài mảng phẳng).
fn kiem(khung: &BoKhung, cd: &ChuyenDong) -> Result<(), LoiXuat> {
    if cd.so_khung < 1 {
        return Err(sai(cd, "không có khung hình nào"));
    }
    if !(cd.fps.is_finite() && cd.fps > 0.0) {
        return Err(sai(cd, "fps phải dương"));
    }
    if cd.so_xuong != khung.so_xuong() || cd.so_xuong == 0 {
        return Err(sai(cd, format!("{} xương, bộ khung có {}", cd.so_xuong, khung.so_xuong())));
    }
    let n = cd.so_khung * cd.so_xuong;
    if cd.xoay.len() != n || cd.tinh_tien.len() != n {
        return Err(sai(cd, format!("xoay/tịnh tiến dài {}/{} ≠ F·B = {n}", cd.xoay.len(), cd.tinh_tien.len())));
    }
    if cd.xoay.iter().any(|q| !q.is_finite()) || cd.tinh_tien.iter().any(|t| !t.is_finite()) {
        return Err(sai(cd, "có giá trị không hữu hạn"));
    }
    Ok(())
}

/// Kênh xoay của xương `b`: `(q_nghi ∘ xoay_f)` chuẩn hoá, cùng bán cầu giữa các khung (f64 → f32).
fn kenh_xoay(khung: &BoKhung, cd: &ChuyenDong, b: usize) -> Result<Vec<Quat>, LoiXuat> {
    let (_, qn) = trs_nghi_f64(khung, b);
    let (mut dau, mut truoc) = (1.0f64, DQuat::IDENTITY);
    let mut ra = Vec::with_capacity(cd.so_khung);
    for f in 0..cd.so_khung {
        let q = qn * dq(cd.xoay[cd.o(f, b)]);
        let dai = q.length();
        if !(dai > 0.0) {
            return Err(sai(cd, format!("quaternion 0 ở khung {f}, xương {b}")));
        }
        let q = q / dai;
        if f > 0 {
            dau = lat_dau(truoc, q, dau);
        }
        truoc = q;
        let q = q * dau;
        ra.push(Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32));
    }
    Ok(ra)
}

/// Kênh tịnh tiến của xương `b`: `t_nghi + tinh_tien_f` (f64 → f32).
fn kenh_tinh_tien(khung: &BoKhung, cd: &ChuyenDong, b: usize) -> Vec<Vec3> {
    let (tn, _) = trs_nghi_f64(khung, b);
    (0..cd.so_khung).map(|f| (tn + cd.tinh_tien[cd.o(f, b)].as_dvec3()).as_vec3()).collect()
}

/// Kênh weights F×H (phẳng theo khung) + tên bị bỏ qua. None khi không có tên hoặc |w| ≤ NGUONG_HINH.
fn kenh_hinh(cd: &ChuyenDong, ten_hinh: &[String]) -> Result<(Option<Vec<f32>>, Vec<String>), LoiXuat> {
    let h = ten_hinh.len();
    let vi_tri: HashMap<&str, usize> = ten_hinh.iter().enumerate().map(|(i, t)| (t.as_str(), i)).collect();
    let mut w = vec![0f32; cd.so_khung * h];
    let mut bo_qua = Vec::new();
    for (ten, gia_tri) in &cd.hinh {
        let Some(&j) = vi_tri.get(ten.as_str()) else {
            bo_qua.push(ten.clone());
            continue;
        };
        if gia_tri.len() != cd.so_khung {
            return Err(sai(cd, format!("hinh['{ten}'] phải có {} giá trị", cd.so_khung)));
        }
        if gia_tri.iter().any(|x| !x.is_finite()) {
            return Err(sai(cd, format!("hinh['{ten}'] có giá trị không hữu hạn")));
        }
        for (f, &x) in gia_tri.iter().enumerate() {
            w[f * h + j] = x;
        }
    }
    let co = h > 0 && w.iter().any(|x| x.abs() > NGUONG_HINH);
    Ok((co.then_some(w), bo_qua))
}

/// XUAT-2.8 — tính một animation. `ten_hinh` = tên morph target theo thứ tự trong mesh (rỗng = không kênh
/// weights); tên trong `cd.hinh` không có trong `ten_hinh` → `thong_ke.hinh_bo_qua`. Không kênh nào → giữ một
/// kênh xoay của xương 0 (glTF cấm animation rỗng). so_khung < 1, fps ≤ 0, số xương lệch → `DauVaoSai`.
/// Pass: số kênh xoay/tịnh tiến/hình mỗi animation = golden; giá trị ≤ 1e-6; q_f·q_{f−1} ≥ 0 mọi f;
/// 1 trục thời gian/animation.
pub fn dung(khung: &BoKhung, cd: &ChuyenDong, ten_hinh: &[String]) -> Result<HoatAnhXuat, LoiXuat> {
    kiem(khung, cd)?;
    let b_n = cd.so_xuong;
    // Một lượt: |xoay.xyz|∞ và |tịnh tiến|∞ lớn nhất của từng xương qua mọi khung.
    let mut lon = vec![(0f32, 0f32); b_n];
    for (o, (q, t)) in cd.xoay.iter().zip(&cd.tinh_tien).enumerate() {
        let m = &mut lon[o % b_n];
        m.0 = m.0.max(q.xyz().abs().max_element());
        m.1 = m.1.max(t.abs().max_element());
    }
    let mut co_xoay: Vec<usize> = (0..b_n).filter(|&b| lon[b].0 > NGUONG_XOAY).collect();
    let co_tt: Vec<usize> = (0..b_n).filter(|&b| lon[b].1 > NGUONG_TINH_TIEN).collect();
    let (hinh, hinh_bo_qua) = kenh_hinh(cd, ten_hinh)?;
    if co_xoay.is_empty() && co_tt.is_empty() && hinh.is_none() {
        co_xoay.push(0);
    }
    let xoay = co_xoay.iter().map(|&b| Ok((b as u32, kenh_xoay(khung, cd, b)?))).collect::<Result<Vec<_>, LoiXuat>>()?;
    let tinh_tien = co_tt.iter().map(|&b| (b as u32, kenh_tinh_tien(khung, cd, b))).collect();
    let fps = cd.fps as f64;
    let thoi_gian = (0..cd.so_khung).map(|f| (f as f64 / fps) as f32).collect();
    let thong_ke = ThongKeHoatAnh {
        ten: cd.ten.clone(),
        so_khung: cd.so_khung as u32,
        kenh_xoay: co_xoay.len() as u32,
        kenh_tinh_tien: co_tt.len() as u32,
        kenh_hinh: hinh.is_some() as u32,
        hinh_bo_qua,
    };
    Ok(HoatAnhXuat { ten: cd.ten.clone(), thoi_gian, xoay, tinh_tien, hinh, thong_ke })
}
