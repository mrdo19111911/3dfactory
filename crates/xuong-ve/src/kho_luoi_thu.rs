//! Test thuần của `kho_luoi` (không cần GPU).

use super::*;
use std::borrow::Cow;

#[test]
fn canh_khong_lap() {
    // hai tam giác chung cạnh 1–2 → 5 cạnh
    assert_eq!(canh_tu_tam(&[[0, 1, 2], [2, 1, 3]]), vec![0, 1, 0, 2, 1, 2, 1, 3, 2, 3]);
    assert!(canh_tu_tam(&[]).is_empty());
    assert_eq!(canh_tu_tam(&[[4, 4, 5]]), vec![4, 5]);
}

#[test]
fn bo_tam_tro_ra_ngoai() {
    let tam = [[0, 1, 2], [1, 2, 9]];
    assert!(matches!(tam_hop_le(&tam, 10), Cow::Borrowed(_)));
    assert_eq!(&tam_hop_le(&tam, 3)[..], &[[0, 1, 2]]);
    assert!(tam_hop_le(&tam, 0).is_empty());
}
