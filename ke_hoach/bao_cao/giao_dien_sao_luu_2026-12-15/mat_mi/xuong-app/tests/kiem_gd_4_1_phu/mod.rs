//! Hàm dựng dữ liệu của `kiem_gd_4_1` (chỉ dời từ file gốc).

use std::path::PathBuf;
use xuong_app::kieu::*;

pub fn thu_muc(ten: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot2").join(ten);
    std::fs::create_dir_all(&d).unwrap();
    d
}

pub fn xs(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

/// f32 hữu hạn bất kỳ (lấy ngẫu nhiên theo bit, bỏ NaN/vô cực).
pub fn f32_bat_ky(s: &mut u64) -> f32 {
    loop {
        let f = f32::from_bits((xs(s) >> 20) as u32);
        if f.is_finite() {
            return f;
        }
    }
}

pub fn du_an_day(hat: u64, so: usize) -> DuAn {
    let mut s = hat.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut d = DuAn::default();
    for i in 0..so {
        d.than.insert(format!("than{i}"), f32_bat_ky(&mut s));
        d.mat.insert(format!("mat{i}"), f32_bat_ky(&mut s));
        d.nut_gat_tay.insert(format!("g{i}"), f32_bat_ky(&mut s));
        d.xoay_tay.insert(format!("x{i}"), Quat::from_xyzw(f32_bat_ky(&mut s), f32_bat_ky(&mut s), f32_bat_ky(&mut s), f32_bat_ky(&mut s)));
        d.do_mac.insert(format!("đồ {i}"));
    }
    d.toc = Some("tóc \"dài\"\n\t\\ 😀".into());
    d.clip = Some(String::new());
    d.giay = f32_bat_ky(&mut s);
    d.may_quay = Some([f32_bat_ky(&mut s), 1.0, -0.0, 3.5, 4.5, 5.5]);
    d.cai_dat = CaiDatTang { cach_gan: CachGanDa::Cor, mo_phong_vai: true };
    d
}

pub fn bit_giong(a: &DuAn, b: &DuAn) -> bool {
    let m = |x: &std::collections::BTreeMap<String, f32>| x.iter().map(|(k, v)| (k.clone(), v.to_bits())).collect::<Vec<_>>();
    let q = |x: &DuAn| x.xoay_tay.iter().map(|(k, v)| (k.clone(), v.to_array().map(f32::to_bits))).collect::<Vec<_>>();
    m(&a.than) == m(&b.than) && m(&a.mat) == m(&b.mat) && m(&a.nut_gat_tay) == m(&b.nut_gat_tay) && q(a) == q(b) && a.giay.to_bits() == b.giay.to_bits()
}