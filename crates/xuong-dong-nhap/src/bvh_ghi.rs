//! Ghi ChuyenDong ra BVH (thử khứ hồi, trao đổi).
//!
//! - Thứ tự khớp: duyệt sâu trước từ từng gốc (chỉ số tăng dần), con theo chỉ số; mỗi gốc một khối ROOT.
//! - Gốc: 6 kênh `Xposition Yposition Zposition Zrotation Xrotation Yrotation`. Khớp khác: 3 kênh
//!   `Zrotation Xrotation Yrotation`; khớp có tịnh tiến ≠ 0 ở khung nào đó (|tt| > 1e-9 m) ghi 6 kênh như gốc
//!   để không mất dữ liệu. Thứ tự xoay cố định ZXY: R = Rz(a)·Rx(b)·Ry(c).
//! - Hệ khớp BVH lúc nghỉ trùng trục thế giới (glTF, không đổi trục): OFFSET = P_j − P_cha (đầu xương nghỉ),
//!   xoay khớp R_j = R0_j · q_j · R0_jᵀ, vị trí khớp t_j = o_j + R0_cha · tt_j (gốc: P + tt) — nghịch đảo đúng
//!   công thức của `bvh_sang_cd` (xem doc file đó), nên đọc lại cho cùng chuyển động THẾ GIỚI.
//! - End Site ở xương lá: OFFSET = cột Y nghỉ · dai. Số ghi bằng `Display` của f64 (ngắn nhất mà khứ hồi đúng).

use crate::kieu::{BoKhung, ChuyenDong, M3, V3};
use std::fmt::Write;
use xuong_dong::huong::{dau_nghi, q_sang_d, sang_d, xoay_nghi};

/// Ngưỡng tịnh tiến (mét) để khớp con cần 6 kênh.
const NGUONG_TT: f32 = 1e-9;

/// Ma trận xoay → góc ZXY (rad) (a, b, c) với R = Rz(a)·Rx(b)·Ry(c). Gần khoá gimbal (cos b ≈ 0): c = 0.
pub(crate) fn mt_sang_zxy(m: &M3) -> (f64, f64, f64) {
    // m.col(c)[r] = M[r][c]; M[2][1] = sin b, M[0][1] = −sin a cos b, M[1][1] = cos a cos b,
    // M[2][0] = −cos b sin c, M[2][2] = cos b cos c.
    let e = |r: usize, c: usize| m.col(c)[r];
    let cb = (e(0, 1) * e(0, 1) + e(1, 1) * e(1, 1)).sqrt();
    let b = e(2, 1).atan2(cb);
    if cb > 1e-12 {
        (-e(0, 1).atan2(e(1, 1)), b, (-e(2, 0)).atan2(e(2, 2)))
    } else {
        (e(1, 0).atan2(e(0, 0)), b, 0.0)
    }
}

/// Thứ tự duyệt sâu trước (cha trước con, con theo chỉ số).
fn thu_tu_duyet(k: &BoKhung) -> Vec<usize> {
    let mut ra = Vec::with_capacity(k.so_xuong());
    let mut ngan: Vec<usize> = (0..k.so_xuong()).filter(|&i| k.xuong[i].cha.is_none()).rev().collect();
    while let Some(i) = ngan.pop() {
        ra.push(i);
        let con: Vec<usize> = k.con(i).collect();
        ngan.extend(con.into_iter().rev());
    }
    ra
}

/// Tên an toàn cho BVH (khoảng trắng → `_`; rỗng → `xuong<i>`).
fn ten_bvh(k: &BoKhung, i: usize) -> String {
    let t: String = k.xuong[i].ten.chars().map(|c| if c.is_whitespace() { '_' } else { c }).collect();
    if t.is_empty() { format!("xuong{i}") } else { t }
}

fn v3_chu(v: V3) -> String {
    format!("{} {} {}", v.x, v.y, v.z)
}

