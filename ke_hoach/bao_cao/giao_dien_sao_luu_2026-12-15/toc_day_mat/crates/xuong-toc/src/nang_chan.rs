//! Thanh "Chân tóc" (hợp đồng `GIAO_DIEN_CHAN_TOC.md` C-4, sửa 18/12): kéo PHẦN TRƯỚC của mái tóc đã dựng lên / xuống
//! `m`, đỉnh đầu và sau gáy đứng yên. Mỗi đỉnh dịch `d(p) = m · w_pv(φ) · w_cao(y) · û` dọc trục lên `û` của xương Head:
//! - `φ` = phương vị quanh tâm đầu (0° trước, 180° sau, quy ước `sinh_dau::MocDau::phuong_vi`);
//! - `w_pv` = 1 khi φ ≤ `PV_GIU` (30°), smoothstep về 0 tại `PV_HET` (70°): chỉ mép trán dời, thái dương / trên tai
//!   đứng yên (hợp đồng `GIAO_DIEN_TOC_PHONG.md` P-2; trước là 60° → 120°. Đã thử 60°: lật 1 tam giác ponytail +40);
//! - `w_cao(y) = clamp((y_dinh − y) / (L + max(m, 0)), 0, 1)`, `L = y_dinh − y_ct(φ)`, `y_ct` = đường chân tóc giải phẫu
//!   (`MocDau::y_chan`, bảng `CHAN_TOC` của `sinh_dau`).
//! Hệ quả: đỉnh trước thấp hơn đường chân tóc đúng `m` lên đúng đường chân tóc; thấp hơn nữa lên đúng `m`; ánh xạ theo độ
//! cao đơn điệu (đạo hàm `1 − m·w_pv/(L + max(m,0)) > 0`). Hàm thuần, `m == 0` không đụng gì (trùng từng bit).
use crate::kieu::{TruongKc, Vec3};
pub use crate::sinh_dau::MocDau;
use xuong_kieu::kieu::{NhanVat, TenVrm};
use xuong_va_cham::kc_hop::KcHop;

/// Đầu cho phép dịch: mốc (tâm, cằm, cao; độ cao đo theo trục y của lưới) + trục lên đơn vị `len` của xương Head.
#[derive(Clone, Copy, Debug)]
pub struct DauNang {
    pub moc: MocDau,
    pub len: Vec3,
}

impl DauNang {
    /// Từ hộp đầu + trường khoảng cách da (tìm cằm bằng tia như `sinh_dau`) + trục lên.
    pub fn moi<D: TruongKc>(hop: (Vec3, Vec3), da: &D, len: Vec3) -> DauNang {
        DauNang { moc: MocDau::moi(hop, da), len: len.normalize_or(Vec3::Y) }
    }

    /// Từ nhân vật ở tư thế nghỉ: hộp đầu (`hop_dau_than`), trường kc của cả thân, cột Y của `nghi` xương Head.
    /// Trả kèm trường kc (để `nang_va_day` đẩy lại).
    pub fn tu_nhan_vat(nv: &NhanVat) -> Result<(DauNang, KcHop), String> {
        nv.da.as_ref().ok_or("nhân vật không có da")?;
        let h = nv.khung.vrm_xuong(TenVrm::Head).ok_or("nhân vật không có xương Head")?;
        let hop = crate::hop_dau_than::hop_dau(nv);
        if hop.0 == hop.1 {
            return Err("không có đỉnh đầu (Head ≥ 0,5)".into());
        }
        let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
        Ok((DauNang::moi(hop, &kc, nv.khung.xuong[h].nghi.y_axis.truncate()), kc))
    }

