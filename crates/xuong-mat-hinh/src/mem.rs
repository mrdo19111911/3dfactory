//! Làm mềm biên mặt nạ (MAT-2.3): mặt nạ Gauss cắt ở `cat` có bước nhảy `cat` ngay biên; ánh xạ lại
//! w' = smoothstep((w − cat)/(1 − cat)) để trọng số về 0 liên tục (đạo hàm 0) ở biên, đỉnh w = 1 giữ 1.

use crate::kieu::MatNa;

/// Mặt nạ cùng chỉ số, trọng số đã làm mềm biên. `cat` ≤ 0 hoặc ≥ 1: chỉ kẹp trọng số vào [0, 1].
pub fn mem_bien(m: &MatNa, cat: f32) -> MatNa {
    let trong_so = m
        .trong_so
        .iter()
        .map(|&w| {
            if !(cat > 0.0 && cat < 1.0) {
                return w.clamp(0.0, 1.0);
            }
            let t = ((w - cat) / (1.0 - cat)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        })
        .collect();
    MatNa { chi_so: m.chi_so.clone(), trong_so }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn bien_ve_0_giua_giu_1() {
        let m = MatNa { chi_so: vec![0, 1, 2], trong_so: vec![0.01, 1.0, 0.5] };
        let r = mem_bien(&m, 0.01);
        assert_eq!(r.chi_so, m.chi_so);
        assert_eq!(r.trong_so[0], 0.0);
        assert_eq!(r.trong_so[1], 1.0);
        assert!(r.trong_so[2] > 0.4 && r.trong_so[2] < 0.6);
        assert_eq!(mem_bien(&m, 0.0).trong_so, m.trong_so);
    }
}
