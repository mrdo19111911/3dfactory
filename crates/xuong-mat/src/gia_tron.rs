//! Rig TỔNG HỢP cho đo tốc độ bộ trộn (MAT-7.1, kịch bản (b)): `so_dinh` đỉnh trên cầu đầu, `so_xuong` xương mỗi
//! đỉnh `anh_huong` ảnh hưởng (chuẩn hoá), mỗi núm lái vài xương (dời + xoay + co giãn → mọi xương động khi w ≠ 0),
//! `so_sua` hình sửa (kích 1–2 núm, mỗi hình ~5 % số đỉnh). Số giả ngẫu nhiên tất định (LCG) — chỉ để đo.

use crate::kieu::{BangLai, HinhKhung, HinhSua, LoiMat, NutArkit, RaVung, TrongNut, VaoVung, VungMat, VungTen, XuongMat, KHONG_CHA, SO_NUT};
use crate::tron::lai_theo_bang;
use xuong_kieu::kieu::{Da, KhopDinh, Quat, Trs, Vec3};

/// Kích cỡ rig tổng hợp.
#[derive(Clone, Copy, Debug)]
pub struct CoRig {
    pub so_dinh: usize,
    pub so_xuong: usize,
    pub anh_huong: usize,
    pub so_sua: usize,
}

/// Cỡ trong tiêu chuẩn MAT-7.1: 15 751 đỉnh, 170 xương × 8 ảnh hưởng, 60 hình sửa.
pub const CO_MAT_71: CoRig = CoRig { so_dinh: 15_751, so_xuong: 170, anh_huong: 8, so_sua: 60 };

/// Bộ sinh số giả ngẫu nhiên tất định (LCG 64 bit).
pub struct Lcg(pub u64);

impl Lcg {
    /// Số trong [0, 1).
    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    /// Số nguyên trong [0, n).
    pub fn u(&mut self, n: usize) -> usize {
        ((self.f() * n as f32) as usize).min(n.saturating_sub(1))
    }
    fn v(&mut self, r: f32) -> Vec3 {
        Vec3::new(self.f() - 0.5, self.f() - 0.5, self.f() - 0.5) * (2.0 * r)
    }
}

/// Vùng tổng hợp: lái bằng `lai_theo_bang`; không dựng từ `VaoVung` (dùng `rig_tong_hop`).
pub struct VungTongHop;

impl VungMat for VungTongHop {
    fn ten(&self) -> VungTen {
        VungTen::Moi
    }
    fn nut(&self) -> &'static [NutArkit] {
        &[]
    }
    fn dung(&self, _vao: &VaoVung) -> Result<RaVung, LoiMat> {
        Err(LoiMat::ThieuDuLieu("vùng tổng hợp: dựng bằng gia_tron::rig_tong_hop".into()))
    }
    fn lai(&self, ra: &RaVung, w: &TrongNut, tu_the: &mut [Trs]) {
        lai_theo_bang(&ra.bang, w, tu_the);
    }
    fn theo(&self) -> &'static [(&'static str, &'static str, f32)] {
        &[]
    }
}

/// (lưới nghỉ, kết quả dựng) của rig tổng hợp cỡ `co`, hạt `seed`.
pub fn rig_tong_hop(co: CoRig, seed: u64) -> (Vec<Vec3>, RaVung) {
    let mut g = Lcg(seed);
    let tam = Vec3::new(0.0, 1.6, 0.0);
    let nen: Vec<Vec3> = (0..co.so_dinh).map(|_| tam + g.v(1.0).normalize_or(Vec3::Z) * 0.09).collect();
    let xuong: Vec<XuongMat> = (0..co.so_xuong).map(|b| {
        let p = nen[g.u(nen.len())];
        XuongMat { ten: format!("xuong.{b}"), cha: KHONG_CHA, dau: KhopDinh::co_dinh(p), duoi: KhopDinh::co_dinh(p + Vec3::Y * 0.01) }
    }).collect();
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for _ in 0..co.so_dinh {
        let w: Vec<f32> = (0..co.anh_huong).map(|_| 0.05 + g.f()).collect();
        let tong: f32 = w.iter().sum();
        for k in w {
            da.xuong.push(g.u(co.so_xuong) as u32);
            da.trong_so.push(k / tong);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    let mut bang = BangLai::default();
    for b in 0..co.so_xuong {
        for _ in 0..2 {
            let nut = NutArkit::tu_chi_so(g.u(SO_NUT)).unwrap_or(NutArkit::JawOpen);
            let r = Quat::from_scaled_axis(g.v(0.2));
            bang.dong.push((nut, b as u16, Trs { t: g.v(0.004), r, s: Vec3::ONE + g.v(0.05) }));
        }
    }
    let moi_hinh = (co.so_dinh / 20).max(1);
    let sua = (0..co.so_sua).map(|s| {
        let so_kich = 1 + g.u(2);
        let kich = (0..so_kich).map(|_| (NutArkit::tu_chi_so(g.u(SO_NUT)).unwrap_or(NutArkit::JawOpen), 0.5 + g.f() * 0.5)).collect();
        let dau = g.u(co.so_dinh);
        let chi_so = (0..moi_hinh).map(|k| ((dau + k) % co.so_dinh) as u32).collect();
        let delta_khung = (0..moi_hinh).map(|_| g.v(0.002).to_array()).collect();
        HinhSua { ten: format!("sua.{s}"), kich, hinh: HinhKhung { chi_so, delta_khung } }
    }).collect();
    (nen, RaVung { xuong, da, bang, sua })
}