    /// Độ dịch (cùng đơn vị với `m`, dọc `len`) của điểm `p`.
    pub fn do_dich(&self, p: Vec3, m: f32) -> f32 {
        let pv = self.moc.phuong_vi(p);
        let t = ((pv - PV_GIU) / (PV_HET - PV_GIU)).clamp(0.0, 1.0);
        let w_pv = 1.0 - t * t * (3.0 - 2.0 * t);
        if w_pv <= 0.0 {
            return 0.0;
        }
        let y_dinh = self.moc.y(1.0);
        let l = y_dinh - self.moc.y_chan(pv);
        m * w_pv * ((y_dinh - p.y) / (l + m.max(0.0))).clamp(0.0, 1.0)
    }
}

/// Dịch các đỉnh tóc nghỉ `dinh` theo thanh "Chân tóc" (`m` cùng đơn vị với lưới, thường mét). `m == 0` → không đổi gì.
pub fn nang_chan_toc(dinh: &mut [Vec3], dau: &DauNang, m: f32) {
    if m == 0.0 {
        return;
    }
    for p in dinh {
        *p += dau.len * dau.do_dich(*p, m);
    }
}

/// Đường app dùng (hình xem, tệp xuất, tóc đung đưa): kéo XUỐNG (m < 0) thì `truot_chan_toc` (dịch nhưng giữ độ cao
/// trên da), kéo LÊN thì `nang_chan_toc` (lên là đi về phía đỉnh đầu thoải dần, lớp tóc không bị ép: lượt 3 đo +20/+40
/// chỉ 22–58 đỉnh chạm da, không lớp nào dồn; trượt ở chiều này lại làm lật tam giác quanh tai). Sau đó đẩy đỉnh còn
/// lọt vào thân ra ≥ `KHE` (`nguon_toc::day_khoi_da`, lưới an toàn; cùng phép đẩy của `do_can::day_va_do`, bỏ phần đo).
/// `m == 0` không đụng gì (trùng từng bit).
pub fn nang_va_day(dinh: &mut [Vec3], dau: &DauNang, kc: &dyn TruongKc, m: f32) {
    if m == 0.0 {
        return;
    }
    if m < 0.0 {
        truot_chan_toc(dinh, dau, kc, m);
    } else {
        nang_chan_toc(dinh, dau, m);
    }
    crate::nguon_toc::day_khoi_da(dinh, kc, KHE);
}

/// Như `nang_chan_toc` nhưng mỗi đỉnh TRƯỢT theo da: sau khi dịch `s = do_dich` dọc `len`, nếu đỉnh tới gần da hơn
/// độ cao ban đầu `h0 = kc(p)` thì đẩy theo pháp tuyến da về lại `h0` (≤ 3 lượt đo lại, tổng ≤ |s|). Lý do (lượt 3,
/// `tests/do_nang_chan_luoi.rs`): dịch thẳng 20 mm xuống làm đỉnh lún vào trán; đẩy từng đỉnh về cùng khe 1 mm ép các
/// lớp tóc (cách da 2–20 mm) dồn vào một vỏ → các lớp trùng nhau, nhàu / thủng. Giữ `h0` giữ thứ tự và độ dày các lớp.
pub fn truot_chan_toc(dinh: &mut [Vec3], dau: &DauNang, kc: &dyn TruongKc, m: f32) {
    if m == 0.0 {
        return;
    }
    for p in dinh {
        let s = dau.do_dich(*p, m);
        if s == 0.0 {
            continue;
        }
        let h0 = kc.kc(*p).0;
        let mut q = *p + dau.len * s;
        // chỉ lớp sát da: tóc xa da (≥ LOP_XA, vd. tóc buông cạnh vai) đổi điểm da gần nhất → giữ h0 vô nghĩa
        let w = ((LOP_XA - h0) / (LOP_XA - LOP_SAT)).clamp(0.0, 1.0);
        let mut con = s.abs() * w;
        for _ in 0..3 {
            let (h, n) = kc.kc(q);
            if !(h < h0) || con <= 0.0 || !n.is_finite() || n == Vec3::ZERO {
                break;
            }
            let c = (h0 - h).min(con);
            q += n * c;
            con -= c;
        }
        *p = q;
    }
}

