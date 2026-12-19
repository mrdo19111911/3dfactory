//! Xem trước phép Tách (hợp đồng `ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_TACH.md` mục T-5): khi popup "Tách tam giác"
//! mở và ngưỡng nháp khác ngưỡng đang áp, tô màu các tam giác vượt cả hai ngưỡng trên lưới GỐC và đếm.
//! Mỗi lưới được chia → hai lưới con (không vượt giữ vật liệu thường; vượt tô cam) chung đỉnh với lưới gốc.
//! `so_do_tach` (nặng) chỉ chạy khi id đổi, hoặc vị trí đổi rồi đã yên `CHIA_NHO_YEN_KHUNG` khung, và không `hoan`;
//! lưới đang chuyển động chỉ `ghi_dinh` (như `ChiaCanh`). Kéo ngưỡng chỉ gọi `vuot`, dựng lại lưới con khi mặt nạ đổi.
use crate::canh_luoi::LuoiDaTai;
use crate::chia_nho_canh::CHIA_NHO_YEN_KHUNG;
use crate::kieu::NguongTach;
use crate::tach::tham_so_tach_co;
use xuong_chia::{so_do_tach, SoDoTach, ThamSo};
use xuong_ve::tong_mau::PHOI_SANG_MAC_DINH;
use xuong_ve::kieu::{BoVe, IdLuoi, LuoiVe, VatLieu, VatVe, Vec3};

/// Màu TRÊN MÀN HÌNH (sRGB 8 bit) của tam giác sẽ bị tách (cam).
pub const TACH_MAU: [u8; 3] = [255, 140, 0];

/// Albedo tuyến tính cho `VatLieu::Don` để điểm ảnh ra xấp xỉ `TACH_MAU`. Bộ vẽ coi `Don` là màu TUYẾN TÍNH, nhân độ rọi
/// môi trường (≈ 1 ở "Đều"), phơi sáng `PHOI_SANG_MAC_DINH`, ACES rồi mới mã hoá sRGB; đưa thẳng 140/255 thì G ra ≈ 196
/// (vàng). Nên đảo ngược chuỗi: sRGB → tuyến tính → đảo ACES (kênh 255 kẹp 0,9995 vì ACES chỉ chạm 1 ở x ≈ 7) → chia phơi sáng.
/// Độ rọi môi trường SH9 đổi theo pháp tuyến mặt nên điểm ảnh chỉ xấp xỉ (đo bằng ảnh chụp); chế độ 1 đèn / 2 đèn lệch thêm.
pub fn mau_cam() -> [f32; 3] {
    TACH_MAU.map(|c| {
        let s = c as f64 / 255.0;
        let tt = if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }.min(0.9995);
        // đảo ACES Narkowicz: y = x(2,51x + 0,03) / (x(2,43x + 0,59) + 0,14) ⇒ (2,51 − 2,43y)x² + (0,03 − 0,59y)x − 0,14y = 0
        let (qa, qb, qc) = (2.51 - 2.43 * tt, 0.03 - 0.59 * tt, -0.14 * tt);
        let x = if tt <= 0.0 { 0.0 } else { (-qb + (qb * qb - 4.0 * qa * qc).sqrt()) / (2.0 * qa) };
        (x / PHOI_SANG_MAC_DINH as f64) as f32
    })
}

/// Số đo + lưới con của một lưới nguồn.
#[derive(Clone, Debug, Default, PartialEq)]
struct Mem {
    nguon: IdLuoi,
    /// Vị trí nguồn lúc đo / ghi đỉnh gần nhất.
    vi_tri: Vec<Vec3>,
    /// Số khung liên tiếp vị trí không đổi; `cu` = vị trí đã đổi từ lần đo.
    yen: u32,
    cu: bool,
    so: SoDoTach,
    /// Mặt nạ vượt đã dựng thành lưới con (rỗng = chưa dựng).
    mat_na: Vec<bool>,
    /// Ngưỡng đã dùng để tính `mat_na`; None = phải tính lại (mới đo / vừa đo lại).
    ts_vuot: Option<ThamSo>,
    so_vuot: usize,
    /// (lưới con, là phần vượt); rỗng khi không có tam giác vượt (vẽ lưới gốc).
    con: Vec<(IdLuoi, bool)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TachXemCanh {
    /// Ngưỡng nháp của popup đang mở (None = popup đóng). Do `xu_ly_xem(TachNhap)` ghi.
    pub nhap: Option<NguongTach>,
    /// Ngưỡng đang áp (chép từ `du_an.tach` mỗi khung, `tach::dong_bo`).
    pub ap: Option<NguongTach>,
    /// Cỡ người của dự án (chép mỗi khung, `tach::dong_bo`; 0 = chưa chép, coi như 1): ngưỡng mm so trên kích thước thật.
    pub co_nguoi: f32,
    /// Vật vẽ khi đang xem trước.
    pub vat: Vec<VatVe>,
    mem: Vec<Option<Mem>>,
    /// Theo từng `vat`: (chỉ số vật thường, là phần vượt).
    goc: Vec<(usize, bool)>,
    /// Tổng tam giác vượt của các lưới đang hiện; None = còn lưới (được chia, đang hiện) chưa có số đo.
    tong: Option<usize>,
}

impl TachXemCanh {
    /// Đang xem trước: popup mở VÀ nháp khác ngưỡng đang áp.
    pub fn bat(&self) -> bool {
        self.nhap.is_some() && self.nhap != self.ap
    }

