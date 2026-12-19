//! Hàm lưới thuần dùng cho kho GPU (không GPU): lọc tam giác hỏng, danh sách cạnh khung dây.
//! Test ở `kho_luoi_thu.rs`.

use std::borrow::Cow;

/// Bỏ các tam giác trỏ ra ngoài `so_dinh` (file hỏng) để GPU không đọc bậy. Lưới lành thì không sao chép gì.
pub fn tam_hop_le(tam: &[[u32; 3]], so_dinh: usize) -> Cow<'_, [[u32; 3]]> {
    let tot = |t: &[u32; 3]| t.iter().all(|&i| (i as usize) < so_dinh);
    if tam.iter().all(tot) {
        Cow::Borrowed(tam)
    } else {
        Cow::Owned(tam.iter().filter(|t| tot(t)).copied().collect())
    }
}

/// Danh sách cạnh (cặp chỉ số) của lưới tam giác, mỗi cạnh một lần.
pub fn canh_tu_tam(tam: &[[u32; 3]]) -> Vec<u32> {
    let mut khoa: Vec<u64> = Vec::with_capacity(tam.len() * 3);
    for t in tam {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if a != b {
                khoa.push(((a.min(b) as u64) << 32) | a.max(b) as u64);
            }
        }
    }
    khoa.sort_unstable();
    khoa.dedup();
    khoa.iter().flat_map(|k| [(k >> 32) as u32, *k as u32]).collect()
}
