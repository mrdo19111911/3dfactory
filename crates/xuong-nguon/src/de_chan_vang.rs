//! Test `de_chan` trên Antonia E thật (nguồn `newcharmorph/du_lieu/antonia_e.npz`, chỉ đọc). Thiếu file → "BỎ QUA"
//! (`XUONG_VANG_BAT_BUOC=1` → hỏng). Kiểm theo TỈ LỆ, không theo số mét riêng của model.

use super::*;
use crate::dung::tu_newcharmorph;
use crate::dung::vang::{antonia_e, tham_so_tep};
use crate::kieu::ThamSo;
use crate::thanh::vang::goc_du_an;
use xuong_kieu::kieu::TuyChonDung;

fn co_nguon() -> bool {
    if goc_du_an().join("newcharmorph/du_lieu/antonia_e.npz").exists() {
        return true;
    }
    assert!(std::env::var_os("XUONG_VANG_BAT_BUOC").is_none_or(|v| v != "1"), "thiếu newcharmorph/du_lieu/antonia_e.npz");
    println!("BỎ QUA: thiếu newcharmorph/du_lieu/antonia_e.npz");
    false
}

fn mm(v: f32) -> f32 {
    v * 1000.0
}

/// Đo một bên; trả 4 điểm thế giới [got_trong, got_ngoai, mui_trong, mui_ngoai].
fn do_ben(ten: &str, kq: &crate::kieu::KetQuaDung, de: &DeBanChan, trai: bool) -> [Vec3; 4] {
    let nv = &kq.nv;
    let k = &nv.khung;
    let (tf, tt) = if trai { (TenVrm::LeftFoot, TenVrm::LeftToes) } else { (TenVrm::RightFoot, TenVrm::RightToes) };
    let (foot, toe) = (k.vrm_xuong(tf).unwrap(), k.vrm_xuong(tt).unwrap());
    let m = k.xuong[foot].nghi;
    let w = [de.got_trong, de.got_ngoai, de.mui_trong, de.mui_ngoai].map(|p| m.transform_point3(p));
    // Chiều dài bàn chân thật = bề trải của đỉnh bàn chân theo trục dọc; sàn = đỉnh thấp nhất của chúng.
    let d = k.dau(toe) - k.dau(foot);
    let u = Vec3::new(d.x, 0.0, d.z).normalize();
    let da = nv.da.as_ref().unwrap();
    let (mut lo, mut hi, mut y_min, mut y_max) = (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY);
    for (i, q) in nv.dinh.iter().enumerate() {
        if troi(da, i).is_some_and(|b| b as usize == foot || b as usize == toe) {
            let s = (*q - k.dau(foot)).dot(u);
            (lo, hi, y_min, y_max) = (lo.min(s), hi.max(s), y_min.min(q.y), y_max.max(q.y));
        }
    }
    let dai = hi - lo;
    let (got, mui) = (de.nua_ngang_got() * 2.0, de.nua_ngang_mui() * 2.0);
    println!("{ten}: dài {:.1} mm, cao {:.1} mm | gót ngang {:.1} mm ({:.0}%), mũi ngang {:.1} mm ({:.0}%)", mm(dai), mm(y_max - y_min), mm(got), 100.0 * got / dai, mm(mui), 100.0 * mui / dai);
    for (t, p, l) in [("got_trong", w[0], de.got_trong), ("got_ngoai", w[1], de.got_ngoai), ("mui_trong", w[2], de.mui_trong), ("mui_ngoai", w[3], de.mui_ngoai)] {
        println!("  {t}: cục bộ ({:.1}, {:.1}, {:.1}) mm, cao hơn sàn {:.2} mm", mm(l.x), mm(l.y), mm(l.z), mm(p.y - y_min));
        assert!(p.y - y_min <= TI_LE_DE * (y_max - y_min) + 1e-6, "{t} cách sàn quá {TI_LE_DE} chiều cao");
        let gan = nv.dinh.iter().map(|q| q.distance(p)).fold(f32::INFINITY, f32::min);
        assert!(gan < 1e-4, "{t} không trùng đỉnh lưới thật ({gan})");
    }
    assert!(got > 0.0 && mui > 0.0 && got < mui, "gót phải hẹp hơn mũi");
    assert!((0.25..=0.55).contains(&(mui / dai)), "bề ngang mũi {:.0}% dài bàn chân", 100.0 * mui / dai);
    assert!(got / dai > 0.08, "gót quá hẹp");
    // Trong gần mặt phẳng giữa hơn ngoài.
    assert!(w[0].x.abs() < w[1].x.abs() && w[2].x.abs() < w[3].x.abs());
    w
}

fn thu_bo(ten: &str, ps: &ThamSo, dung_sai: f32) {
    let tc = TuyChonDung { ha_tay_do: 0.0, so_xuong_moi_dinh: 0 };
    let kq = tu_newcharmorph(&antonia_e(), ps, &tc).unwrap();
    let de = de_hai_chan(&kq).unwrap();
    let (t, p) = (do_ben(&format!("{ten} trái"), &kq, &de.trai.unwrap(), true), do_ben(&format!("{ten} phải"), &kq, &de.phai.unwrap(), false));
    // Ảnh gương: lật x của bên phải, so với bên trái (cùng thứ tự trong/ngoài).
    let lech = (0..4).map(|i| (t[i] - Vec3::new(-p[i].x, p[i].y, p[i].z)).length()).fold(0.0f32, f32::max);
    println!("{ten}: lệch gương lớn nhất {:.2} mm", mm(lech));
    assert!(lech <= dung_sai, "{ten}: lệch gương {:.2} mm > {:.2} mm", mm(lech), mm(dung_sai));
}

#[test]
fn antonia_mac_dinh_doi_xung() {
    if co_nguon() {
        thu_bo("mặc định", &ThamSo::default(), 1e-3);
    }
}

#[test]
fn antonia_makima() {
    if co_nguon() {
        thu_bo("makima", &tham_so_tep("tham_so_makima.json"), 8e-3);
    }
}
