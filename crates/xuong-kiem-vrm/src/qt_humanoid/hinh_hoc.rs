//! Hình học nút glTF cho nhóm humanoid: ma trận cục bộ/thế giới và quy tắc 7 (tư thế T), 8 (hướng +Z).

use super::{loi, LECH_CHAN_DO, LECH_TAY_DO, SAI_SO_Z};
use crate::kieu::{LoiVrm, MaLoi};
use serde_json::Value;

/// Lấy mảng N số từ JSON (sai kiểu/độ dài → None).
fn mang<const N: usize>(v: Option<&Value>) -> Option<[f64; N]> {
    let a = v?.as_array().filter(|a| a.len() == N)?;
    let mut ra = [0.0; N];
    for (o, x) in ra.iter_mut().zip(a) { *o = x.as_f64()?; }
    Some(ra)
}

/// Ma trận cục bộ (cột trước) từ `matrix` hoặc TRS.
fn cuc_bo(n: &Value) -> [f64; 16] {
    if let Some(m) = mang::<16>(n.get("matrix")) { return m; }
    let t = mang::<3>(n.get("translation")).unwrap_or([0.0; 3]);
    let s = mang::<3>(n.get("scale")).unwrap_or([1.0; 3]);
    let q = mang::<4>(n.get("rotation")).unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let l = q.iter().map(|x| x * x).sum::<f64>().sqrt();
    let [x, y, z, w] = if l > 1e-12 && l.is_finite() { q.map(|c| c / l) } else { [0.0, 0.0, 0.0, 1.0] };
    let r = [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
        [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
        [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
    ];
    let mut m = [0.0; 16];
    for c in 0..3 { for h in 0..3 { m[c * 4 + h] = r[h][c] * s[c]; } }
    m[12..15].copy_from_slice(&t);
    m[15] = 1.0;
    m
}

fn nhan(a: &[f64; 16], b: &[f64; 16]) -> [f64; 16] {
    let mut m = [0.0; 16];
    for c in 0..4 { for h in 0..4 { m[c * 4 + h] = (0..4).map(|k| a[k * 4 + h] * b[c * 4 + k]).sum(); } }
    m
}

/// Vị trí thế giới lúc nghỉ của nút `i` (cây có vòng thì dừng sau số bước = số nút).
pub(super) fn vi_tri(nut: &[Value], cha_nut: &[Option<usize>], i: usize) -> [f64; 3] {
    let mut chuoi = vec![i];
    while let (Some(p), true) = (cha_nut[*chuoi.last().unwrap_or(&i)], chuoi.len() <= nut.len()) { chuoi.push(p); }
    let mut m = cuc_bo(&Value::Null);
    for &n in chuoi.iter().rev() { m = nhan(&m, &cuc_bo(&nut[n])); }
    [m[12], m[13], m[14]]
}

/// Quy tắc 7: mỗi đoạn tay gần song song trục X, mỗi đoạn chân gần trục −Y.
pub(super) fn kiem_tu_the(vt: &dyn Fn(&str) -> Option<[f64; 3]>, ra: &mut Vec<LoiVrm>) {
    for b in ["left", "right"] {
        for (dau, cuoi, chan) in [("UpperArm", "LowerArm", false), ("LowerArm", "Hand", false),
                                  ("UpperLeg", "LowerLeg", true), ("LowerLeg", "Foot", true)] {
            let (td, tc) = (format!("{b}{dau}"), format!("{b}{cuoi}"));
            let (Some(a), Some(c)) = (vt(&td), vt(&tc)) else { continue };
            let d = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let dai = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if !(dai > 1e-9 && dai.is_finite()) { continue; }
            let (cos, nguong) = if chan { (-d[1] / dai, LECH_CHAN_DO) } else { (d[0].abs() / dai, LECH_TAY_DO) };
            let goc = cos.clamp(-1.0, 1.0).acos().to_degrees();
            if goc > nguong {
                let truc = if chan { "−Y" } else { "X" };
                loi(ra, MaLoi::HumKhongTuTheT, &td, "",
                    format!("đoạn {td}→{tc} lệch trục {truc} {goc:.1}° (> {nguong}°)"));
            }
        }
    }
}

/// Quy tắc 8: trái nhân vật ở +X, mũi chân và mắt về +Z.
pub(super) fn kiem_huong(vt: &dyn Fn(&str) -> Option<[f64; 3]>, ra: &mut Vec<LoiVrm>) {
    if let (Some(l), Some(r)) = (vt("leftUpperArm"), vt("rightUpperArm")) {
        if l[0] <= r[0] {
            loi(ra, MaLoi::HumSaiHuong, "leftUpperArm", "",
                format!("leftUpperArm.x = {:.3} ≤ rightUpperArm.x = {:.3} (trái phải ở +X)", l[0], r[0]));
        }
    }
    for (con, goc) in [("leftToes", "leftFoot"), ("rightToes", "rightFoot"), ("leftEye", "head"), ("rightEye", "head")] {
        let (Some(c), Some(g)) = (vt(con), vt(goc)) else { continue };
        if c[2] < g[2] - SAI_SO_Z {
            loi(ra, MaLoi::HumSaiHuong, con, "", format!("{con}.z = {:.3} < {goc}.z = {:.3} (phải về +Z)", c[2], g[2]));
        }
    }
}
