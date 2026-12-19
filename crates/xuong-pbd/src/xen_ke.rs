//! Xếp XEN KẼ thứ tự ràng buộc (gói tối ưu VAI-1.9): Gauss–Seidel tuần tự, nên hai ràng buộc gần nhau trong
//! thứ tự mà chung một đỉnh thì cái sau phải chờ cái trước ghi xong (chuỗi phụ thuộc: kéo sqrt → chia → ghi
//! ~40 chu kỳ, uốn ~150 chu kỳ) — CPU không chạy chồng được. Xếp lại tham lam: từ danh sách theo thứ tự mong
//! muốn, mỗi lần lấy ràng buộc ĐẦU TIÊN trong `cua_so` ứng viên kế tiếp không chung đỉnh với `nhin_lai`
//! ràng buộc vừa xếp (không có thì lấy ứng viên đầu). Thứ tự gốc lệch tối đa ~`cua_so` chỗ.
//! Xác định hoàn toàn (không ngẫu nhiên, không HashMap).

/// (cửa sổ, nhìn lại) cho KÉO. Đo (dải 20 cm, 16 × 1; lưới 5k): (8, 1) giữ nguyên giãn max 2,64 % và kéo
/// 172 → 118 µs/lượt; nhìn lại 2–4 thì giãn lên 3–5 % (lệch thứ tự "từ ghim ra" quá nhiều), không nhanh hơn.
pub const XEN_KEO: (usize, usize) = (8, 1);

/// Xếp lại `thu_tu` (chỉ số ràng buộc) với `dinh(j)` = các đỉnh của ràng buộc j (độ dài ≤ 4; phần thừa
/// = u32::MAX bị bỏ qua); `(cua_so, nhin_lai)` như đầu file (nhin_lai ≥ 1).
pub fn xen_ke(thu_tu: &[u32], dinh: impl Fn(u32) -> [u32; 4], (cua_so, nhin_lai): (usize, usize)) -> Vec<u32> {
    let mut cho: Vec<u32> = thu_tu.to_vec();
    let mut dau = 0usize; // cho[..dau] đã lấy hết (đánh dấu u32::MAX).
    let mut gan: Vec<[u32; 4]> = vec![[u32::MAX; 4]; nhin_lai.max(1)];
    let mut ra = Vec::with_capacity(thu_tu.len());
    let chung = |p: &[u32; 4], gan: &[[u32; 4]]| p.iter().filter(|&&i| i != u32::MAX).any(|i| gan.iter().any(|q| q.contains(i)));
    while ra.len() < thu_tu.len() {
        while cho[dau] == u32::MAX {
            dau += 1;
        }
        let (mut chon, mut xet, mut i) = (dau, 0, dau);
        while i < cho.len() && xet < cua_so {
            if cho[i] != u32::MAX {
                if !chung(&dinh(cho[i]), &gan) {
                    chon = i;
                    break;
                }
                xet += 1;
            }
            i += 1;
        }
        let j = cho[chon];
        cho[chon] = u32::MAX;
        gan.rotate_right(1);
        gan[0] = dinh(j);
        ra.push(j);
    }
    ra
}