/// Phần HIERARCHY của xương `i` và con cháu (đệ quy theo độ sâu cây).
fn ghi_khop(k: &BoKhung, i: usize, sau6: &[bool], u: f64, sau: usize, s: &mut String) {
    let tl = "  ".repeat(sau);
    let x = &k.xuong[i];
    let tu = if x.cha.is_none() { "ROOT" } else { "JOINT" };
    let o = match x.cha {
        Some(c) => dau_nghi(k, i) - dau_nghi(k, c),
        None => dau_nghi(k, i),
    };
    let _ = writeln!(s, "{tl}{tu} {}\n{tl}{{\n{tl}  OFFSET {}", ten_bvh(k, i), v3_chu(o / u));
    let kenh = if sau6[i] {
        "6 Xposition Yposition Zposition Zrotation Xrotation Yrotation"
    } else {
        "3 Zrotation Xrotation Yrotation"
    };
    let _ = writeln!(s, "{tl}  CHANNELS {kenh}");
    let con: Vec<usize> = k.con(i).collect();
    if con.is_empty() {
        let cuoi = xoay_nghi(k, i).y_axis * x.dai as f64 / u;
        let _ = writeln!(s, "{tl}  End Site\n{tl}  {{\n{tl}    OFFSET {}\n{tl}  }}", v3_chu(cuoi));
    }
    for c in con {
        ghi_khop(k, c, sau6, u, sau + 1, s);
    }
    let _ = writeln!(s, "{tl}}}");
}

/// Văn bản BVH của `cd` trên khung `k`; `don_vi_m` = số mét mỗi đơn vị ghi ra (≤ 0 → 1).
pub fn ghi_bvh(k: &BoKhung, cd: &ChuyenDong, don_vi_m: f64) -> String {
    let u = if don_vi_m > 0.0 { don_vi_m } else { 1.0 };
    let nb = k.so_xuong().min(cd.so_xuong);
    let sau6: Vec<bool> = (0..k.so_xuong())
        .map(|i| {
            k.xuong[i].cha.is_none()
                || (i < nb && (0..cd.so_khung).any(|f| cd.tinh_tien[cd.o(f, i)].length() > NGUONG_TT))
        })
        .collect();
    let mut s = String::from("HIERARCHY\n");
    let thu_tu = thu_tu_duyet(k);
    for &i in thu_tu.iter().filter(|&&i| k.xuong[i].cha.is_none()) {
        ghi_khop(k, i, &sau6, u, 0, &mut s);
    }
    let ft = if cd.fps > 0.0 { 1.0 / cd.fps as f64 } else { 1.0 / 30.0 };
    let _ = writeln!(s, "MOTION\nFrames: {}\nFrame Time: {}", cd.so_khung, ft);
    let r0: Vec<M3> = (0..k.so_xuong()).map(|i| xoay_nghi(k, i)).collect();
    let p: Vec<V3> = (0..k.so_xuong()).map(|i| dau_nghi(k, i)).collect();
    for f in 0..cd.so_khung {
        let mut hang: Vec<String> = Vec::with_capacity(thu_tu.len() * 6);
        for &i in &thu_tu {
            let (q, tt) = if i < nb {
                let o = cd.o(f, i);
                (q_sang_d(cd.xoay[o]), sang_d(cd.tinh_tien[o]))
            } else {
                (Default::default(), V3::ZERO)
            };
            if sau6[i] {
                let t = match k.xuong[i].cha {
                    Some(c) => p[i] - p[c] + r0[c] * tt,
                    None => p[i] + tt,
                };
                hang.push(v3_chu(t / u));
            }
            let r = r0[i] * M3::from_quat(q.normalize()) * r0[i].transpose();
            let (a, b, c) = mt_sang_zxy(&r);
            hang.push(format!("{} {} {}", a.to_degrees(), b.to_degrees(), c.to_degrees()));
        }
        let _ = writeln!(s, "{}", hang.join(" "));
    }
    s
}
