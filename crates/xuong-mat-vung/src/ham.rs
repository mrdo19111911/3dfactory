//! Vùng hàm (MAT-5.7): jawOpen (há quanh bản lề lồi cầu, khe răng cửa theo kế hoạch), jawForward (dời trước),
//! jawLeft/Right (xoay ngang quanh trục đứng qua bản lề); giới hạn cứng 25° kẹp trong `lai`.
//! Xương: 0 = `ham.goc` (đứng yên), 1 = `ham` (đầu = bản lề, đuôi = mép răng cửa dưới hoặc hướng trước),
//! 2 = `ham.luoi.goc` (gốc lưỡi: chỉ trượt, `ham_nhap`). Da: đỉnh i nghe `ham` trọng số w_i (`ham_trong_so`), phần còn
//! lại `ham.goc` → LBS quanh bản lề; răng dưới w = 1 nên dời CỨNG theo hàm, răng trên w = 0 nên đứng yên; lưỡi mềm
//! về gốc khi há, cứng khi trượt; trượt có hạ tách khớp (`ham_nhap`, A + B 2026-12-12). Hình sửa: tiếp xúc lưỡi –
//! răng trên khi trượt (`ham_luoi_cham`) và da lót má – răng trên khi trượt ngang (`ham_da_cham`).

use crate::ham_khop::{ban_le, mat_na};
use crate::ham_nhap::{them_dong, XUONG_LUOI_GOC};
use crate::ham_kieu::{HinhHam, ThamSoHam, GOC_TOI_DA, XUONG_HAM};
use crate::ham_rang::{goc_theo_khe, mep_rang, phan_rang, tam_loai};
use xuong_kieu::kieu::LoaiBe;
use crate::ham_trong_so::trong_so_ham;
use crate::kieu::{BangLai, LoiMat, NutArkit, RaVung, TrongNut, Trs, VaoVung, Vec3, VungMat, VungTen, XuongMat};
use crate::vung_chung::NenVung;
use xuong_mat::kieu::{Da, KhopDinh, Quat, KHONG_CHA};
use xuong_mat::tron::lai_theo_bang;

/// Vùng hàm (MAT-5.7).
pub struct VungHam;

const NUT: &[NutArkit] = {
    use NutArkit::*;
    &[JawForward, JawLeft, JawRight, JawOpen]
};

/// Dựng hình học hàm (bản lề, phân răng, góc há, trọng số) trên `vao.luoi`.
pub fn dung_hinh_ham(vao: &VaoVung, ts: &ThamSoHam) -> Result<HinhHam, LoiMat> {
    dung_hinh_nen(vao, ts).map(|r| r.0)
}

/// Như `dung_hinh_ham`, trả thêm lưới da nền (cho hình sửa da `ham_da_cham`).
fn dung_hinh_nen(vao: &VaoVung, ts: &ThamSoHam) -> Result<(HinhHam, NenVung), LoiMat> {
    let nen = NenVung::moi(vao)?;
    let (_, loi_cau) = ban_le(vao.khop, &nen.dinh, ts)?;
    let bl = 0.5 * (loi_cau[0] + loi_cau[1]);
    let rang = phan_rang(vao);
    let mep = mep_rang(&nen.dinh, &rang, ts);
    let goc_mo = match &mep {
        Some(m) if m.duoi.z > bl.z && m.duoi.y < bl.y => goc_theo_khe(m, bl, ts.khe_muc_tieu),
        Some(_) => return Err(LoiMat::Khac("mép răng cửa dưới không nằm trước–dưới bản lề".into())),
        None => ts.goc_du_phong.min(GOC_TOI_DA),
    };
    let mut w = trong_so_ham(vao, &nen, &rang, Some(&mat_na(vao.khop, &nen.dinh, ts)?));
    crate::ham_nhap::mem_luoi(&nen.dinh, &rang.luoi, ts, &mut w);
    Ok((HinhHam { ban_le: bl, loi_cau, goc_mo, mep, rang, w }, nen))
}

