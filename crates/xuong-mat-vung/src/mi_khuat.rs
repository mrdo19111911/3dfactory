//! Đỉnh da KHUẤT TRONG NHÃN CẦU ở tư thế nghỉ (MAT-5.2): lưới nguồn có lớp lót mí (kết mạc mô hình hoá thô)
//! nằm trong khối nhãn cầu. Vùng mí không dùng các đỉnh này để đo góc khép (`mi_truong`) và không đòi chúng
//! cách nhãn cầu (`mi_day`).

use crate::nhan_cau_hinh::{tia_xa, MatCau};
use crate::vung_chung::NenVung;

/// `an[i]` = đỉnh da `i` gần tâm một nhãn cầu hơn điểm trúng xa nhất trên tia tâm → đỉnh (tức nằm trong cầu).
pub fn khuat(nen: &NenVung, mat: &[MatCau; 2]) -> Vec<bool> {
    nen.dinh.iter().zip(&nen.la_da).map(|(p, &da)| {
        da && mat.iter().any(|m| {
            let d = *p - m.tam;
            let r = d.length();
            r < m.r_lon_nhat() && r > 1e-9 && tia_xa(&nen.dinh, &m.tam_giac, m.tam, d / r).is_some_and(|xa| r < xa)
        })
    }).collect()
}
