//! Vá lỗ lưới (TOC-1.5): mỗi vòng cạnh biên được đóng bằng một quạt tam giác về trọng tâm vòng, cùng
//! chiều với mặt kề — để `KcLuoi` của từng thành phần có dấu đúng quanh lỗ (khe mắt, miệng của thân thật).
//! Không có lỗ hổng thì lưới giữ nguyên. Sắp xếp thay HashMap → xác định.

use crate::kieu::Vec3;

/// Cạnh biên có hướng (a → b theo chiều tam giác chứa nó), sắp theo (a, b).
fn canh_bien(tam: &[[u32; 3]]) -> Vec<(u32, u32)> {
    let mut canh: Vec<((u32, u32), (u32, u32))> = Vec::with_capacity(tam.len() * 3);
    for t in tam {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            canh.push(((a.min(b), a.max(b)), (a, b)));
        }
    }
    canh.sort_unstable();
    let mut ra = Vec::new();
    let mut i = 0;
    while i < canh.len() {
        let j = i + canh[i..].iter().take_while(|c| c.0 == canh[i].0).count();
        if j - i == 1 {
            ra.push(canh[i].1);
        }
        i = j;
    }
    ra.sort_unstable();
    ra
}

/// Đóng mọi vòng biên của (`dinh`, `tam`): thêm một đỉnh trọng tâm mỗi vòng và tam giác (b, a, tâm) cho
/// mỗi cạnh biên a → b. Đỉnh biên rẽ nhánh: đi theo cạnh chưa dùng có chỉ số nhỏ nhất. Trả số vòng đã vá.
pub(crate) fn va_lo(dinh: &mut Vec<Vec3>, tam: &mut Vec<[u32; 3]>) -> usize {
    let bien = canh_bien(tam);
    let mut da_dung = vec![false; bien.len()];
    let mut so_vong = 0;
    for dau in 0..bien.len() {
        if da_dung[dau] {
            continue;
        }
        let mut vong = Vec::new();
        let mut k = dau;
        loop {
            da_dung[k] = true;
            vong.push(bien[k]);
            let b = bien[k].1;
            let tu = bien.partition_point(|c| c.0 < b);
            let tiep = (tu..bien.len()).take_while(|&j| bien[j].0 == b).find(|&j| !da_dung[j]);
            match tiep {
                Some(j) => k = j,
                None => break,
            }
        }
        let tong = vong.iter().fold(Vec3::ZERO, |s, &(a, _)| s + dinh[a as usize]);
        let tam_vong = dinh.len() as u32;
        dinh.push(tong / vong.len() as f32);
        tam.extend(vong.iter().map(|&(a, b)| [b, a, tam_vong]));
        so_vong += 1;
    }
    so_vong
}
