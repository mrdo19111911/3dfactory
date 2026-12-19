//! Quét lưới Close × jawOpen: xuyên TUYỆT ĐỐI (lưới nghỉ đã gỡ cặp môi cài sẵn, 2026-12-11 — không trừ cặp nghỉ hay
//! cặp của jaw một mình), cả hai kiểu đo (có nhãn, không nhãn) của `do_cat`.

use super::ca::Ca;
use crate::do_cat::DoCat;
use xuong_mat::bien_do::XUYEN_MOI_MM;
use xuong_mat::kieu::NutArkit::{JawOpen, MouthClose};

/// Một ô: (Close, jawOpen, số cặp sâu > ngưỡng, sâu nhất mm).
pub type O = (f32, f32, usize, f32);

/// Mọi ô của lưới `dong` × `ham`.
pub fn quet(ca: &Ca, dc: &DoCat, dong: &[f32], ham: &[f32]) -> Vec<O> {
    let mut ra = Vec::with_capacity(dong.len() * ham.len());
    for &j in ham {
        for &c in dong {
            let x = dc.xuyen(&ca.ap(&[(JawOpen, j), (MouthClose, c)]), XUYEN_MOI_MM * 1e-3);
            ra.push((c, j, x.so_qua, x.sau * 1e3));
        }
    }
    ra
}

/// In bảng theo từng mức Close: các ô có cặp sâu > ngưỡng "j:số/sâu", và sâu nhất của hàng.
pub fn in_bang(o: &[O]) {
    let mut dong: Vec<f32> = o.iter().map(|x| x.0).collect();
    dong.sort_by(f32::total_cmp);
    dong.dedup();
    for c in dong {
        let hang: Vec<&O> = o.iter().filter(|x| x.0 == c).collect();
        let max = hang.iter().map(|x| x.3).fold(0.0f32, f32::max);
        let co: Vec<String> = hang.iter().filter(|x| x.2 > 0).map(|x| format!("{:.3}:{}/{:.2}", x.1, x.2, x.3)).collect();
        println!("Close {c:.3}: sâu nhất {max:.3} mm | {}", if co.is_empty() { "sạch".into() } else { co.join(" ") });
    }
}
