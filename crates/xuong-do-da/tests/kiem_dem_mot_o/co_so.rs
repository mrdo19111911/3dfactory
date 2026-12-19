//! Cơ sở cho `kiem_dem_mot_o.rs`: dựng cấu hình + 17 tư thế (cắt k = 6, LBS) một lần, chạy cổng tắt/bật (P, N), và
//! TỰ VIẾT LẠI tập phần tử mỗi ô đếm (bằng các hàm đo cũ) — không dùng `cong::gan_lat::tap_o`.
use crate::chung_cong::{antonia, lbs};
use std::sync::OnceLock;
use xuong_do_da::cong::{cat::cat_nhan_vat, chay_cong_k, chuan_bi_vung, gan_tu_the, CauHinhCong, VungDo};
use xuong_do_da::kieu::*;
use xuong_do_da::{gian, lat, nep, tu_the_chuan, xuyen};
use xuong_kieu::kieu::*;
use xuong_phu::cau_hinh_18::{them_theo_18, CauHinhPhu18, DE_XUAT_18};
use xuong_phu::ngon::{them_vao, CauHinhNgon};

pub type Pt = Vec<u32>;
pub const TEN: [&str; 5] = ["lat", "xuyen", "nep", "gian2", "bep05"];

pub struct Tt {
    pub ten: String,
    pub pos: usize,
    pub vds: Vec<VungDo>,
    pub moi: Vec<Vec3>,
    pub m: Vec<Mat4>,
}

pub struct Cfg {
    pub ten: &'static str,
    pub nv: NhanVat,
    pub nvk: NhanVat,
    pub tts: Vec<Tt>,
    /// Chỉ số = cap·2 + bat (cap 0 = P, 1 = N; bat 0 = tắt cả hai cờ, 1 = bật cả hai).
    pub kq: Vec<KetQuaCong>,
}

pub fn ten(nvk: &NhanVat, i: usize) -> &str {
    &nvk.khung.xuong[i].ten
}

fn ch(bat: bool) -> CauHinhCong {
    CauHinhCong { lat_mot_o: bat, dem_mot_o: bat, ..Default::default() }
}

fn ca_nam() -> Vec<(&'static str, NhanVat)> {
    let goc = antonia();
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&goc).unwrap();
    let gg = them_vao(&nvp, &CauHinhNgon::GOC_GON).unwrap();
    let gk = them_vao(&nvp, &CauHinhNgon::GOC_KE).unwrap();
    let p18 = them_theo_18(&goc, &CauHinhPhu18 { k_doan_chi: true, ..DE_XUAT_18 }).unwrap();
    let p14 = xuong_phu::cau_hinh::them_theo(&goc, &xuong_phu::cau_hinh::CauHinhPhu::DE_XUAT_14).unwrap();
    vec![("mac_dinh", nvp), ("goc_gon", gg), ("goc_ke", gk), ("p18_16", p18), ("p14", p14)]
}

fn dung(nvk: &NhanVat) -> Vec<Tt> {
    let g = lbs(nvk);
    let phu = xuong_phu::chuoi::mac_dinh();
    let mut pos = 0;
    tu_the_chuan::bo_17(nvk).unwrap().iter().map(|t| {
        let (moi, _, m) = gan_tu_the(nvk, g.as_ref(), &phu, t).unwrap();
        let vds: Vec<VungDo> = t.vung.iter().map(|v| chuan_bi_vung(nvk, v)).collect();
        pos += vds.len();
        Tt { ten: t.ten.clone(), pos: pos - vds.len(), vds, moi, m }
    }).collect()
}

/// 5 cấu hình (mặc định, goc_gon, goc_ke, p18_16, p14), dựng + chạy cổng một lần.
pub fn cac_cfg() -> &'static Vec<Cfg> {
    static C: OnceLock<Vec<Cfg>> = OnceLock::new();
    C.get_or_init(|| {
        let phu = xuong_phu::chuoi::mac_dinh();
        ca_nam().into_iter().map(|(ten, nv)| {
            let nvk = cat_nhan_vat(&nv, 6);
            let tts = dung(&nvk);
            let kq = [CapCong::P, CapCong::N].iter().flat_map(|&cap| [false, true].map(|b| chay_cong_k(&nv, &lbs, &phu, cap, &ch(b)))).collect();
            Cfg { ten, nv, nvk, tts, kq }
        }).collect()
    })
}

/// Mỗi ô: 5 tập phần tử [lật, xuyên, nếp, giãn2, bẹp] trên lưới `moi`, viết lại độc lập bằng hàm đo cũ.
pub fn tap_cu(nvk: &NhanVat, m: &[Mat4], vds: &[VungDo], moi: &[Vec3]) -> Vec<[Vec<Pt>; 5]> {
    vds.iter().map(|vd| {
        let t = &vd.tam_nhom;
        let tam = |mask: &[bool]| -> Vec<Pt> { t.iter().zip(mask).filter(|x| *x.1).map(|x| x.0.to_vec()).collect() };
        let bo = xuyen::tam_cham(&nvk.dinh, t);
        let xu = xuyen::cap_tu_xuyen(moi, t).into_iter().filter(|&(i, j)| !bo[i as usize] && !bo[j as usize])
            .map(|(i, j)| {
                let (a, b) = (t[i as usize], t[j as usize]);
                if a <= b { [a, b].concat() } else { [b, a].concat() }
            }).collect();
        let nepv = nep::nep_gat(&nvk.dinh, moi, t).canh.into_iter().map(|(a, b)| vec![a.min(b), a.max(b)]).collect();
        let g = gian::chi_tiet_gian(&nvk.dinh, moi, t);
        [tam(&lat::mat_na_lat(nvk, m, moi, t)), xu, nepv, tam(&g.mat_na_gian), tam(&g.mat_na_bep)]
    }).collect()
}

pub fn dem(c: &ChiSo) -> [u32; 5] {
    [c.lat, c.xuyen_them, c.nep_moi, c.gian2, c.bep05]
}

pub fn nguong(n: &Nguong) -> [Option<u32>; 5] {
    [n.lat_max, n.xuyen_max, n.nep_max, n.gian2_max, n.bep05_max]
}
