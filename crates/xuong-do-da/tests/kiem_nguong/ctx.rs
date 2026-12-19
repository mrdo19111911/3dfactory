//! Ngữ cảnh đo của người kiểm: một nhân vật đã cắt k, 17 tư thế, thước cổng + số đo "mức B" TỰ VIẾT LẠI từ định nghĩa
//! trong da_nguong_de_xuat.md (không dùng `do_them.rs` của tác giả).
use super::bang::nguong_a;
use xuong_do_da::cong::{ban_kinh_vung::ti_le_co, cat::cat_nhan_vat, chuan_bi_vung, do_mot_o_voi, gan_tu_the, CauHinhCong, VungDo};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::{la_tam_theo_cha, nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nguong_p_o, nhan_mm, BangP};
use xuong_do_da::tu_the_chuan::{bo_17, TuTheChuan};
use xuong_do_da::{gian, lat, xuyen};
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

/// Bề rộng đệm của dải (mặc định 0,05 theo báo cáo); test độ nhạy đổi giá trị này.
pub static DAI_W: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3D4CCCCD);

pub struct Ctx<'a> {
    pub nvk: NhanVat,
    pub gan: Box<dyn GanDa>,
    pub phu: &'a [Box<dyn XuongPhu>],
    pub bo: Vec<TuTheChuan>,
    pub s: f32,
}

pub struct Ca {
    pub ten: String,
    pub vrm: String,
    pub vd: VungDo,
    pub d: Vec<Vec3>,
    pub tg: Vec<Mat4>,
    pub m: Vec<Mat4>,
    pub ng: Nguong,
}

#[derive(Clone, Debug, Default)]
pub struct Diem {
    pub cs: ChiSo,
    pub dai: Vec<bool>,
    pub lat_ng: u32,
    pub bep_ng: u32,
    pub xuyen_ng: u32,
    pub xuyen_tong: u32,
    pub canh_lo: f32,
    pub canh_hi: f32,
}

impl<'a> Ctx<'a> {
    pub fn moi(nv: &NhanVat, tao: &dyn Fn(&NhanVat) -> Box<dyn GanDa>, phu: &'a [Box<dyn XuongPhu>]) -> Self {
        let nvk = cat_nhan_vat(nv, CauHinhCong::default().k);
        let gan = tao(&nvk);
        let bo = bo_17(&nvk).expect("17 tư thế");
        let s = ti_le_co(&nvk.dinh);
        Ctx { nvk, gan, phu, bo, s }
    }
    pub fn vrm(&self, x: usize) -> String {
        self.nvk.khung.vrm_cua(x).map(|t| t.ten().to_string()).unwrap_or_default()
    }
    pub fn ca(&self, ten: &str, vrm: &str) -> Ca {
        let t = self.bo.iter().find(|t| t.ten == ten).expect("tư thế");
        let (d, tg, m) = gan_tu_the(&self.nvk, self.gan.as_ref(), self.phu, t).expect("gắn");
        let v = t.vung.iter().find(|v| self.vrm(v.xuong) == vrm).expect("vùng");
        let vd = chuan_bi_vung(&self.nvk, v);
        let ng = nhan_mm(&nguong_p_o(BangP::Cu, ten, vrm), self.s);
        Ca { ten: ten.into(), vrm: vrm.into(), vd, d, tg, m, ng }
    }
    /// Đo một ô trên lưới `moi` (thước cổng + số đo mức B tự viết).
    pub fn do_ca(&self, ca: &Ca, moi: &[Vec3]) -> Diem {
        let cs = do_mot_o_voi(&self.nvk, &ca.vd, &ca.m, &ca.tg, moi, la_tam_theo_cha(&ca.ten, &ca.vrm));
        let t = &ca.vd.tam_nhom;
        let c1 = ca.tg[ca.vd.vung.xuong].w_axis.truncate();
        let xoay = lat::xoay_tron(&self.nvk, &ca.m);
        let dai = dai_nep(&self.nvk, &ca.vd, &ca.m, &xoay, moi, c1);
        let lat_m = lat::mat_na_lat(&self.nvk, &ca.m, moi, t);
        let g = gian::chi_tiet_gian(&self.nvk.dinh, moi, t);
        let ngoai = |m: &[bool]| m.iter().zip(&dai).filter(|(a, c)| **a && !**c).count() as u32;
        let bo = xuyen::tam_cham(&self.nvk.dinh, t);
        let cap: Vec<(u32, u32)> = xuyen::cap_tu_xuyen(moi, t).into_iter().filter(|&(i, j)| !bo[i as usize] && !bo[j as usize]).collect();
        let xuyen_ng = cap.iter().filter(|&&(i, j)| !(dai[i as usize] && dai[j as usize])).count() as u32;
        let mut e: Vec<f64> = g.ti_le_canh.iter().flatten().copied().collect();
        e.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let n = e.len();
        let (lo, hi) = if n == 0 { (1.0, 1.0) } else { (e[(n as f64 * 0.005) as usize] as f32, e[((n as f64 * 0.995) as usize).min(n - 1)] as f32) };
        Diem { cs, lat_ng: ngoai(&lat_m), bep_ng: ngoai(&g.mat_na_bep), xuyen_ng, xuyen_tong: cap.len() as u32, canh_lo: lo, canh_hi: hi, dai }
    }
    pub fn pose0(&self, ca: &Ca) -> Diem {
        self.do_ca(ca, &ca.d)
    }
    /// Trượt theo [ngưỡng cũ, mức A, mức B].
    pub fn cham(&self, ca: &Ca, dm: &Diem) -> [Vec<String>; 3] {
        let a = nguong_a(&ca.ten, &ca.vrm, &ca.ng, self.s);
        [kiem(&dm.cs, &ca.ng), kiem(&dm.cs, &a), cham_b(ca, dm, self.s)]
    }
}