    /// Số tam giác vượt cả hai ngưỡng nháp (tổng các lưới được tách đang hiện); None khi không `bat()`.
    pub fn so_vuot(&self) -> Option<usize> {
        self.bat().then_some(self.tong).flatten()
    }

    /// Gọi mỗi khung sau `chia.cap_nhat`, với (được chia?, lưới GỐC, vật thường) như `ChiaCanh::cap_nhat`;
    /// `hoan` = `ChiaCanh::hoan()` của khung.
    pub(crate) fn cap_nhat<'a>(&mut self, nguon: impl Iterator<Item = (bool, &'a LuoiDaTai, &'a VatVe)>, hoan: bool, bv: &mut dyn BoVe) {
        let Some(ng) = self.nhap.filter(|_| self.bat()) else {
            if !self.mem.is_empty() || !self.vat.is_empty() {
                self.mem.drain(..).for_each(|m| bo(m, bv));
                (self.vat, self.goc, self.tong) = Default::default();
            }
            return;
        };
        let ts = tham_so_tach_co(ng, self.co_nguoi);
        self.vat.clear();
        self.goc.clear();
        self.tong = Some(0);
        let mut n = 0;
        for (k, (chia, l, v)) in nguon.enumerate() {
            n = k + 1;
            if k == self.mem.len() {
                self.mem.push(None);
            }
            let m = &mut self.mem[k];
            if m.as_ref().is_some_and(|m| !chia || m.nguon != l.id) {
                bo(m.take(), bv);
            }
            if m.is_none() && chia && v.hien && !hoan {
                *m = Some(Mem { nguon: l.id, vi_tri: l.luoi.vi_tri.clone(), so: so_do_tach(&l.luoi.vi_tri, &l.luoi.tam, &ts), ..Mem::default() });
            }
            if m.is_none() && chia && v.hien {
                self.tong = None; // đang hoãn / chưa đo: chưa có số
            }
            let Some(m) = m.as_mut().filter(|_| v.hien) else {
                self.vat.push(v.clone());
                self.goc.push((k, false));
                continue;
            };
            theo_doi(m, l, hoan, &ts, bv);
            if m.ts_vuot != Some(ts) {
                let moi = m.so.vuot(&ts);
                if moi != m.mat_na {
                    dung(m, &l.luoi, moi, bv);
                }
                m.ts_vuot = Some(ts);
            }
            self.tong = self.tong.map(|t| t + m.so_vuot);
            if m.con.is_empty() {
                self.vat.push(v.clone());
                self.goc.push((k, false));
            }
            for &(id, vuot) in &m.con {
                let vat_lieu = if vuot { VatLieu::Don(mau_cam()) } else { v.vat_lieu.clone() };
                self.vat.push(VatVe { luoi: id, vat_lieu, hien: true, ma_chon: v.ma_chon });
                self.goc.push((k, vuot));
            }
        }
        for m in self.mem.drain(n..) {
            bo(m, bv);
        }
    }

    /// Như `ChiaCanh::dong_bo_vat`: chép vật liệu / hiện mới của khung này (phần vượt giữ màu cam).
    pub(crate) fn dong_bo_vat(&mut self, vat: &[VatVe]) {
        if !self.bat() {
            return;
        }
        for (c, &(k, vuot)) in self.vat.iter_mut().zip(&self.goc) {
            let Some(v) = vat.get(k) else { continue };
            *c = if vuot { VatVe { hien: v.hien, ma_chon: v.ma_chon, ..c.clone() } } else { VatVe { luoi: c.luoi, ..v.clone() } };
        }
    }
}

