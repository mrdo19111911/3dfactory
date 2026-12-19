//! Gán chuyển động từ khung nguồn sang khung VRM đích theo HƯỚNG ĐOẠN thế giới (không theo roll), sửa lệch tư
//! thế nghỉ (T ↔ A), tịnh tiến gốc theo tỉ lệ chiều cao hông.
//!
//! Đoạn của xương t = đầu t → đầu xương "nối tiếp" của t (UpperArm → LowerArm, Spine → Chest/UpperChest/Neck,
//! Hand → MiddleProximal, …) nếu CẢ HAI khung có xương đó; không có thì trục Y (đầu → đuôi) của chính xương.
//! Hướng đoạn lúc nghỉ: nguồn s0, đích t0; C = phép quay cung ngắn nhất t0 → s0 (sửa T ↔ A).
//! Mỗi khung: D_nguồn = độ lệch thế giới của xương nguồn (`xoay_tg::delta`, không phụ thuộc roll);
//! D_đích = D_nguồn · C ⇒ hướng đoạn đích = D_nguồn · s0 = hướng đoạn nguồn. Ghi bằng `dat_delta` theo thứ tự
//! cha → con. Xương đích không ánh xạ giữ độ lệch cục bộ nghỉ (đi theo cha). Chỉ xoay ⇒ độ dài xương đích giữ.
//! Gốc: hông đích dời (p_hông_nguồn − p_hông_nguồn_nghỉ) · h_đích / h_nguồn (h = độ cao hông lúc nghỉ trên sàn);
//! meta `toc_do`, `quang_duong_chu_ky` nhân cùng tỉ lệ. Nguồn = đích, ánh xạ đồng nhất ⇒ ra y nguyên.

use crate::kieu::{BoKhung, ChuyenDong, TenVrm, M3, Q, SAN, V3};
use std::collections::BTreeMap;
use xuong_dong::huong::{dau_nghi, m4_sang_d, sang_d, xoay_nghi};
use xuong_dong::xoay_tg::{dat_delta, delta, the_gioi_d};

/// Các xương nối tiếp của `t` theo thứ tự ưu tiên.
fn noi_tiep(t: TenVrm) -> Vec<TenVrm> {
    use TenVrm::*;
    let i = t as usize;
    if i < 9 {
        return match t {
            Hips => vec![Spine],
            Spine => vec![Chest, UpperChest, Neck],
            Chest => vec![UpperChest, Neck],
            UpperChest => vec![Neck],
            Neck => vec![Head],
            _ => vec![],
        };
    }
    let goc = if i < 32 { 9 } else { 32 };
    let k = i - goc;
    let tai = |j: usize| TenVrm::TAT_CA[goc + j];
    match k {
        0..=2 | 4..=6 | 8 | 9 => vec![tai(k + 1)],
        3 => vec![tai(14), tai(11)],
        11.. if (k - 11) % 3 < 2 => vec![tai(k + 1)],
        _ => vec![],
    }
}

/// Hướng đoạn nghỉ (đơn vị) của xương `i` (tên `t`) trong khung `k`; `co` = xương nối tiếp có ở cả hai khung.
fn huong_doan(k: &BoKhung, i: usize, noi: Option<usize>) -> V3 {
    let d = noi.map(|j| dau_nghi(k, j) - dau_nghi(k, i)).filter(|d| d.length() > 1e-9);
    d.unwrap_or_else(|| xoay_nghi(k, i).y_axis).normalize_or(V3::Y)
}

/// Cặp xương (nguồn, đích, C) đã ánh xạ, theo thứ tự chỉ số đích (cha trước con).
fn ghep(nguon: &BoKhung, anh_xa: &BTreeMap<TenVrm, usize>, dich: &BoKhung) -> Vec<(usize, usize, M3)> {
    let co = |t: TenVrm| anh_xa.get(&t).copied().filter(|&s| s < nguon.so_xuong()).zip(dich.vrm_xuong(t));
    let mut ra: Vec<(usize, usize, M3)> = TenVrm::TAT_CA
        .iter()
        .filter_map(|&t| {
            let (s, d) = co(t)?;
            let noi = noi_tiep(t).into_iter().find_map(co);
            let s0 = huong_doan(nguon, s, noi.map(|x| x.0));
            let t0 = huong_doan(dich, d, noi.map(|x| x.1));
            Some((s, d, M3::from_quat(Q::from_rotation_arc(t0, s0))))
        })
        .collect();
    ra.sort_by_key(|x| x.1);
    ra
}

/// Độ cao hông lúc nghỉ so với sàn (≥ 1e-6).
fn cao_hong(k: &BoKhung, i: usize) -> f64 {
    (dau_nghi(k, i).y - SAN).max(1e-6)
}

/// Cộng dời thế giới `v` vào tịnh tiến của xương `i` (tổ tiên ở nghỉ). Đổi về hệ cha bằng NGHỊCH ĐẢO đúng ma trận
/// nghỉ f32 của cha mà FK dùng (không trực chuẩn hoá) ⇒ FK cho lại đúng đầu nghỉ + `v` tới làm tròn f64.
fn cong_tinh_tien(k: &BoKhung, cd: &mut ChuyenDong, f: usize, i: usize, v: V3) {
    let them = match k.xuong[i].cha {
        Some(c) => M3::from_mat4(m4_sang_d(k.xuong[c].nghi)).inverse() * v,
        None => v,
    };
    let o = cd.o(f, i);
    cd.tinh_tien[o] = (sang_d(cd.tinh_tien[o]) + them).as_vec3();
}

/// `anh_xa`: TenVrm → chỉ số xương trong `nguon`. Xương đích không có ánh xạ giữ nghỉ.
/// `cd` không khớp `nguon` (số xương / độ dài mảng) → trả clip nghỉ của `dich` (không panic).
pub fn gan_vrm(nguon: &BoKhung, cd: &ChuyenDong, anh_xa: &BTreeMap<TenVrm, usize>, dich: &BoKhung) -> ChuyenDong {
    let mut ra = ChuyenDong::nghi(dich, cd.so_khung, cd.fps, &cd.ten);
    ra.lap = cd.lap;
    ra.hinh = cd.hinh.clone();
    let n = cd.so_khung * cd.so_xuong;
    if cd.so_xuong != nguon.so_xuong() || cd.xoay.len() < n || cd.tinh_tien.len() < n {
        return ra;
    }
    let cap = ghep(nguon, anh_xa, dich);
    let hong = anh_xa.get(&TenVrm::Hips).copied().filter(|&s| s < nguon.so_xuong()).zip(dich.vrm_xuong(TenVrm::Hips));
    let ti_le = hong.map_or(1.0, |(s, d)| cao_hong(dich, d) / cao_hong(nguon, s));
    for f in 0..cd.so_khung {
        for &(s, d, c) in &cap {
            dat_delta(dich, &mut ra, f, d, delta(nguon, cd, f, s) * c);
        }
        if let Some((s, d)) = hong {
            let p = the_gioi_d(nguon, cd, f)[s].w_axis.truncate();
            cong_tinh_tien(dich, &mut ra, f, d, (p - dau_nghi(nguon, s)) * ti_le);
        }
    }
    ra.meta = cd.meta.clone();
    for khoa in ["toc_do", "quang_duong_chu_ky"] {
        if let Some(v) = ra.meta.get(khoa).and_then(|s| s.trim().trim_matches('"').parse::<f64>().ok()) {
            ra.meta.insert(khoa.into(), format!("{}", v * ti_le));
        }
    }
    ra
}