/// B1 (đếm ngoài dải ở đùi háng 90 / ngồi xổm: lật+bẹp+xuyên; vai 150: bẹp) + B2 (phân vị cạnh, GIÁ TRỊ CŨ), trên nền mức A.
pub fn cham_b(ca: &Ca, dm: &Diem, s: f32) -> Vec<String> {
    let a = nguong_a(&ca.ten, &ca.vrm, &ca.ng, s);
    let mut n = a.clone();
    (n.lat_max, n.bep05_max, n.xuyen_max, n.canh_min_min, n.canh_max_max) = (None, None, None, None, None);
    let mut ra = kiem(&dm.cs, &n);
    let dui = ca.vrm.contains("UpperLeg") && (ca.ten == "hang_90" || ca.ten == "ngoi_xom");
    let vai = ca.vrm.contains("UpperArm") && ca.ten == "vai_150";
    let (lat, xuy, bep) = if dui { (dm.lat_ng, dm.xuyen_ng, dm.bep_ng) } else if vai { (dm.cs.lat, dm.cs.xuyen_them, dm.bep_ng) } else { (dm.cs.lat, dm.cs.xuyen_them, dm.cs.bep05) };
    if a.lat_max.is_some_and(|m| lat > m) { ra.push(format!("lat* {lat}>{}", a.lat_max.unwrap())); }
    if a.bep05_max.is_some_and(|m| bep > m) { ra.push(format!("bep* {bep}>{}", a.bep05_max.unwrap())); }
    if a.xuyen_max.is_some_and(|m| xuy > m) { ra.push(format!("xuyen* {xuy}>{}", a.xuyen_max.unwrap())); }
    if ca.ng.canh_min_min.is_some_and(|m| dm.canh_lo < m) { ra.push(format!("canh_p0.5 {:.3}", dm.canh_lo)); }
    if ca.ng.canh_max_max.is_some_and(|m| dm.canh_hi > m) { ra.push(format!("canh_p99.5 {:.2}", dm.canh_hi)); }
    ra
}

/// "Dải nếp phía trong" theo ĐỊNH NGHĨA trong báo cáo: f_v = <R_v - R_cha, R_con - R_cha>_F / |R_con - R_cha|_F^2;
/// tam giác trong dải nếu mọi đỉnh f in [0,05; 0,95] VÀ tâm (tư thế) nằm phía gập: (c - c1).b > 0,
/// b = chuẩn hoá( tb(đỉnh f>=0,95 tư thế - c1) - tb(đỉnh f>=0,95 nghỉ - tâm nghỉ) ).
pub fn dai_nep(nv: &NhanVat, vd: &VungDo, m: &[Mat4], xoay: &[Mat3], moi: &[Vec3], c1: Vec3) -> Vec<bool> {
    let n = vd.tam_nhom.len();
    let w = f32::from_bits(DAI_W.load(std::sync::atomic::Ordering::Relaxed));
    let x = vd.vung.xuong;
    let Some(p) = nv.khung.xuong[x].cha else { return vec![false; n] };
    let (rp, rc) = (Mat3::from_mat4(m[p]), Mat3::from_mat4(m[x]));
    let dm = rc - rp;
    let dd: f32 = (0..3).map(|i| dm.col(i).length_squared()).sum();
    if dd < 1e-4 { return vec![false; n]; }
    let f = |v: usize| -> f32 { let e = xoay[v] - rp; (0..3).map(|i| e.col(i).dot(dm.col(i))).sum::<f32>() / dd };
    let mut dinh: Vec<usize> = vd.tam_nhom.iter().flatten().map(|&v| v as usize).collect();
    dinh.sort_unstable();
    dinh.dedup();
    let con: Vec<usize> = dinh.into_iter().filter(|&v| f(v) >= 0.95).collect();
    if con.is_empty() { return vec![false; n]; }
    let tb = |d: &[Vec3], c: Vec3| con.iter().map(|&v| d[v] - c).sum::<Vec3>().normalize_or_zero();
    let b = (tb(moi, c1) - tb(&nv.dinh, vd.tam_nghi)).normalize_or_zero();
    vd.tam_nhom.iter().map(|t| {
        let trong = t.iter().all(|&v| (w..=1.0 - w).contains(&f(v as usize)));
        let c = t.iter().map(|&v| moi[v as usize]).sum::<Vec3>() / 3.0;
        trong && (c - c1).dot(b) > 0.0
    }).collect()
}