/// Vị trí đổi → ghi đỉnh lưới con, đánh dấu cũ; yên đủ lâu và không hoãn → đo lại.
fn theo_doi(m: &mut Mem, l: &LuoiDaTai, hoan: bool, ts: &ThamSo, bv: &mut dyn BoVe) {
    let lv = &l.luoi;
    if m.vi_tri != lv.vi_tri {
        m.vi_tri.clone_from(&lv.vi_tri);
        m.yen = 0;
        m.cu = true;
        m.con.iter().for_each(|&(id, _)| bv.ghi_dinh(id, 0, &lv.vi_tri, &lv.phap));
    } else {
        m.yen = m.yen.saturating_add(1);
    }
    if m.cu && !hoan && m.yen >= CHIA_NHO_YEN_KHUNG {
        m.so = so_do_tach(&lv.vi_tri, &lv.tam, ts);
        m.cu = false;
        m.mat_na.clear();
        m.ts_vuot = None;
    }
}

/// Dựng lại hai lưới con theo mặt nạ mới (bỏ lưới con cũ).
fn dung(m: &mut Mem, lv: &LuoiVe, mat_na: Vec<bool>, bv: &mut dyn BoVe) {
    m.con.drain(..).for_each(|(id, _)| bv.bo(id));
    m.so_vuot = mat_na.iter().filter(|&&b| b).count();
    if m.so_vuot > 0 {
        for vuot in [false, true] {
            let tam: Vec<[u32; 3]> = lv.tam.iter().zip(&mat_na).filter(|(_, &b)| b == vuot).map(|(t, _)| *t).collect();
            if !tam.is_empty() {
                let con = LuoiVe { vi_tri: lv.vi_tri.clone(), phap: lv.phap.clone(), uv: lv.uv.clone(), tam, dong: true };
                m.con.push((bv.tai_luoi(&con), vuot));
            }
        }
    }
    m.mat_na = mat_na;
}

fn bo(m: Option<Mem>, bv: &mut dyn BoVe) {
    m.into_iter().flat_map(|m| m.con).for_each(|(id, _)| bv.bo(id));
}

#[cfg(test)]
mod thu {
    use super::*;
    use xuong_ve::gia::{luoi_gia, BoVeGia};
    use xuong_ve::tong_mau::ra_8bit;

    /// Qua đúng chuỗi của bộ vẽ (độ rọi 1) màu tuyến tính phải ra ≈ (255, 140, 0); màu thô cũ (140/255 tuyến tính) thì G ≈ 196.
    #[test]
    fn mau_cam_ra_man_dung_srgb() {
        let ra = ra_8bit(mau_cam(), PHOI_SANG_MAC_DINH);
        for (k, (&a, &b)) in ra.iter().zip(&TACH_MAU).enumerate() {
            assert!(a.abs_diff(b) <= 2, "kênh {k}: ra {a}, muốn {b} (cả {ra:?})");
        }
        assert!(ra_8bit(TACH_MAU.map(|c| c as f32 / 255.0), PHOI_SANG_MAC_DINH)[1] > 190, "màu thô sẽ ra vàng");
    }

    /// Lưới `hien = false` không được đo / dựng / đếm; hiện lại thì được đếm; lưới chưa đo (hoãn) → `so_vuot() == None`.
    #[test]
    fn luoi_an_khong_dem_va_chua_do_thi_none() {
        let (lv, vl) = luoi_gia().remove(0);
        let mut bv = BoVeGia::default();
        let l = LuoiDaTai { id: bv.tai_luoi(&lv), luoi: lv };
        let vat = |hien| VatVe { luoi: l.id, vat_lieu: vl.clone(), hien, ma_chon: 0 };
        let mut xt = TachXemCanh { nhap: Some(NguongTach { canh_mm: 1.0, goc_do: 2.0 }), ..Default::default() };
        let (tai, an) = (bv.so_tai_luoi, vat(false));
        xt.cap_nhat([(true, &l, &an)].into_iter(), false, &mut bv);
        assert_eq!((xt.so_vuot(), bv.so_tai_luoi), (Some(0), tai), "ẩn: không đếm, không dựng lưới con");
        let hien = vat(true);
        xt.cap_nhat([(true, &l, &hien)].into_iter(), true, &mut bv);
        assert_eq!(xt.so_vuot(), None, "hoãn, chưa đo");
        xt.cap_nhat([(true, &l, &hien)].into_iter(), false, &mut bv);
        assert!(xt.so_vuot().is_some_and(|n| n > 0));
        xt.cap_nhat([(false, &l, &hien)].into_iter(), true, &mut bv);
        assert_eq!(xt.so_vuot(), Some(0), "không thuộc diện chia → không đợi");
    }
}
