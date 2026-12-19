//! Chấm các ô nắm tay của một tư thế bằng ĐÚNG thước + ngưỡng P của cổng (`do_mot_o`, `nguong_o_voi`, `nhan_mm`, `kiem`),
//! và đo CỤM LẬT THỰC (hợp tam giác lật của các ô, không đếm lặp; thành phần liên thông theo đỉnh chung).
use std::collections::{BTreeSet, HashMap};

use crate::ctx::Ca;
use xuong_do_da::cong::do_mot_o;
use xuong_do_da::kieu::CapCong;
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nhan_mm};
use xuong_do_da::tu_the_chuan::TuTheChuan;

/// Kết quả một tư thế: mỗi tay (trái, phải).
#[derive(Debug, Default, Clone)]
pub struct KqTay {
    pub o_dat: usize,
    pub o_tong: usize,
    pub lat_o: usize,
    pub lat_thuc: usize,
    pub cum: usize,
}

fn goc(c: &mut HashMap<u32, u32>, mut x: u32) -> u32 {
    loop {
        let p = *c.entry(x).or_insert(x);
        if p == x { return x }
        let g = *c.entry(p).or_insert(p);
        c.insert(x, g);
        x = g;
    }
}

fn so_thanh_phan(tam: &BTreeSet<[u32; 3]>) -> usize {
    let mut cha: HashMap<u32, u32> = HashMap::new();
    for t in tam {
        for v in [t[1], t[2]] {
            let (r, a) = (goc(&mut cha, v), goc(&mut cha, t[0]));
            cha.insert(r, a);
        }
    }
    let ks: Vec<u32> = cha.keys().copied().collect();
    ks.into_iter().map(|x| goc(&mut cha, x)).collect::<BTreeSet<_>>().len()
}

/// Chấm tư thế `t` trên `ca` (cấp P, nền V5 như `CauHinhCong::default()`): [trái, phải].
pub fn cham(ca: &Ca, t: &TuTheChuan) -> [KqTay; 2] {
    let d = ca.dang(t);
    let s = xuong_do_da::cong::ban_kinh_vung::ti_le_co(&ca.nv.dinh);
    let mut kq = [KqTay::default(), KqTay::default()];
    let mut hop: [BTreeSet<[u32; 3]>; 2] = Default::default();
    for (_, b, vd) in &ca.o {
        let b = *b as usize;
        let cs = do_mot_o(&ca.nv, vd, &d.mtd, &d.tg, &d.dinh);
        let vrm = ca.nv.khung.vrm_cua(vd.vung.xuong).map(|x| x.ten()).unwrap_or("");
        let ng = nhan_mm(&nguong_o_voi(BoNen::V5, "nam_tay", vrm, CapCong::P), s);
        kq[b].o_tong += 1;
        kq[b].o_dat += kiem(&cs, &ng).is_empty() as usize;
        kq[b].lat_o += cs.lat as usize;
        let m = xuong_do_da::lat::mat_na_lat(&ca.nv, &d.mtd, &d.dinh, &vd.tam_nhom);
        hop[b].extend(vd.tam_nhom.iter().zip(m).filter(|(_, l)| *l).map(|(t, _)| *t));
    }
    for b in 0..2 {
        kq[b].lat_thuc = hop[b].len();
        kq[b].cum = so_thanh_phan(&hop[b]);
    }
    kq
}

/// Trạng thái từng ô nắm tay của tư thế `t`: (tên ô, tay, đạt P?, mô tả chỉ số chính).
pub fn trang_thai(ca: &Ca, t: &TuTheChuan) -> Vec<(String, usize, bool, String)> {
    let d = ca.dang(t);
    let s = xuong_do_da::cong::ban_kinh_vung::ti_le_co(&ca.nv.dinh);
    ca.o.iter().map(|(ten, b, vd)| {
        let cs = do_mot_o(&ca.nv, vd, &d.mtd, &d.tg, &d.dinh);
        let vrm = ca.nv.khung.vrm_cua(vd.vung.xuong).map(|x| x.ten()).unwrap_or("");
        let ng = nhan_mm(&nguong_o_voi(BoNen::V5, "nam_tay", vrm, CapCong::P), s);
        let truot = kiem(&cs, &ng);
        (ten.clone(), *b as usize, truot.is_empty(), format!("trượt {truot:?} V {:.3} lồi {:.2} mm lat {} gian2 {}", cs.v_v0, cs.loi_mm, cs.lat, cs.gian2))
    }).collect()
}
