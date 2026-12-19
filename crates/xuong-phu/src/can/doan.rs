//! Đo bảng K theo THỂ TÍCH ĐOẠN CHI (DA-5.2 đợt 12, TUỲ CHỌN, `CachCan::DoanChi`): thay cho "toàn thân quanh khớp"
//! (`hinh::vung`), chọn tam giác có cả 3 đỉnh trong đoạn dọc trục `duoi` |t| ≤ h (h = nửa dải gập `GhiPhu::rong`)
//! VÀ thuộc họ khớp (tổng w ≥ 0,5 trên: nhánh `duoi`, `tren`, xương phụ con của `tren`) — cùng kiểu "họ + đoạn dọc
//! trục" mà cổng đo dùng cho V/V0 — rồi đóng nắp quạt mọi vòng biên (đỉnh ảo = trung bình đỉnh đầu các cạnh biên, như
//! `the_tich_kin` của cổng). Đỉnh ảo tuyến tính theo K nên thể tích vẫn là đa thức bậc ba của K (`nghiem::k_can`).

use std::collections::HashMap;

use glam::DVec3;
use xuong_kieu::kieu::{BoKhung, Da, LopXuong};

use super::hinh::nhanh;

/// Tam giác của đoạn chi quanh khớp ở đầu `i_duoi` (cha `i_tren`), nửa dài `h` (m) dọc trục Y nghỉ của `i_duoi`.
pub(crate) fn doan_chi(kh: &BoKhung, da: &Da, tam: &[[u32; 3]], dinh: &[DVec3], i_tren: usize, i_duoi: usize, h: f64)
                       -> Vec<usize> {
    let mut ho = nhanh(kh, i_duoi);
    ho[i_tren] = true;
    for j in kh.con(i_tren).filter(|&j| kh.xuong[j].lop != LopXuong::Chinh) {
        ho[j] = true;
    }
    let m = kh.xuong[i_duoi].nghi.as_dmat4();
    let (goc, y) = (m.w_axis.truncate(), m.y_axis.truncate());
    let trong: Vec<bool> = (0..da.so_dinh().min(dinh.len())).map(|v| {
        let (x, w) = da.hang(v);
        let tong: f64 = x.iter().zip(w).filter(|(&b, _)| ho[b as usize]).map(|(_, &t)| t as f64).sum();
        tong >= 0.5 && (dinh[v] - goc).dot(y).abs() <= h
    }).collect();
    (0..tam.len()).filter(|&f| tam[f].iter().all(|&i| trong.get(i as usize) == Some(&true))).collect()
}

/// Nắp quạt cho lưới (đã thu gọn, `so_dinh` đỉnh): tam giác nắp (j, i, ảo) cho mỗi cạnh biên có hướng (i, j), đỉnh
/// ảo thứ g có chỉ số `so_dinh + g`; trả (tam giác nắp, đỉnh đầu các cạnh biên của từng vòng — kể cả bội).
pub(crate) fn nap(tam: &[[u32; 3]], so_dinh: usize) -> (Vec<[u32; 3]>, Vec<Vec<u32>>) {
    let mut dem: HashMap<(u32, u32), u32> = HashMap::with_capacity(tam.len() * 3);
    let canh = |t: &[u32; 3]| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])];
    for t in tam {
        for (a, b) in canh(t) {
            *dem.entry((a.min(b), a.max(b))).or_insert(0) += 1;
        }
    }
    let bien: Vec<(u32, u32)> = tam.iter().flat_map(canh).filter(|&(a, b)| dem[&(a.min(b), a.max(b))] == 1).collect();
    let mut cha: Vec<u32> = (0..so_dinh as u32).collect();
    fn goc(cha: &mut [u32], mut x: u32) -> u32 {
        while cha[x as usize] != x {
            cha[x as usize] = cha[cha[x as usize] as usize];
            x = cha[x as usize];
        }
        x
    }
    for &(a, b) in &bien {
        let (ra, rb) = (goc(&mut cha, a), goc(&mut cha, b));
        if ra != rb {
            cha[ra.max(rb) as usize] = ra.min(rb);
        }
    }
    let mut so_vong: HashMap<u32, usize> = HashMap::new();
    let (mut ra, mut vong): (Vec<[u32; 3]>, Vec<Vec<u32>>) = (Vec::with_capacity(bien.len()), Vec::new());
    for &(a, b) in &bien {
        let r = goc(&mut cha, a);
        let g = *so_vong.entry(r).or_insert_with(|| {
            vong.push(Vec::new());
            vong.len() - 1
        });
        vong[g].push(a);
        ra.push([b, a, (so_dinh + g) as u32]);
    }
    (ra, vong)
}

/// Nối đỉnh ảo (trung bình các đỉnh của từng vòng) vào `x` (theo thứ tự vòng).
pub(crate) fn them_ao(x: &mut Vec<DVec3>, vong: &[Vec<u32>]) {
    for v in vong {
        let m = v.iter().map(|&i| x[i as usize]).sum::<DVec3>() / v.len().max(1) as f64;
        x.push(m);
    }
}
