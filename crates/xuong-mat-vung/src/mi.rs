//! Vùng mí (MAT-5.2): eyeBlink / eyeSquint / eyeWide L/R, và mí theo nhìn (núm eyeLook* của MAT-5.3).
//! Cách làm: xương DẢI quanh tâm nhãn cầu. Mỗi mí mỗi bên có `so_dai` xương, đầu = tâm mắt (khớp rigify, đi
//! theo dáng); xương thứ j quay j/so_dai × góc của núm. Đỉnh da có hệ số f (`mi_truong`) gắn vào hai dải kề
//! nhau (nội suy tuyến tính) → quay ≈ f × góc. Vì mọi chuyển động là quay quanh tâm mắt và các núm cộng
//! log-quat trên CÙNG một xương, tổ hợp nhắm × nhìn vẫn là phép quay (giữ bán kính) — hình sửa tuyến tính
//! cộng dời thì không (nhắm + nhìn lên co bán kính tới ~2 mm, xuyên nhãn cầu). Phần giác mạc lồi (bán kính
//! mặt ngoài đổi theo hướng) bù bằng co giãn ĐẨY RA theo bán kính trên chính các xương dải (`mi_day`). Mí theo nhìn nằm ở đây (không ở vùng nhãn
//! cầu) để cùng hệ xương với nhắm; `lai` đọc cả trọng số eyeLook*. Góc khép chỉ đo trên da ngoài nhãn cầu
//! (`mi_khuat`); khe còn lại ở khoé nhìn dọc trục mắt được khép bằng hình sửa da mặt trước (`mi_truoc`, đo bằng
//! `mi_khe`). Cuối cùng hình sửa TIẾP XÚC (`mi_tiep_ho`): gỡ cặp da cắt mới ở nếp khoé + giữ khe nhãn cầu trên dáng
//! thật của từng núm / núm × hướng nhìn, ghép đa thức qua mốc.

use crate::kieu::{BangLai, LoiMat, NutArkit, RaVung, TrongNut, Trs, VaoVung, Vec3, VungMat, VungTen, XuongMat};
use crate::mi_tiep_ho::{sua_tiep, DatTiep};
use crate::mi_day::{day_ra, DatDay};
use crate::mi_khuat::khuat;
use crate::mi_sua::{gop_hinh, sua_nham_nheo};
use crate::mi_truoc::{sua_truoc, DatTruoc};
use crate::mi_truong::{truong_mi, DatTruongMi, TruongMi};
use crate::nhan_cau::truc_nhin;
use crate::nhan_cau_hinh::{tim_mat, MatCau};
use crate::vung_chung::NenVung;
use xuong_kieu::kieu::{q_tu_truc_goc, Da, KhopDinh};
use xuong_mat::kieu::KHONG_CHA;
use xuong_mat::tron::lai_theo_bang;

#[path = "mi_gian.rs"]
pub(crate) mod mi_gian;
#[path = "mi_cat.rs"]
pub(crate) mod mi_cat;
#[path = "mi_kin.rs"]
pub(crate) mod mi_kin;
#[path = "mi_len.rs"]
mod mi_len;

/// Vùng mí (MAT-5.2).
pub struct VungMi;

const NUT: &[NutArkit] = {
    use NutArkit::*;
    &[EyeBlinkLeft, EyeSquintLeft, EyeWideLeft, EyeBlinkRight, EyeSquintRight, EyeWideRight]
};

/// Tham số vùng mí. Góc theo độ; phần theo nhìn = tỉ lệ góc nhãn cầu (mí trên khi nhìn xuống: kế hoạch ≥ 40 %).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoMi {
    pub so_dai: usize,
    pub truong: DatTruongMi,
    /// Phần góc khép do mí trên đi (còn lại mí dưới).
    pub ty_le_tren: f32,
    pub goc_mo_to: f32,
    pub goc_nheo: f32,
    /// Theo nhìn: [mí trên xuống, mí trên lên, mí dưới xuống, mí dưới lên, ngang (cả hai mí)]. Xuống bằng nhau
    /// ở hai mí để nhắm + nhìn xuống không khép quá (mí vượt nhau); ngang 0 (quay quanh trục Y của hai mí khác
    /// góc khép không trùng nhau ở đường khép).
    pub theo: [f32; 5],
    pub day: DatDay,
    pub truoc: DatTruoc,
    pub tiep: DatTiep,
}