/// Trọng số phương vị (độ): giữ trọn tới `PV_GIU`, về 0 tại `PV_HET` (P-2).
pub const PV_GIU: f32 = 30.0;
pub const PV_HET: f32 = 70.0;

/// Lớp tóc sát da (giữ trọn độ cao khi trượt) / xa da (không trượt, chỉ còn lưới an toàn) — mét.
pub const LOP_SAT: f32 = 0.010;
pub const LOP_XA: f32 = 0.020;

/// Khe tối thiểu tóc – da sau khi dịch (m), như bước căn tóc (`can_vao_than(.., 1e-3, ..)`).
pub const KHE: f32 = 1e-3;

#[cfg(test)]
mod thu {
    use super::*;

    /// Đầu giả: cằm y = 0, cao 0,24 m, tâm (0, 0,149, 0), trục lên +Y.
    fn dau() -> DauNang {
        DauNang { moc: MocDau { tam: Vec3::new(0.0, 0.62 * 0.24, 0.0), cam: 0.0, cao: 0.24 }, len: Vec3::Y }
    }

    #[test]
    fn m_0_khong_doi_bit() {
        let goc = vec![Vec3::new(0.01, 0.1, 0.08), Vec3::new(-0.3, 2.0, -1.0)];
        let mut v = goc.clone();
        nang_chan_toc(&mut v, &dau(), 0.0);
        assert_eq!(v.iter().map(|p| p.to_array().map(f32::to_bits)).collect::<Vec<_>>(), goc.iter().map(|p| p.to_array().map(f32::to_bits)).collect::<Vec<_>>());
    }

    #[test]
    fn truoc_duoi_chan_toc_len_dung_m_dinh_va_gay_dung_yen() {
        let d = dau();
        let m = 0.020;
        let y_ct = d.moc.y_chan(0.0);
        // phía trước, thấp hơn chân tóc đúng m → lên đúng chân tóc; thấp hơn nữa → đúng m
        let p = Vec3::new(0.0, y_ct - m, 0.09);
        assert!((d.do_dich(p, m) - m).abs() < 1e-7);
        assert!((d.do_dich(Vec3::new(0.02, y_ct - 0.06, 0.09), m) - m).abs() < 1e-7);
        // đỉnh đầu, thái dương / trên tai / sau gáy (φ ≥ 70°), cao hơn đỉnh: 0
        assert_eq!(d.do_dich(Vec3::new(0.0, d.moc.y(1.0), 0.01), m), 0.0);
        assert_eq!(d.do_dich(Vec3::new(0.0, 0.1, -0.09), m), 0.0);
        assert_eq!(d.do_dich(Vec3::new(0.08, 0.1, -0.05), m), 0.0); // φ ≈ 122°
        assert_eq!(d.do_dich(Vec3::new(0.09, 0.1, 0.0), m), 0.0); // φ = 90°
        assert_eq!(d.do_dich(Vec3::new(0.0, 0.3, 0.05), m), 0.0);
        // chuyển tiếp (30° < φ < 70°): giữa 0 và m
        let s = d.do_dich(Vec3::new(0.07, 0.1, 0.06), m); // φ ≈ 49°
        assert!(s > 0.0 && s < m, "{s}");
    }

    #[test]
    fn don_dieu_theo_do_cao_o_hai_bien() {
        let d = dau();
        for m in [-0.020, 0.040] {
            for (x, z) in [(0.0, 0.09), (0.05, 0.07), (0.09, 0.0), (0.06, -0.03)] {
                let mut truoc = f32::MIN;
                for i in 0..=600 {
                    let y = -0.05 + 0.4 * i as f32 / 600.0;
                    let moi = y + d.do_dich(Vec3::new(x, y, z), m);
                    assert!(moi > truoc, "gập lưới ở m={m} ({x},{z}) y={y}");
                    truoc = moi;
                }
            }
        }
    }
}
