//! Bảng âm vị → viseme (MAT-8.3): 21 âm vị rút gọn → 15 viseme OVR; P, B, M → PP.

use crate::kieu::{AmVi, Viseme};

/// Viseme của một âm vị.
pub fn sang_viseme(a: AmVi) -> Viseme {
    use AmVi::*;
    match a {
        Im => Viseme::Sil,
        P | B | M => Viseme::Pp,
        F | V => Viseme::Ff,
        Th => Viseme::Th,
        T | D => Viseme::Dd,
        K | G => Viseme::Kk,
        Ch => Viseme::Ch,
        S => Viseme::Ss,
        N | L => Viseme::Nn,
        R => Viseme::Rr,
        A => Viseme::Aa,
        E => Viseme::E,
        I => Viseme::Ih,
        O => Viseme::Oh,
        U => Viseme::Ou,
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn moi_mim() {
        assert_eq!(sang_viseme(AmVi::M), Viseme::Pp);
        assert_eq!(sang_viseme(AmVi::Im), Viseme::Sil);
    }

    /// MAT-8.3: P, B, M (bộ "PP/BB/MM") đều vào viseme PP, và chỉ ba âm vị đó; mọi viseme đều có âm vị dẫn tới.
    #[test]
    fn pp_bb_mm_va_du_15() {
        let pp: Vec<AmVi> = AmVi::TAT_CA.into_iter().filter(|a| sang_viseme(*a) == Viseme::Pp).collect();
        assert_eq!(pp, [AmVi::P, AmVi::B, AmVi::M]);
        assert!(Viseme::TAT_CA.iter().all(|v| AmVi::TAT_CA.iter().any(|a| sang_viseme(*a) == *v)));
    }
}
