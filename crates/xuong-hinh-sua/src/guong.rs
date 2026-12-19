//! Đối xứng hoá độ dời đích ở tư thế đối xứng (luật chung): ghép đỉnh gương LÚC NGHỈ bằng chính bảng của thước
//! (`xuong_do_da::doi_xung::bang_doi`, dung sai `cong::DUNG_SAI_GUONG`), rồi lấy trung bình độ dời của mỗi đỉnh với
//! ảnh gương (qua mặt x = 0) của độ dời đỉnh đối xứng. Khi cặp ghép hai chiều, hai độ dời sau là ảnh gương đúng
//! từng bit của nhau ⇒ lệch trái/phải của đích = lệch của lưới nền (không cộng thêm).

use crate::kieu::{MauSua, Vec3};
use crate::phong::mat_na;
use xuong_do_da::cong::DUNG_SAI_GUONG;
use xuong_do_da::doi_xung::bang_doi;
use xuong_do_da::tu_the_chuan::TuTheChuan;
use xuong_kieu::kieu::NhanVat;

/// Bảng đỉnh gương lúc nghỉ của `nv` (cùng bảng thước cổng dùng để đo lệch T/P).
pub fn bang_guong(nv: &NhanVat) -> Vec<Option<u32>> {
    bang_doi(&nv.dinh, DUNG_SAI_GUONG)
}

/// Sửa `y` tại chỗ: độ dời d = y − x của mỗi đỉnh có cặp thành (d_i + gương(d_j)) / 2. Đỉnh không cặp giữ nguyên.
pub fn doi_xung_hoa(y: &mut [Vec3], x: &[Vec3], doi: &[Option<u32>]) {
    let d: Vec<Vec3> = y.iter().zip(x).map(|(a, b)| *a - *b).collect();
    for (i, j) in doi.iter().enumerate().take(y.len()) {
        if let Some(j) = j.filter(|&j| (j as usize) < d.len()) {
            let g = d[j as usize];
            y[i] = x[i] + (d[i] + Vec3::new(-g.x, g.y, g.z)) * 0.5;
        }
    }
}

/// Bên của mặt nạ: dấu của trọng tâm x (lúc nghỉ) có trọng mặt nạ; true = x ≥ 0.
pub fn ben_duong(nv: &NhanVat, mn: &[(u32, f32)]) -> bool {
    mn.iter().map(|&(v, m)| nv.dinh[v as usize].x as f64 * m as f64).sum::<f64>() >= 0.0
}

/// Ô gương (bên kia) của ô `r` trong cùng tư thế: xương VRM đối bên, cùng đoạn [tu, den].
pub fn o_guong(nv: &NhanVat, t: &TuTheChuan, r: usize) -> Option<usize> {
    let g = nv.khung.vrm_cua(t.vung[r].xuong)?.doi_ben();
    let b = nv.khung.vrm_xuong(g)?;
    t.vung.iter().position(|v| v.xuong == b && v.tu == t.vung[r].tu && v.den == t.vung[r].den).filter(|&k| k != r)
}

/// Chia phần đổi y − x cho khớp lái của các ô `o` vào `mau`: một ô → hết cho ô đó; cặp gương → theo bên
/// (x lúc nghỉ) của đỉnh so với bên mặt nạ (độ dốc `mo`) của từng ô.
pub fn chia_phan(nv: &NhanVat, t: &TuTheChuan, o: &[usize], mo: f64, x: &[Vec3], y: &[Vec3], mau: &mut MauSua) {
    let ben: Vec<bool> = o.iter().map(|&r| ben_duong(nv, &mat_na(nv, &t.vung[r], mo))).collect();
    let mut phan: Vec<(Vec<u32>, Vec<Vec3>)> = vec![(Vec::new(), Vec::new()); o.len()];
    for i in (0..x.len()).filter(|&i| y[i] != x[i]) {
        let k = usize::from(o.len() > 1 && ben[0] != ben[1] && (nv.dinh[i].x >= 0.0) != ben[0]);
        phan[k].0.push(i as u32);
        phan[k].1.push(y[i] - x[i]);
    }
    for (&r, (cs, ds)) in o.iter().zip(phan) {
        if !cs.is_empty() {
            mau.sua.push((t.vung[r].xuong, cs, ds));
        }
    }
}
