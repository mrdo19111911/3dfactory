//! Chạy cổng 67 ô (đúng hàm cổng `chay_cong_k`, LBS, cấu hình cổng mặc định — nền N v6) và so ứng viên với mốc: ô đạt→trượt,
//! (ô, chỉ số) tệ hơn > 5 % (không đổi ngưỡng, không đổi cách chấm).
use xuong_do_da::kieu::*;
use xuong_kieu::kieu::NhanVat;

pub fn chay(nv: &NhanVat, cap: CapCong) -> KetQuaCong {
    xuong_do_da::cong::chay_cong_k(nv, &crate::chung_cong::lbs, &xuong_phu::chuoi::mac_dinh(), cap,
                                   &crate::chung_cong::ch_cong())
}

pub fn dat(kq: &KetQuaCong, tu_the: Option<&str>) -> usize {
    kq.o.iter().filter(|o| o.truot.is_empty() && tu_the.is_none_or(|t| o.tu_the == t)).count()
}

/// Chỉ số "càng nhỏ càng tốt" của một ô.
fn chi_so(c: &ChiSo) -> [(&'static str, f64); 10] {
    [("|V-1|", (c.v_v0 as f64 - 1.0).abs()), ("|r-1|", (c.r_r0 as f64 - 1.0).abs()), ("lat", c.lat as f64),
     ("xuyen", c.xuyen_them as f64), ("nep", c.nep_moi as f64), ("gian2", c.gian2 as f64), ("bep05", c.bep05 as f64),
     ("canh_max", c.canh_max as f64), ("loi_mm", c.loi_mm.max(0.0) as f64), ("lom_mm", c.lom_mm.abs() as f64)]
}

/// So `b` (ứng viên) với `a` (mốc): (số ô đạt→trượt, số ô trượt→đạt, dòng mô tả chỉ số tệ hơn > 5 %).
pub fn so(a: &KetQuaCong, b: &KetQuaCong) -> (usize, usize, Vec<String>) {
    let (mut mat, mut duoc, mut te) = (0, 0, Vec::new());
    for (x, y) in a.o.iter().zip(&b.o) {
        if x.truot.is_empty() && !y.truot.is_empty() {
            mat += 1;
            te.push(format!("ĐẠT→TRƯỢT {} {} {:?}", y.tu_the, y.vung, y.truot));
        }
        duoc += (!x.truot.is_empty() && y.truot.is_empty()) as usize;
        for ((t, u), (_, v)) in chi_so(&x.chi_so).iter().zip(chi_so(&y.chi_so).iter()) {
            if *v > u * 1.05 + 1e-6 {
                te.push(format!("{} {} {t}: {u:.4} → {v:.4}{}", y.tu_the, y.vung, if y.truot.is_empty() { "" } else { " (ô trượt)" }));
            }
        }
    }
    (mat, duoc, te)
}

/// In `DO` (mỗi dòng một số) cho các ô nắm tay tên bắt đầu bằng một trong `ds`.
pub fn in_o(nhan: &str, kq: &KetQuaCong, ds: &[&str]) {
    for o in kq.o.iter().filter(|o| o.tu_the == "nam_tay" && ds.iter().any(|d| o.vung.starts_with(d))) {
        let (c, k) = (&o.chi_so, format!("{nhan}_{}", o.vung));
        println!("DO {k}_V={:.4}", c.v_v0);
        println!("DO {k}_lat={}", c.lat);
        println!("DO {k}_loi={:.2}", c.loi_mm);
        println!("DO {k}_gian2={}", c.gian2);
        println!("DO {k}_dat={}", o.truot.is_empty() as u8);
        if !o.truot.is_empty() {
            println!("   {k} trượt {:?}", o.truot);
        }
    }
}