impl Default for ThamSoMi {
    fn default() -> Self {
        ThamSoMi {
            so_dai: 8,
            truong: DatTruongMi { d1: 0.28, d2: 0.95, khe: 1e-4, min: 0.08 },
            ty_le_tren: 0.8,
            goc_mo_to: 10.5,
            goc_nheo: 9.0,
            theo: [0.6, 0.6, 0.6, 0.3, 0.0],
            day: DatDay::default(),
            truoc: DatTruoc::default(),
            tiep: DatTiep::default(),
        }
    }
}

/// Véc-tơ trục–góc (rad) ở f = 1 của mí `mi` (0 trên / 1 dưới) bên `ben` cho từng núm.
pub fn truc_mi(ts: &ThamSoMi, goc_khep: f32, mi: usize, ben: usize) -> Vec<(NutArkit, Vec3)> {
    use NutArkit::*;
    let b = |l: NutArkit, r: NutArkit| if ben == 0 { l } else { r };
    let x = Vec3::X;
    let mut v = if mi == 0 {
        vec![(b(EyeBlinkLeft, EyeBlinkRight), x * goc_khep * ts.ty_le_tren), (b(EyeWideLeft, EyeWideRight), -x * ts.goc_mo_to.to_radians())]
    } else {
        vec![(b(EyeBlinkLeft, EyeBlinkRight), -x * goc_khep * (1.0 - ts.ty_le_tren)), (b(EyeSquintLeft, EyeSquintRight), -x * ts.goc_nheo.to_radians())]
    };
    let (xuong, len) = (ts.theo[2 * mi], ts.theo[2 * mi + 1]);
    for (n, g) in truc_nhin(ben) {
        let k = if g.x > 0.0 { xuong } else if g.x < 0.0 { len } else { ts.theo[4] };
        v.push((n, g * k));
    }
    v
}

