//! Tô màu đồ thị ràng buộc (gói song song VAI-1.9): hai ràng buộc cùng MÀU không chung đỉnh → giải được
//! song song mà kết quả không phụ thuộc thứ tự trong màu (mỗi ràng buộc chỉ đọc/ghi đỉnh của riêng nó) →
//! trùng từng bit với bản một luồng, bất kể số luồng. Màu giải lần lượt 0, 1, 2…
//!
//! Tham lam theo thứ tự mong muốn: ràng buộc nhận màu nhỏ nhất chưa dùng ở mọi đỉnh của nó (mặt nạ bit u64
//! mỗi đỉnh). Quá `MAU_TOI_DA` màu → dồn vào màu CUỐI "tuần tự" (một luồng giải theo thứ tự). Xác định.

/// Số màu tối đa trước khi dồn vào nhóm tuần tự.
pub const MAU_TOI_DA: usize = 63;

/// Kết quả: thứ tự mới (theo màu, trong màu giữ thứ tự gốc) + biên mỗi màu `dau[c]..dau[c+1]`;
/// `tuan_tu` = màu cuối là nhóm tuần tự (có chung đỉnh).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BangMau {
    pub thu_tu: Vec<u32>,
    pub dau: Vec<usize>,
    pub tuan_tu: bool,
}

/// Tô màu `thu_tu` (chỉ số ràng buộc) với `dinh(j)` = đỉnh của ràng buộc j (u32::MAX = bỏ), `so_dinh` đỉnh.
pub fn to_mau(thu_tu: &[u32], so_dinh: usize, dinh: impl Fn(u32) -> [u32; 4]) -> BangMau {
    let mut mat_na = vec![0u64; so_dinh];
    let mut mau = Vec::with_capacity(thu_tu.len());
    let mut so_mau = 0usize;
    for &j in thu_tu {
        let p = dinh(j);
        let dung = p.iter().filter(|&&i| (i as usize) < so_dinh).fold(0u64, |m, &i| m | mat_na[i as usize]);
        let c = (!dung).trailing_zeros() as usize;
        let c = if c < MAU_TOI_DA { c } else { MAU_TOI_DA };
        if c < MAU_TOI_DA {
            p.iter().filter(|&&i| (i as usize) < so_dinh).for_each(|&i| mat_na[i as usize] |= 1 << c);
        }
        so_mau = so_mau.max(c + 1);
        mau.push(c as u8);
    }
    let mut dem = vec![0usize; so_mau + 1];
    mau.iter().for_each(|&c| dem[c as usize + 1] += 1);
    for c in 0..so_mau {
        dem[c + 1] += dem[c];
    }
    let mut con = dem.clone();
    let mut ra = vec![0u32; thu_tu.len()];
    for (&j, &c) in thu_tu.iter().zip(&mau) {
        ra[con[c as usize]] = j;
        con[c as usize] += 1;
    }
    BangMau { thu_tu: ra, dau: dem, tuan_tu: so_mau > MAU_TOI_DA }
}
