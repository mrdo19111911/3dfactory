//! So hai kết quả cổng / hai bộ chỉ số ô: (ô đạt→trượt, ô trượt→đạt, (ô, chỉ số) tệ hơn > 5 %) — cùng 10 chỉ số "càng nhỏ
//! càng tốt" như `xuong-do-da/tests/ngon_cai_cong/so.rs` (không đổi ngưỡng, không đổi cách chấm).
use xuong_do_da::kieu::{ChiSo, KetQuaCong};

pub fn dat(kq: &KetQuaCong, tu_the: Option<&str>) -> usize {
    kq.o.iter().filter(|o| o.truot.is_empty() && tu_the.is_none_or(|t| o.tu_the == t)).count()
}

pub fn chi_so(c: &ChiSo) -> [(&'static str, f64); 10] {
    [("|V-1|", (c.v_v0 as f64 - 1.0).abs()), ("|r-1|", (c.r_r0 as f64 - 1.0).abs()), ("lat", c.lat as f64),
     ("xuyen", c.xuyen_them as f64), ("nep", c.nep_moi as f64), ("gian2", c.gian2 as f64), ("bep05", c.bep05 as f64),
     ("canh_max", c.canh_max as f64), ("loi_mm", c.loi_mm.max(0.0) as f64), ("lom_mm", c.lom_mm.abs() as f64)]
}

/// Các chỉ số của `b` tệ hơn `a` quá 5 % (mô tả).
pub fn te_hon(ten: &str, a: &ChiSo, b: &ChiSo) -> Vec<String> {
    chi_so(a).iter().zip(chi_so(b).iter()).filter(|((_, u), (_, v))| *v > u * 1.05 + 1e-6)
        .map(|((t, u), (_, v))| format!("{ten} {t}: {u:.4} → {v:.4}")).collect()
}

/// So `b` (bật) với `a` (tắt): (ô đạt→trượt, số ô trượt→đạt, dòng (ô, chỉ số) tệ > 5 %).
pub fn so(a: &KetQuaCong, b: &KetQuaCong) -> (Vec<String>, usize, Vec<String>) {
    let (mut mat, mut duoc, mut te) = (Vec::new(), 0, Vec::new());
    for (x, y) in a.o.iter().zip(&b.o) {
        if x.truot.is_empty() && !y.truot.is_empty() {
            mat.push(format!("{} {} {:?}", y.tu_the, y.vung, y.truot));
        }
        duoc += usize::from(!x.truot.is_empty() && y.truot.is_empty());
        te.extend(te_hon(&format!("{} {}", y.tu_the, y.vung), &x.chi_so, &y.chi_so));
    }
    (mat, duoc, te)
}

/// Một dòng ô cho bảng.
pub fn dong(c: &ChiSo) -> String {
    format!("V {:.3} lat {} loi {:.2} lom {:.2} gian2 {} bep {} nep {} xuyen {} canh {:.2}/{:.2}",
            c.v_v0, c.lat, c.loi_mm, c.lom_mm, c.gian2, c.bep05, c.nep_moi, c.xuyen_them, c.canh_min, c.canh_max)
}
