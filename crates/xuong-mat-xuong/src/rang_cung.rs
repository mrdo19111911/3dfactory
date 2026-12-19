//! Lưới răng là vật CỨNG bằng cấu trúc (MAT-6.1, phương án A). Luật chung, không chỉ số đỉnh/toạ độ:
//! - Mảnh lưới (`VaoTrongSo::manh`, vd theo vật liệu) là MẢNH DA khi có ít nhất một đỉnh có cạnh da; đỉnh thuộc
//!   mảnh da là đỉnh da (kể cả đỉnh nằm kẹp giữa lưới răng nên không có cạnh da) → luật "xương trong miệng không
//!   lái da" (`trong_so::bo_trong_mieng`) áp cho mọi đỉnh của mảnh da.
//! - Mảnh KHÔNG phải da mà xương có tổng trọng số rigify lớn nhất trên cả mảnh là xương răng (gốc tên `teeth`):
//!   mọi đỉnh của mảnh chỉ nghe đúng xương đó, trọng số 1 (xương da, `head`, lưỡi không lái đỉnh lưới răng). Một
//!   xương cứng ⇒ cả mảnh đi theo một biến đổi cứng, nên lệch khỏi chuyển động cứng = 0 (tới làm tròn).
//! - Lưỡi (`tongue*`) mềm nên không áp; mảnh mắt (xương lớn nhất `eye.*`) không đổi.
//!
//! Độ phức tạp O(số ô rigify + số đỉnh · log số mảnh).

use crate::trong_so::Hang;
use std::collections::BTreeMap;

/// Gốc tên xương răng (vật cứng). Lưỡi không ở đây (không cứng).
pub const GOC_RANG: &str = "teeth";

/// Xương `ten` là xương răng (gốc tên trước dấu chấm = `GOC_RANG`).
pub fn la_xuong_rang(ten: &str) -> bool {
    ten.split('.').next() == Some(GOC_RANG)
}

/// Phân mảnh: trả (`la_da[i]` = đỉnh i thuộc mảnh da, `cung[i]` = xương răng duy nhất của đỉnh i nếu nó thuộc
/// mảnh răng). `rig` là hàng rigify THÔ (chỉ số trong `la_rang`), `co_canh_da[i]` = đỉnh có cạnh da.
/// Hoà tổng trọng số: lấy xương chỉ số nhỏ hơn (tất định). Mảng ngắn hơn số đỉnh: phần thiếu coi là false/rỗng.
pub fn phan_manh(manh: &[u32], co_canh_da: &[bool], rig: &[Hang], la_rang: &[bool]) -> (Vec<bool>, Vec<Option<u32>>) {
    let n = manh.len();
    let mut tong: BTreeMap<u32, (bool, BTreeMap<u32, f64>)> = BTreeMap::new();
    for (i, &m) in manh.iter().enumerate() {
        let o = tong.entry(m).or_default();
        o.0 |= co_canh_da.get(i).copied().unwrap_or(false);
        for &(b, w) in rig.get(i).map_or(&[][..], |h| &h[..]) {
            *o.1.entry(b).or_default() += w as f64;
        }
    }
    let xuong_manh: BTreeMap<u32, Option<u32>> = tong
        .iter()
        .map(|(&m, (da, t))| {
            // BTreeMap duyệt theo chỉ số tăng; giữ xương trước khi hoà (`>=`) → xương nhỏ hơn.
            let lon = t.iter().fold(None::<(u32, f64)>, |a, (&b, &w)| match a {
                Some((_, wa)) if wa >= w => a,
                _ => Some((b, w)),
            });
            let cung = lon.filter(|&(b, w)| !*da && w > 0.0 && la_rang.get(b as usize).copied().unwrap_or(false)).map(|x| x.0);
            (m, cung)
        })
        .collect();
    let la_da = manh.iter().map(|m| tong.get(m).is_some_and(|o| o.0)).collect();
    let cung = (0..n).map(|i| xuong_manh.get(&manh[i]).copied().flatten()).collect();
    (la_da, cung)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn ten_xuong_rang() {
        assert!(la_xuong_rang("teeth.T") && la_xuong_rang("teeth.B") && la_xuong_rang("teeth"));
        assert!(!la_xuong_rang("tongue") && !la_xuong_rang("teethx.B") && !la_xuong_rang("lip.B.L"));
    }

    /// Xương: 0 = teeth.T, 1 = teeth.B, 2 = tongue, 3 = lip.B.L. Mảnh 0 = da (đỉnh 0 có cạnh da, đỉnh 1 kẹp giữa
    /// lưới răng không có cạnh da); mảnh 5 = răng trên; mảnh 7 = răng dưới có đỉnh nghe lưỡi nhiều hơn; mảnh 9 = lưỡi.
    #[test]
    fn phan_manh_rang_da_luoi() {
        let la_rang = [true, true, false, false];
        let manh = [0, 0, 5, 5, 7, 7, 7, 9, 9];
        let co_canh = [true, false, false, false, false, false, false, false, false];
        let rig: Vec<Hang> = vec![
            vec![(3, 1.0)],
            vec![(3, 0.6), (1, 0.4)],
            vec![(0, 1.0)],
            vec![(0, 0.6), (3, 0.3), (1, 0.1)],
            vec![(1, 1.0)],
            vec![(2, 0.66), (1, 0.34)],
            vec![(1, 0.5), (3, 0.5)],
            vec![(2, 1.0)],
            vec![(2, 0.9), (1, 0.1)],
        ];
        let (la_da, cung) = phan_manh(&manh, &co_canh, &rig, &la_rang);
        assert_eq!(la_da, vec![true, true, false, false, false, false, false, false, false]);
        assert_eq!(cung, vec![None, None, Some(0), Some(0), Some(1), Some(1), Some(1), None, None]);
    }

    #[test]
    fn hoa_lay_xuong_nho_va_mang_ngan() {
        let (_, cung) = phan_manh(&[4, 4], &[], &[vec![(1, 0.5)], vec![(0, 0.5)]], &[true, true]);
        assert_eq!(cung, vec![Some(0), Some(0)]);
        // Mảnh không có trọng số / thiếu hàng: không cứng, không panic.
        let (la_da, cung) = phan_manh(&[1, 2], &[false], &[], &[true]);
        assert_eq!((la_da, cung), (vec![false, false], vec![None, None]));
    }
}
