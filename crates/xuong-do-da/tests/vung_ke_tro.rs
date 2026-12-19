//! Đợt 14b — gốc trỏ đã THỬ vung_ke (ngưỡng kề 0,1) rồi RÚT LẠI (vùng mù; `ke_hoach/bao_cao/da_nen_v6e.md`). Hai ô nam_tay f_index.01 T/P
//! dùng thước CŨ:
//! - `goc_tro_thuoc_cu`: `chuan_bi_vung_o` = `chuan_bi_vung` (cùng tập đỉnh), lồi/lõm cổng = thước cũ từng bit (13,339116 / -4,0849905 bên trái).
//! - `phan_bo_nguong` (căn cứ lý do rút): ngưỡng 0,1 loại gần nửa số đỉnh vùng đo; lồi còn lại chỉ 0,75 mm.
//! Chạy: `cargo test -p xuong-do-da --release --test vung_ke_tro -- --nocapture --test-threads=1`.

mod chung_cong;
#[path = "vung_ke_chung/ca.rs"]
mod ca;

use ca::nam_tay;
use xuong_do_da::cong::vung_ke::{mat_na_ke, trong_so_ke};
use xuong_do_da::cong::{chuan_bi_vung, chuan_bi_vung_o, do_mot_o_voi};
use xuong_do_da::nen_o::{la_vung_ke, nen_o_voi, BoNen};

#[test]
#[cfg_attr(debug_assertions, ignore = "chạy bằng --release")]
fn goc_tro_thuoc_cu() {
    let c = nam_tay();
    let mut n = 0;
    for (vr, v) in c.o.iter().filter(|(vr, _)| vr.ends_with("IndexProximal")) {
        assert!(!la_vung_ke("nam_tay", vr), "gốc trỏ không thuộc O_VUNG_KE");
        let (a, b) = (chuan_bi_vung(&c.nv, v), chuan_bi_vung_o(&c.nv, v, "nam_tay"));
        assert_eq!((a.dinh_mom.clone(), a.ban_kinh_mom.to_bits()), (b.dinh_mom.clone(), b.ban_kinh_mom.to_bits()));
        let cs = do_mot_o_voi(&c.nv, &b, &c.m, &c.tg, &c.p, false);
        let nen = nen_o_voi(BoNen::V6, "nam_tay", vr).unwrap();
        println!("{vr}: lồi {:?} lõm {:?}; nền lồi {:?} lõm {:?}", cs.loi_mm, cs.lom_mm, nen.loi, nen.lom);
        let (l, m) = if vr.starts_with("left") { (13.339116f32, -4.0849905f32) } else { (13.339039, -4.0847588) };
        assert_eq!((nen.loi, nen.lom), (Some(l), Some(m)), "nền v6 gốc trỏ = trước v6e");
        assert!((cs.loi_mm - l).abs() < 2e-3 && (cs.lom_mm - m).abs() < 2e-3);
        n += 1;
    }
    assert_eq!(n, 2);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "chạy bằng --release")]
fn phan_bo_nguong() {
    let c = nam_tay();
    let da = c.nv.da.as_ref().unwrap();
    for (vr, v) in c.o.iter().filter(|(vr, _)| vr.ends_with("IndexProximal")) {
        let vd = chuan_bi_vung(&c.nv, v);
        let (m, c1, bk) = (mat_na_ke(&c.nv.khung, v.xuong), c.tg[v.xuong].w_axis.truncate(), vd.ban_kinh_mom);
        let l: Vec<(f32, f64)> = vd.dinh_mom.iter().filter(|&&i| c.nv.dinh[i as usize].distance(vd.tam_nghi) < bk)
            .map(|&i| ((c.p[i as usize].distance(c1) - c.nv.dinh[i as usize].distance(vd.tam_nghi)) * 1e3, trong_so_ke(da, i as usize, &m))).collect();
        let at = |t: f64| l.iter().filter(|x| x.1 < t).map(|x| x.0).fold(f32::NEG_INFINITY, f32::max);
        let bo = l.iter().filter(|x| x.1 >= 0.1).count();
        println!("{vr}: {} đỉnh; ngưỡng 0,1 bỏ {bo} ({:.0} %), lồi còn {:.2}; ngưỡng 0,5 lồi {:.2}", l.len(), 100.0 * bo as f64 / l.len() as f64, at(0.1), at(0.5));
        assert!(bo * 10 > l.len() * 3 && at(0.1) < 1.0 && at(0.5) > 10.0);
    }
}
