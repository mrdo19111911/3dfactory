//! KHÂU VỎ RỜI của mảnh rộng (VAI-3.6 vòng 2). Lưới GLB thật gồm nhiều vỏ không chung đỉnh (bèo, nơ, lớp phủ):
//! vỏ xa thân > `NGUONG_NOI_MAX` không được ghim (`ghim_lui::ghim_thanh_phan`) → nếu không nối gì sẽ rơi tự do
//! (đo: kc tới thân 31 → 330 mm sau 38 khung). Luật: nhóm = thành phần liên thông qua ràng buộc kéo; nhóm KHÔNG
//! có đỉnh ghim được khâu vào phần còn lại bằng `SO_MUI` ràng buộc kéo giữa các cặp (đỉnh trong nhóm, đỉnh ngoài
//! nhóm) gần nhất (mỗi đỉnh trong nhóm một mũi, l0 = khoảng cách lúc nghỉ); lặp tới khi mọi
//! nhóm có ghim hoặc không khâu thêm được. Vét cạn O(n_nhóm · n) mỗi nhóm, tất định (hoà → chỉ số nhỏ).

use crate::kieu::Vec3;
use xuong_pbd::kieu::RangBuocKeo;

/// Số mũi khâu tối đa mỗi nhóm (8 mũi dồn một chỗ: nơ 19 cm trước ngực treo lên → mũi 0,4 → 3,9 mm).
pub const SO_MUI: usize = 64;
/// Chỉ khâu cặp có khoảng cách ≤ cặp gần nhất + BANG_MUI (m): mũi rải dọc đường giáp, không kéo dài sang vùng xa.
pub const BANG_MUI: f32 = 0.003;

fn goc(c: &mut [u32], mut x: u32) -> u32 {
    while c[x as usize] != x {
        c[x as usize] = c[c[x as usize] as usize];
        x = c[x as usize];
    }
    x
}

/// Thêm mũi khâu vào `keo`; trả số mũi đã thêm.
pub fn khau_vo(dinh: &[Vec3], keo: &mut Vec<RangBuocKeo>, ghim: &[u32]) -> usize {
    let n = dinh.len();
    let mut them = 0;
    loop {
        let mut cha: Vec<u32> = (0..n as u32).collect();
        for k in keo.iter() {
            let (a, b) = (goc(&mut cha, k.a), goc(&mut cha, k.b));
            cha[a.max(b) as usize] = a.min(b);
        }
        let ma: Vec<u32> = (0..n as u32).map(|i| goc(&mut cha, i)).collect();
        let mut co = vec![false; n];
        ghim.iter().filter(|&&g| (g as usize) < n).for_each(|&g| co[ma[g as usize] as usize] = true);
        // Nhóm không ghim đầu tiên (theo chỉ số gốc), có ít nhất một đỉnh ngoài nhóm.
        let Some(r) = (0..n).find(|&i| ma[i] as usize == i && !co[i]) else { return them };
        let (trong, ngoai): (Vec<usize>, Vec<usize>) = (0..n).partition(|&i| ma[i] as usize == r);
        if ngoai.is_empty() {
            return them;
        }
        let mut cap: Vec<(f32, usize, usize)> = trong
            .iter()
            .map(|&i| {
                let j = *ngoai.iter().min_by(|&&a, &&b| dinh[i].distance(dinh[a]).total_cmp(&dinh[i].distance(dinh[b]))).expect("ngoài");
                (dinh[i].distance(dinh[j]), i, j)
            })
            .collect();
        cap.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        // d = 0 (đỉnh trùng) → l0 = 0 làm thước giãn chia 0: lấy cặp kế tiếp.
        let truoc = them;
        let d0 = cap.iter().map(|c| c.0).find(|&d| d > 0.0).unwrap_or(0.0);
        for &(d, i, j) in cap.iter().filter(|c| c.0 > 0.0 && c.0 <= d0 + BANG_MUI).take(SO_MUI) {
            keo.push(RangBuocKeo { a: i.min(j) as u32, b: i.max(j) as u32, l0: d, mem: 0.0 });
            them += 1;
        }
        if them == truoc {
            return them;
        }
    }
}
