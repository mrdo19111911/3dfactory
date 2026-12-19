//! Đối xứng trái/phải qua mặt phẳng x = 0 (MAT-4.4). Lưới da và trọng số rigify/da thân đối xứng tuyệt đối, nhưng
//! khoảng cách trắc địa thì không: tam giác hoá của lưới không gương nhau và đầu xương lớp mới rải theo đường
//! lệch gương tới ~1,9 mm (vòng môi bắt đầu ở khoé, bờ/nếp mí). Nên trọng số Gauss lệch L/R (người kiểm đo p95
//! 0,18, max 0,64). Cách sửa: ghép đỉnh gương + xương gương rồi lấy TRUNG BÌNH khoảng cách d_b(i) và d_σb(σi) —
//! trường khoảng cách đối xứng, nên mọi bước sau (Gauss, phủ, bù phân tán) cho hàng gương nhau.

use crate::kieu::{Vec3, XuongMat};
use std::collections::HashMap;

/// Không có gương.
pub const KHONG_GUONG: u32 = u32::MAX;
/// Dung sai ghép đỉnh gương (m): lưới đối xứng tới ~2e-7 m; 0,1 mm vẫn nhỏ hơn nhiều so với cạnh lưới (~1 mm).
pub const DUNG_SAI_DINH: f32 = 1e-4;
/// Dung sai ghép đầu xương gương (m) = nửa khoảng cách nhỏ nhất giữa hai xương lớp mới liền nhau (~5 mm), nên
/// ứng viên trong dung sai là duy nhất. Lệch gương thật lớn nhất đo được trên Antonia: 1,9 mm (`mi.nep_tren.*.02`).
pub const DUNG_SAI_XUONG: f32 = 2.5e-3;

fn guong(p: Vec3) -> Vec3 {
    Vec3::new(-p.x, p.y, p.z)
}

/// Chỉ số gương của mỗi đỉnh: đỉnh gần (−x, y, z) nhất trong `dung_sai`, và phải ghép hai chiều; đỉnh trên mặt
/// phẳng giữa ghép với chính nó. Không có (hoặc toạ độ không hữu hạn) → `KHONG_GUONG`.
pub fn guong_dinh(dinh: &[Vec3], dung_sai: f32) -> Vec<u32> {
    let mut ra = vec![KHONG_GUONG; dinh.len()];
    if !(dung_sai.is_finite() && dung_sai > 0.0) {
        return ra;
    }
    let o = |p: Vec3| ((p.x / dung_sai).floor() as i64, (p.y / dung_sai).floor() as i64, (p.z / dung_sai).floor() as i64);
    let mut luoi: HashMap<(i64, i64, i64), Vec<u32>> = HashMap::new();
    for (i, p) in dinh.iter().enumerate().filter(|(_, p)| p.is_finite()) {
        luoi.entry(o(*p)).or_default().push(i as u32);
    }
    let gan = |i: usize| -> u32 {
        let q = guong(dinh[i]);
        let (cx, cy, cz) = o(q);
        let mut tot = (dung_sai, KHONG_GUONG);
        for d in 0..27i64 {
            for &j in luoi.get(&(cx + d % 3 - 1, cy + d / 3 % 3 - 1, cz + d / 9 - 1)).map(Vec::as_slice).unwrap_or(&[]) {
                let k = dinh[j as usize].distance(q);
                if k <= tot.0 && (k < tot.0 || j < tot.1) {
                    tot = (k, j);
                }
            }
        }
        tot.1
    };
    let mot: Vec<u32> = (0..dinh.len()).map(|i| if dinh[i].is_finite() { gan(i) } else { KHONG_GUONG }).collect();
    for (i, &j) in mot.iter().enumerate() {
        if j != KHONG_GUONG && mot[j as usize] == i as u32 {
            ra[i] = j;
        }
    }
    ra
}

/// Họ của tên xương: bỏ phần bên (`L`/`R`) và phần số (`001`, `07`), vd `moi.ngoai.L.07` → `moi.ngoai`.
pub fn ho_xuong(ten: &str) -> String {
    ten.split('.').filter(|s| *s != "L" && *s != "R" && !s.bytes().all(|b| b.is_ascii_digit())).collect::<Vec<_>>().join(".")
}

/// Tên đổi bên: `L` ↔ `R` trong các phần tách bởi dấu chấm.
pub fn doi_ben(ten: &str) -> String {
    ten.split('.').map(|s| match s {
        "L" => "R",
        "R" => "L",
        o => o,
    }).collect::<Vec<_>>().join(".")
}

/// Xương gương: xương CÙNG HỌ có đầu gần gương của đầu xương này nhất, trong `dung_sai`, ghép hai chiều (xương
/// giữa mặt ghép với chính nó; đầu trùng nhau thì ưu tiên tên đổi bên). Ghép theo hình học vì tên không đủ (vòng môi đánh số một chiều quanh miệng).
/// Khớp đầu hỏng (chỉ số ngoài `dinh`) hoặc không hữu hạn → `KHONG_GUONG`.
pub fn guong_xuong(xuong: &[XuongMat], dinh: &[Vec3], dung_sai: f32) -> Vec<u32> {
    let dau: Vec<Option<Vec3>> =
        xuong.iter().map(|x| x.dau.kiem(dinh.len()).ok().map(|_| x.dau.vi_tri(dinh)).filter(|p| p.is_finite())).collect();
    let ho: Vec<String> = xuong.iter().map(|x| ho_xuong(&x.ten)).collect();
    let mot: Vec<u32> = (0..xuong.len())
        .map(|b| {
            let Some(q) = dau[b].map(guong) else { return KHONG_GUONG };
            let doi = doi_ben(&xuong[b].ten);
            (0..xuong.len())
                .filter(|&c| ho[c] == ho[b])
                .filter_map(|c| dau[c].map(|p| (c as u32, p.distance(q))))
                .filter(|x| x.1 <= dung_sai)
                // Đầu trùng nhau (vd `lip.B.L`, `lip.B.R` cùng ở giữa môi): ưu tiên tên đổi bên.
                .min_by(|a, b| a.1.total_cmp(&b.1).then_with(|| (xuong[a.0 as usize].ten != doi).cmp(&(xuong[b.0 as usize].ten != doi))))
                .map_or(KHONG_GUONG, |x| x.0)
        })
        .collect();
    mot.iter().enumerate().map(|(b, &c)| if c != KHONG_GUONG && mot[c as usize] == b as u32 { c } else { KHONG_GUONG }).collect()
}

/// Đối xứng hoá khoảng cách (đỉnh → [(xương, d)]): với đỉnh có gương j và xương có gương σb, d mới =
/// ½(d_b(i) + d_σb(j)); thiếu một bên (ngoài tầm cắt) thì bỏ cả hai bên. Đỉnh hoặc xương không gương: giữ nguyên.
pub fn doi_xung_kc(kc: &[Vec<(u32, f32)>], gd: &[u32], gx: &[u32]) -> Vec<Vec<(u32, f32)>> {
    kc.iter()
        .enumerate()
        .map(|(i, hang)| {
            let Some(ben) = gd.get(i).filter(|&&j| j != KHONG_GUONG).and_then(|&j| kc.get(j as usize)) else { return hang.clone() };
            hang.iter()
                .filter_map(|&(b, d)| match gx.get(b as usize).copied().unwrap_or(KHONG_GUONG) {
                    KHONG_GUONG => Some((b, d)),
                    sb => ben.iter().find(|x| x.0 == sb).map(|x| (b, 0.5 * (d + x.1))),
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
#[path = "doi_xung_thu.rs"]
mod thu;
