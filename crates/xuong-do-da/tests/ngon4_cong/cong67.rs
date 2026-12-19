//! Toàn cổng 67 ô (P + N) bằng đúng hàm cổng (`chay_cong_k`, LBS, #14, `CauHinhCong::default()`): so ứng viên với mốc —
//! ô đạt mốc mà trượt ở ứng viên, và chỉ số tệ hơn > 5 % theo từng ô (không đổi ngưỡng, không đổi cách chấm).
use xuong_do_da::kieu::*;
use xuong_kieu::kieu::NhanVat;

pub fn chay(nv: &NhanVat, cap: CapCong) -> KetQuaCong {
    xuong_do_da::cong::chay_cong_k(nv, &crate::chung_cong::lbs, &xuong_phu::chuoi::mac_dinh(), cap,
                                   &xuong_do_da::cong::CauHinhCong::default())
}

pub fn dat(kq: &KetQuaCong, tu_the: Option<&str>) -> usize {
    kq.o.iter().filter(|o| o.truot.is_empty() && tu_the.is_none_or(|t| o.tu_the == t)).count()
}

/// Các chỉ số "càng nhỏ càng tốt" của một ô: (tên, giá trị).
fn chi_so(c: &ChiSo) -> [(&'static str, f64); 10] {
    [("|V-1|", (c.v_v0 as f64 - 1.0).abs()), ("|r-1|", (c.r_r0 as f64 - 1.0).abs()), ("lat", c.lat as f64),
     ("xuyen", c.xuyen_them as f64), ("nep", c.nep_moi as f64), ("gian2", c.gian2 as f64), ("bep05", c.bep05 as f64),
     ("canh_max", c.canh_max as f64), ("loi_mm", c.loi_mm.max(0.0) as f64), ("lom_mm", c.lom_mm.abs() as f64)]
}

/// So `b` (ứng viên) với `a` (mốc): (số ô đạt→trượt, các dòng mô tả chỉ số tệ hơn > 5 %).
pub fn so(a: &KetQuaCong, b: &KetQuaCong) -> (usize, Vec<String>) {
    let mut te = Vec::new();
    let mut mat = 0;
    for (x, y) in a.o.iter().zip(&b.o) {
        if x.truot.is_empty() && !y.truot.is_empty() {
            mat += 1;
            te.push(format!("ĐẠT→TRƯỢT {} {} {:?}", y.tu_the, y.vung, y.truot));
        }
        for ((t, u), (_, v)) in chi_so(&x.chi_so).iter().zip(chi_so(&y.chi_so).iter()) {
            if *v > u * 1.05 + 1e-6 {
                te.push(format!("{} {} {t}: {u:.4} → {v:.4}{}", y.tu_the, y.vung, if y.truot.is_empty() { "" } else { " (ô trượt)" }));
            }
        }
    }
    (mat, te)
}

/// Một dòng tóm tắt cổng.
pub fn tom(ten: &str, p: &KetQuaCong, n: &KetQuaCong) -> String {
    let ck = p.chung.cat_k.as_ref().map(|c| (c.w_cat_max, c.lech_mm));
    format!("{ten}: P {}/{} (nắm {}/30) · N {}/{} · lệch T/P {:.3} mm · |V thân−1| {:.4} · cắt k {ck:?} · chung P {:?} N {:?}",
            dat(p, None), p.o.len(), dat(p, Some("nam_tay")), dat(n, None), n.o.len(), p.lech_trai_phai_mm, p.the_tich_than,
            p.chung.truot, n.chung.truot)
}
