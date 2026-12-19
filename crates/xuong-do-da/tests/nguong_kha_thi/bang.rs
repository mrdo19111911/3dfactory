//! In bảng ô: số tam giác trong vùng ô, chỉ số đo, ngưỡng P, trượt gì.
use xuong_do_da::kieu::*;

pub fn ngat(x: Option<f32>) -> String {
    x.map_or("-".into(), |v| format!("{v:.2}"))
}
pub fn ngat_u(x: Option<u32>) -> String {
    x.map_or("-".into(), |v| v.to_string())
}

/// Một dòng ô: tên, tam giác vùng, V, lật/xuyên/bẹp (kèm ngưỡng), lồi, cạnh, trượt.
pub fn dong(ten: &str, tri: usize, o: &KetQuaTuThe) -> String {
    let (c, g) = (&o.chi_so, &o.nguong);
    format!(
        "{ten:<34} tri={tri:<5} V {:.3}[{},{}] lat {}/{} xuyen {}/{} bep {}/{} ({:.1}%) nep {} gian2 {} canh {:.2}/{:.2} loi {:.1}/{} lom {:.1} r {:.3} | {:?}",
        c.v_v0, ngat(g.v_min), ngat(g.v_max), c.lat, ngat_u(g.lat_max), c.xuyen_them, ngat_u(g.xuyen_max),
        c.bep05, ngat_u(g.bep05_max), 100.0 * c.bep05 as f32 / tri.max(1) as f32, c.nep_moi, c.gian2,
        c.canh_min, c.canh_max, c.loi_mm, ngat(g.loi_max_mm), c.lom_mm, c.r_r0, o.truot
    )
}