/// Dựng vùng hàm: trả `RaVung` và hình học hàm.
pub fn dung_ham(vao: &VaoVung, ts: &ThamSoHam) -> Result<(RaVung, HinhHam), LoiMat> {
    let (h, nen) = dung_hinh_nen(vao, ts)?;
    let (k, _) = ban_le(vao.khop, &vao.luoi.dinh, ts)?;
    let p = k.vi_tri(&vao.luoi.dinh);
    let duoi = h.mep.map_or(p + Vec3::Z * 0.05, |m| m.duoi);
    let mut xuong = vec![
        XuongMat { ten: "ham.goc".into(), cha: KHONG_CHA, dau: k.clone(), duoi: KhopDinh { lech: k.lech + Vec3::Y * 0.01, ..k.clone() } },
        XuongMat { ten: "ham".into(), cha: 0, dau: k.clone(), duoi: KhopDinh { lech: k.lech + (duoi - p), ..k } },
    ];
    let la_l = crate::ham_nhap::them_xuong_luoi(&mut xuong, &h, ts);
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for (i, &w) in h.w.iter().enumerate() {
        let cap = if la_l.get(i).copied().unwrap_or(false) { [XUONG_HAM as u32, XUONG_LUOI_GOC as u32] } else { [XUONG_HAM as u32, 0] };
        for (b, x) in [(cap[0], w), (cap[1], 1.0 - w)] {
            if x > 0.0 {
                da.xuong.push(b);
                da.trong_so.push(x);
            }
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    let b = XUONG_HAM as u16;
    let quay = |q: Quat| Trs { r: q, ..Trs::DON_VI };
    let mut bang = BangLai {
        dong: vec![
            (NutArkit::JawOpen, b, quay(Quat::from_rotation_x(h.goc_mo))),
            (NutArkit::JawForward, b, Trs { t: Vec3::Z * ts.dua_truoc, ..Trs::DON_VI }),
            (NutArkit::JawLeft, b, quay(Quat::from_rotation_y(ts.goc_ngang))),
            (NutArkit::JawRight, b, quay(Quat::from_rotation_y(-ts.goc_ngang))),
        ],
    };
    them_dong(&mut bang, ts, xuong.len());
    let sua = if la_l.is_empty() {
        Vec::new()
    } else {
        let (tr, tl) = (tam_loai(vao, LoaiBe::Rang), tam_loai(vao, LoaiBe::Luoi));
        let mut s = crate::ham_luoi_cham::sua_cham(&vao.luoi.dinh, &h, ts, &tr, tl);
        s.extend(crate::ham_da_cham::sua_da(&nen, &h, ts, p));
        s
    };
    Ok((RaVung { xuong, da, bang, sua }, h))
}

/// Delta (m) trên `nen` của vùng hàm ở trọng số núm `w` (LBS quanh bản lề, đúng như `tron`). Dùng cho vùng môi
/// (MouthClose cần trường jawOpen thật) và phối hợp MAT-6.3.
pub fn truong_ham(vao: &VaoVung, nen: &[Vec3], w: &TrongNut) -> Result<Vec<Vec3>, LoiMat> {
    let (ra, h) = dung_ham(vao, &ThamSoHam::default())?;
    if nen.len() != h.w.len() {
        return Err(LoiMat::KichThuoc { vat: "lưới cho trường hàm".into(), can: h.w.len(), co: nen.len() });
    }
    let mut tt = vec![Trs::DON_VI; ra.xuong.len()];
    VungHam.lai(&ra, w, &mut tt);
    if ra.xuong.len() > XUONG_HAM + 1 {
        return Ok(crate::ham_nhap::truong_lbs(&ra, &tt, nen));
    }
    let (t, dau) = (tt[XUONG_HAM], ra.xuong[XUONG_HAM].dau.vi_tri(nen));
    Ok(nen.iter().zip(&h.w).map(|(p, &k)| (dau + t.r * (t.s * (*p - dau)) + t.t - *p) * k).collect())
}

impl VungMat for VungHam {
    fn ten(&self) -> VungTen {
        VungTen::Ham
    }
    fn nut(&self) -> &'static [NutArkit] {
        NUT
    }
    fn dung(&self, vao: &VaoVung) -> Result<RaVung, LoiMat> {
        dung_ham(vao, &ThamSoHam::default()).map(|r| r.0)
    }
    /// Trọng số núm kẹp [0, 1]; góc quay tổng của xương hàm kẹp ≤ 25° (giới hạn cứng).
    fn lai(&self, ra: &RaVung, w: &TrongNut, tu_the: &mut [Trs]) {
        let mut k = *w;
        NUT.iter().for_each(|n| k[n.chi_so()] = k[n.chi_so()].clamp(0.0, 1.0));
        lai_theo_bang(&ra.bang, &k, tu_the);
        for t in tu_the.iter_mut().skip(XUONG_HAM) {
            let (truc, goc) = t.r.to_axis_angle();
            if goc > GOC_TOI_DA {
                t.r = Quat::from_axis_angle(truc, GOC_TOI_DA);
            }
        }
        let tach = crate::ham_nhap::doi_tach(&ra.bang, w);
        if tach != Vec3::ZERO {
            tu_the.iter_mut().skip(XUONG_HAM).for_each(|t| t.t += tach);
        }
    }
    fn theo(&self) -> &'static [(&'static str, &'static str, f32)] {
        &[]
    }
}

#[cfg(test)]
#[path = "ham_thu.rs"]
mod thu;