/// Xương + da + bảng lái của các dải (chưa có hình sửa).
fn xuong_dai(n: usize, mat: &[MatCau; 2], tr: &TruongMi, ts: &ThamSoMi) -> RaVung {
    let giua = (mat[0].tam + mat[1].tam) * 0.5;
    let mut xuong = vec![XuongMat { ten: "mi.goc".into(), cha: KHONG_CHA, dau: KhopDinh::co_dinh(giua), duoi: KhopDinh::co_dinh(giua + Vec3::Y * 0.01) }];
    let mut bang = BangLai::default();
    let so = ts.so_dai;
    for ben in 0..2 {
        for mi in 0..2 {
            let truc = truc_mi(ts, tr.goc_khep, mi, ben);
            for j in 1..=so {
                let b = xuong.len() as u16;
                let ten = format!("mi.{}.{j}.{}", ["tren", "duoi"][mi], ["L", "R"][ben]);
                xuong.push(XuongMat { ten, cha: 0, dau: mat[ben].dau.clone(), duoi: mat[ben].duoi.clone() });
                let phan = j as f32 / so as f32;
                bang.dong.extend(truc.iter().map(|(nut, v)| (*nut, b, Trs { r: q_tu_truc_goc(*v * phan), ..Trs::DON_VI })));
            }
        }
    }
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for i in 0..n {
        match tr.he_so.get(i).copied().flatten() {
            Some((mi, ben, f)) => {
                let t = f.clamp(0.0, 1.0) * so as f32;
                let j0 = (t.floor() as usize).min(so - 1);
                let s = t - j0 as f32;
                let goc = 1 + (ben as usize * 2 + mi as usize) * so;
                let ma = |j: usize| if j == 0 { 0 } else { (goc + j - 1) as u32 };
                for (x, w) in [(ma(j0), 1.0 - s), (ma(j0 + 1), s)] {
                    if w > 0.0 {
                        da.xuong.push(x);
                        da.trong_so.push(w);
                    }
                }
            }
            None => {
                da.xuong.push(0);
                da.trong_so.push(1.0);
            }
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    RaVung { xuong, da, bang, sua: Vec::new() }
}

/// Dựng vùng mí. Trả kết quả, hai nhãn cầu, trường hệ số.
pub fn dung_mi(vao: &VaoVung, ts: &ThamSoMi) -> Result<(RaVung, [MatCau; 2], TruongMi), LoiMat> {
    if ts.so_dai == 0 || !(0.0..=1.0).contains(&ts.ty_le_tren) || ts.theo.iter().any(|k| !k.is_finite()) {
        return Err(LoiMat::Khac("tham số mí không hợp lệ".into()));
    }
    let nen = NenVung::moi(vao)?;
    let mat = tim_mat(vao)?;
    let an = khuat(&nen, &mat);
    let tr = truong_mi(vao, &nen, &mat, &an, &ts.truong)?;
    let mut ra = xuong_dai(nen.dinh.len(), &mat, &tr, ts);
    let day = day_ra(&nen, &mat, &tr, &ra, 2 * ts.so_dai, &ts.day)?;
    ra.bang.dong.extend(day);
    let chon: Vec<bool> = tr.he_so.iter().map(|h| matches!(h, Some((1, _, _)))).collect();
    let truoc = sua_truoc(&ra, &nen, &mat, &tr, &an, &ts.truoc);
    ra.sua = sua_nham_nheo(&ra, &nen.dinh, &chon);
    ra.sua.extend(truoc);
    ra.sua.extend(mi_len::sua_len(&ra, &nen.dinh, ts));
    // Sau hình nhắm thẳng (bước 1 của tiếp xúc): mang chúng theo quay nhìn lên/xuống.
    sua_tiep(&mut ra, &nen, &mat, &tr, &an, (&ts.tiep, &ts.truoc), &|r| mi_len::mang(r, &nen.dinh, &tr, ts));
    ra.sua = gop_hinh(std::mem::take(&mut ra.sua), nen.dinh.len());
    Ok((ra, mat, tr))
}

impl VungMat for VungMi {
    fn ten(&self) -> VungTen {
        VungTen::Mi
    }
    fn nut(&self) -> &'static [NutArkit] {
        NUT
    }
    fn dung(&self, vao: &VaoVung) -> Result<RaVung, LoiMat> {
        dung_mi(vao, &ThamSoMi::default()).map(|r| r.0)
    }
    fn lai(&self, ra: &RaVung, w: &TrongNut, tu_the: &mut [Trs]) {
        lai_theo_bang(&ra.bang, w, tu_the);
    }
    fn theo(&self) -> &'static [(&'static str, &'static str, f32)] {
        &[("mi.tren.8.L", "nhan_cau.L", 0.6), ("mi.tren.8.R", "nhan_cau.R", 0.6)]
    }
}


#[cfg(test)]
mod thu {
    use super::*;
    use crate::mi_gia::dau_gia_mi_mat;
    use xuong_mat::tron::tron;

    #[test]
    fn nham_tren_dau_gia() {
        let g = dau_gia_mi_mat();
        let (ra, _, tr) = dung_mi(&g.vao(), &ThamSoMi::default()).unwrap();
        ra.da.kiem(g.nv.dinh.len(), ra.xuong.len()).unwrap();
        assert!(tr.goc_khep > 0.5, "góc khép {}", tr.goc_khep);
        let nen = &g.nv.dinh;
        let mut out = vec![Vec3::ZERO; nen.len()];
        let mut w = [0.0f32; 52];
        w[NutArkit::EyeBlinkLeft.chi_so()] = 1.0;
        w[NutArkit::EyeBlinkRight.chi_so()] = 1.0;
        tron(&[&VungMi], std::slice::from_ref(&ra), &w, nen, &mut out);
        for m in &g.mi {
            let (a, b) = (m.cap.tren[8] as usize, m.cap.duoi[8] as usize);
            let (truoc, sau) = (nen[a].distance(nen[b]), out[a].distance(out[b]));
            assert!(sau < 0.25 * truoc, "khe giữa {truoc} → {sau}");
        }
        let lat = |v: Vec3| Vec3::new(-v.x, v.y, v.z);
        // Cặp GƯƠNG thật (vỏ mí phải của đầu giả là bản tịnh tiến, cột cùng chỉ số không phải ảnh gương).
        let l = g.mi[0].cap.tren[8] as usize;
        let r = xuong_mat::doi_xung::cap_guong(nen, 5e-4)[l].unwrap() as usize;
        assert!((out[l] - nen[l]).distance(lat(out[r] - nen[r])) < 1e-5, "đối xứng");
    }
}
