//! Sắp xếp topo ỔN ĐỊNH: giữ thứ tự khai báo khi không có ràng buộc.

use std::collections::BTreeSet;

/// `phu_thuoc[i]` = các bước mà bước `i` cần chạy trước. Mỗi lượt chọn bước khai báo SỚM NHẤT đã đủ điều kiện.
/// Có vòng lặp thì trả `Err` kèm vị trí các bước còn kẹt.
pub(crate) fn sap_topo(phu_thuoc: &[BTreeSet<usize>]) -> Result<Vec<usize>, Vec<usize>> {
    let n = phu_thuoc.len();
    let mut xong = vec![false; n];
    let mut thu_tu = Vec::with_capacity(n);
    while thu_tu.len() < n {
        let san = (0..n).find(|&i| !xong[i] && phu_thuoc[i].iter().all(|&j| xong[j]));
        match san {
            Some(i) => {
                xong[i] = true;
                thu_tu.push(i);
            }
            None => return Err((0..n).filter(|&i| !xong[i]).collect()),
        }
    }
    Ok(thu_tu)
}

#[cfg(test)]
mod thu {
    use super::*;

    fn pt(ds: &[&[usize]]) -> Vec<BTreeSet<usize>> {
        ds.iter().map(|d| d.iter().copied().collect()).collect()
    }

    #[test]
    fn on_dinh() {
        assert_eq!(sap_topo(&pt(&[&[], &[], &[]])).unwrap(), vec![0, 1, 2]);
        assert_eq!(sap_topo(&pt(&[&[2], &[], &[]])).unwrap(), vec![1, 2, 0]);
        assert_eq!(sap_topo(&pt(&[&[1], &[2], &[]])).unwrap(), vec![2, 1, 0]);
    }

    #[test]
    fn vong_lap() {
        assert_eq!(sap_topo(&pt(&[&[], &[2], &[1]])), Err(vec![1, 2]));
        assert_eq!(sap_topo(&pt(&[&[0]])), Err(vec![0]));
    }
}
