//! Dữ liệu giả: 30 dải băng tóc mọc từ bán cầu trên của đầu cầu r = 9 cm, và thân giả có đầu cầu.
//! Seed cố định → lặp lại bit.
//!
//! Dải i: băng 2 cột × M hàng (M ∈ [8, 12], bước hàng 1.5–2.5 cm), đỉnh `goc_i + 2k + c` (hàng k, cột c),
//! tam giác hoá [a, c, b], [b, c, d] mỗi ô. Hàng 0 (chân) nằm ĐÚNG trên mặt cầu; đường giữa đi ra ngoài rồi
//! cong dần xuống −y, rộng 1 cm.

use crate::kieu::{BoKhung, CauHinhToc, Da, LuoiToc, ThanToc, Vec3};
use xuong_va_cham::gia::{luoi_cau_gia, than_tru_gia, XorShift, SEED};

pub const SO_DAI: usize = 30;
pub const R_DAU: f32 = 0.09;
/// Tâm đầu: ngay trên đỉnh thân trụ giả (y = 1.7) một khe cổ 1 cm.
pub const TAM_DAU: Vec3 = Vec3::new(0.0, 1.8, 0.0);
const RONG: f32 = 0.01;

/// Tóc giả + đáp án để mục sau so.
#[derive(Clone, Debug, PartialEq)]
pub struct TocGia {
    pub luoi: LuoiToc,
    pub tam_dau: Vec3,
    pub r_dau: f32,
    /// Nhãn dải của từng đỉnh (0..so_dai).
    pub nhan_dai: Vec<u32>,
    /// Độ dài thật đường giữa của từng dải (mét).
    pub do_dai: Vec<f32>,
    /// Độ sâu thật từng đỉnh = độ dài dọc CỘT của nó từ hàng chân (mét); chân = 0.
    pub do_sau_that: Vec<f32>,
}

/// 30 dải, seed `SEED`.
pub fn toc_gia() -> TocGia {
    toc_gia_voi(SO_DAI, SEED)
}

/// `so_dai` dải, hướng chân rải kiểu Fibonacci trên bán cầu trên (y ∈ [0.1, 1]) + nhiễu seed.
pub fn toc_gia_voi(so_dai: usize, seed: u64) -> TocGia {
    let mut ng = XorShift::moi(seed);
    let mut kq = TocGia {
        luoi: LuoiToc::default(),
        tam_dau: TAM_DAU,
        r_dau: R_DAU,
        nhan_dai: Vec::new(),
        do_dai: Vec::new(),
        do_sau_that: Vec::new(),
    };
    let goc_vang = std::f32::consts::PI * (3.0 - 5f32.sqrt());
    for i in 0..so_dai {
        let y = 1.0 - 0.9 * (i as f32 + 0.5) / so_dai as f32;
        let g = goc_vang * i as f32 + ng.khoang(-0.2, 0.2);
        let s = (1.0 - y * y).max(0.0).sqrt();
        let d = Vec3::new(s * g.cos(), y, s * g.sin()).normalize();
        let so_hang = 8 + ng.chi_so(5);
        let buoc = ng.khoang(0.015, 0.025);
        them_dai(&mut kq, i as u32, d, so_hang, buoc);
    }
    kq
}

/// Thêm một dải hướng chân `d` (đơn vị), `so_hang` hàng, bước `buoc`.
fn them_dai(kq: &mut TocGia, nhan: u32, d: Vec3, so_hang: usize, buoc: f32) {
    let ben = d.cross(Vec3::Y).normalize_or(Vec3::X) * (RONG * 0.5);
    let mut giua = Vec::with_capacity(so_hang);
    let mut p = kq.tam_dau + d * kq.r_dau;
    for k in 0..so_hang {
        giua.push(p);
        let a = k as f32 / (so_hang - 1) as f32;
        p += (d - Vec3::Y * (0.8 * a)).normalize() * buoc;
    }
    let goc = kq.luoi.dinh.len() as u32;
    let mut cot_truoc = [Vec3::ZERO; 2];
    let mut sau = [0.0f32; 2];
    for (k, q) in giua.iter().enumerate() {
        for (c, dau) in [-1.0f32, 1.0].into_iter().enumerate() {
            let mut v = *q + ben * dau;
            if k == 0 {
                v = kq.tam_dau + (v - kq.tam_dau).normalize() * kq.r_dau;
            } else {
                sau[c] += v.distance(cot_truoc[c]);
            }
            cot_truoc[c] = v;
            kq.luoi.dinh.push(v);
            kq.nhan_dai.push(nhan);
            kq.do_sau_that.push(sau[c]);
        }
    }
    for k in 0..so_hang as u32 - 1 {
        let a = goc + 2 * k;
        let (b, c, d) = (a + 1, a + 2, a + 3);
        kq.luoi.tam.push([a, c, b]);
        kq.luoi.tam.push([b, c, d]);
        kq.luoi.vat_lieu.extend([0, 0]);
    }
    kq.do_dai.push(buoc * (so_hang - 1) as f32);
}

/// Thân giả có đầu: thân trụ của xuong-va-cham (3 xương hong/nguc/dau, Head = 2) + cầu đầu kín r = `R_DAU`
/// tâm `TAM_DAU` (1986 đỉnh, da = "dau" trọng số 1). Mốc: dinh_dau, tai_trai (+x), tai_phai (−x), gay (−z).
#[derive(Clone, Debug, PartialEq)]
pub struct ThanTocGia {
    pub dinh: Vec<Vec3>,
    pub tam: Vec<[u32; 3]>,
    pub khung: BoKhung,
    pub da: Da,
    pub moc: Vec<(String, Vec3)>,
}

impl ThanTocGia {
    /// Mượn dạng `ThanToc`.
    pub fn xem(&self) -> ThanToc<'_> {
        ThanToc { dinh: &self.dinh, tam: &self.tam, khung: &self.khung, da: &self.da, moc: &self.moc }
    }
}

pub fn than_toc_gia() -> ThanTocGia {
    let t = than_tru_gia();
    let (mut dinh, mut tam, mut da) = (t.dinh, t.tam, t.da);
    let (dc, tc) = luoi_cau_gia(R_DAU, TAM_DAU);
    let n0 = dinh.len() as u32;
    tam.extend(tc.iter().map(|f| f.map(|i| i + n0)));
    for _ in &dc {
        da.xuong.push(2);
        da.trong_so.push(1.0);
        da.con_tro.push(da.xuong.len() as u32);
    }
    dinh.extend(dc);
    let moc = vec![
        ("dinh_dau".to_string(), TAM_DAU + Vec3::Y * R_DAU),
        ("tai_trai".to_string(), TAM_DAU + Vec3::X * R_DAU),
        ("tai_phai".to_string(), TAM_DAU - Vec3::X * R_DAU),
        ("gay".to_string(), TAM_DAU - Vec3::Z * R_DAU),
    ];
    ThanTocGia { dinh, tam, khung: t.khung, da, moc }
}

/// Cấu hình cho tóc giả: 30 cụm (= số dải), 4 đốt, ngưỡng chân 5 mm, seed `SEED`.
pub fn cau_hinh_gia() -> CauHinhToc {
    CauHinhToc { so_cum: SO_DAI as u32, seed: SEED, ..CauHinhToc::default() }
}

/// Dải nhiều cột (TOC-3.2/3.4/3.5) tách sang `gia_dai`; nhập lại để `use xuong_toc::gia::*` vẫn đủ.
pub use crate::gia_dai::{dai_gia, DaiGia, DangDai, HuongCheo, ThongSoDai};
