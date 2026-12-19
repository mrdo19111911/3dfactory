//! Trọng số da toàn thân sau khi MẶT ghi đè vùng mặt (MAT-4.4). Mỗi đỉnh, từ hàng da thân B (DA):
//! 1. Phần mặt f = min(Σ nhóm rigify, 1, B[head]) — da thân gộp nhóm mặt vào `head`, nên f tách lại phần đó
//!    thành 83 xương rigify (tỉ lệ theo nhóm); `head` còn B[head] − f. Ở đỉnh mảnh da, phần nhóm răng/lưỡi chia lại
//!    cho xương da cùng hàng (`trong_so::bo_trong_mieng`; MAT-6.1: da môi dưới–khoé nghe `teeth.*` 0,3–0,5 nên không
//!    tới đích). Đỉnh mảnh răng: hàng = {xương răng của mảnh: 1}, bỏ qua mọi bước dưới (`rang_cung`, vật cứng).
//! 2. Gauss trắc địa: trong phần mặt, tỉ lệ s = t·c giao cho Gauss trắc địa từ đầu MỌI xương mặt (rigify + lớp
//!    mới; c = độ phủ), còn lại rigify. Nơi rigify phân tán quá k xương (cắt k mất > `mat_muc_tieu`), s được nâng
//!    tới mức nhỏ nhất đủ đạt ("bù phân tán", đếm ở `BaoCaoTrongSo::so_dinh_bu`). KHÔNG bù ở vùng môi–hàm (hàng
//!    rigify có xương `lip.*` hoặc xương thuộc cây con `jaw`): bù dồn trọng số sang xương lớp mới đi theo đầu, làm
//!    đỉnh môi dưới bỏ hàm (ca người kiểm: cây hàm 0,79 → 0,22, cạnh môi giãn 7,7 mm khi hàm quay 15°).
//!    Khoảng cách Gauss đã đối xứng L/R (`doi_xung`) nên lớp Gauss, phủ và quyết định bù đều gương nhau.
//! 3. Mặt nạ m (luật B1, `mat_na`): mọi xương thân khác `head` (cổ…) nhân (1 − m). Nên đỉnh cao hơn
//!    y_môi_dưới − duoi_moi (m = 1) chỉ còn head + xương mặt. Quanh cằm (trường φ, `mat_na::he_cam`) mép hạ dần tới
//!    đáy cằm và phần bớt chia lại theo tỉ lệ phần mặt sẵn có; xa cằm (φ = 0) mép giữ luật 15 mm, phần bớt dồn `head`.
//! 4. Cắt ≤ k (`cat::cat_k`), báo mất mát.
//!    Tổng hàng giữ nguyên = Σ B (= 1) ở mọi bước, không cần chuẩn hoá ép.

use crate::cat::cat_k;
use crate::cay::HAM;
use crate::kieu::{BaoCaoTrongSo, DaMat, LoiMat, ThamSoTrongSo, VaoTrongSo, XuongMat, KHONG_CHA};
use crate::mat_na::{he_cam, mat_na_cam, y_cam_duoi};
use crate::rang_cung::{la_xuong_rang, phan_manh};
use crate::trong_so::{bo_trong_mieng, da_tu_hang, gauss_lop, hang_rigify, la_trong_mieng, Hang, PhuLop};

impl Default for ThamSoTrongSo {
    /// σ 4 mm ≈ một bước xương lớp mới trên bờ mí/viền môi; độ phủ σ 8 mm; lớp mới nhận 60 % phần mặt nơi phủ
    /// đủ; k = 8 (mức phim), nâng phần lớp Gauss khi cắt 8 mất > 10 %; B1: 15 mm dưới môi dưới, dải chuyển tiếp 20 mm.
    fn default() -> Self {
        ThamSoTrongSo { sigma: 0.004, sigma_phu: 0.008, ty_le_lop: 0.6, k: 8, mat_muc_tieu: 0.10, duoi_moi: 0.015, dai_chuyen: 0.02 }
    }
}

/// Kiểm đầu vào; trả (chỉ số `head`, số xương rigify).
fn kiem(v: &VaoTrongSo, ts: &ThamSoTrongSo) -> Result<(u32, usize), LoiMat> {
    let n = v.dinh.len();
    if v.da_than.so_dinh() != n {
        return Err(LoiMat::KichThuoc { vat: "da thân (số đỉnh)".into(), can: n, co: v.da_than.so_dinh() });
    }
    v.da_than.kiem(n, v.ten_than.len())?;
    if v.manh.len() != n {
        return Err(LoiMat::KichThuoc { vat: "mảnh lưới (số đỉnh)".into(), can: n, co: v.manh.len() });
    }
    let dau = v.ten_than.iter().position(|t| t == "head").ok_or_else(|| LoiMat::ThieuDuLieu("xương thân `head`".into()))?;
    let so_r = v.bo.so_rigify;
    if so_r > v.bo.xuong.len() {
        return Err(LoiMat::KichThuoc { vat: "bo.so_rigify".into(), can: v.bo.xuong.len(), co: so_r });
    }
    let duong = [ts.sigma, ts.sigma_phu].iter().all(|x| x.is_finite() && *x > 0.0);
    let hop = duong && (0.0..=1.0).contains(&ts.ty_le_lop) && (0.0..=1.0).contains(&ts.mat_muc_tieu) && ts.k > 0 && ts.duoi_moi.is_finite() && ts.dai_chuyen.is_finite();
    if !hop || !v.y_moi_duoi.is_finite() || ts.duoi_moi < 0.0 || ts.dai_chuyen < 0.0 {
        return Err(LoiMat::Khac(format!("tham số trọng số không hợp lệ: {ts:?}, y_môi_dưới {}", v.y_moi_duoi)));
    }
    Ok((dau as u32, so_r))
}

/// Dựng trọng số da toàn thân có vùng mặt (xem đầu file). Chỉ số xương ra: `< so_than` = thân, `so_than + b` =
/// `bo.xuong[b]`.
///
/// Dựng MỘT lần trên lưới dáng gốc (lưới nghỉ, `dang[0]`); đổi dáng thì đầu xương (`KhopDinh`) đi theo lưới còn
/// trọng số giữ nguyên. Tiêu chí MAT-4.4 (mất trung bình < 1 %, tệ nhất < 15 %) chỉ được kiểm ở dáng gốc: dựng lại
/// trên dáng khác có thể vượt (người kiểm đo eyes_big ±1 tệ nhất 27,9 %).
pub fn dung_trong_so(v: &VaoTrongSo, ts: &ThamSoTrongSo) -> Result<DaMat, LoiMat> {
    let (dau, so_r) = kiem(v, ts)?;
    let (n, so_than) = (v.dinh.len(), v.ten_than.len() as u32);
    let mut rig = hang_rigify(v.nhom, &v.bo.xuong[..so_r], n)?;
    let trong_mieng: Vec<bool> = v.bo.xuong[..so_r].iter().map(|x| la_trong_mieng(&x.ten)).collect();
    let la_rang: Vec<bool> = v.bo.xuong[..so_r].iter().map(|x| la_xuong_rang(&x.ten)).collect();
    let co_canh: Vec<bool> = (0..n).map(|i| i < v.ke_da.so_dinh() && !v.ke_da.hang(i).is_empty()).collect();
    let (la_da, cung) = phan_manh(v.manh, &co_canh, &rig, &la_rang);
    bo_trong_mieng(&mut rig, &trong_mieng, &la_da);
    let khoa = khoa_bu(&v.bo.xuong[..so_r]);
    let mut lop = gauss_lop(v.dinh, v.ke_da, &v.bo.xuong, 0, ts.sigma, ts.sigma_phu);
    // Đỉnh không có cạnh da (mắt, răng, lưỡi, hoặc đỉnh nguồn lẻ): không nhận lớp Gauss.
    lop.iter_mut().enumerate().filter(|(i, _)| *i >= v.ke_da.so_dinh() || v.ke_da.hang(*i).is_empty()).for_each(|(_, p)| *p = PhuLop::default());
    let vung: Vec<bool> = (0..n).map(|i| !rig[i].is_empty() || co_dau(v, i, dau)).collect();
    let y_chuan = v.y_moi_duoi - ts.duoi_moi;
    let y_cam = y_cam_duoi(v.bo, v.dinh)?.map_or(y_chuan, |c| y_chuan.min(c));
    let phi = he_cam(v.bo, v.dinh)?;
    let mat_na = mat_na_cam(v.dinh, &vung, y_chuan, y_cam, &phi, ts.dai_chuyen);
    // Báo cáo: trên y_chuan mọi đỉnh m = 1; dưới (mép thấp nhất thật dùng − dải) mọi đỉnh m = 0.
    let phi_max = phi.iter().zip(&vung).filter(|x| *x.1).map(|x| *x.0).fold(0.0f32, f32::max);
    let (y_tren, y_duoi) = (y_chuan, y_chuan + phi_max * (y_cam - y_chuan) - ts.dai_chuyen);
    let nc = NguCanh { v, ts, dau, so_than, khoa: &khoa, phi: &phi };
    let (hang, bu): (Vec<Hang>, Vec<bool>) = (0..n)
        .map(|i| match cung[i] {
            Some(b) => (vec![(so_than + b, 1.0)], false),
            None => hang_dinh(&nc, i, &rig[i], &lop[i], mat_na[i]),
        })
        .unzip();
    let truoc_cat = da_tu_hang(hang);
    let (da, cat) = cat_k(&truoc_cat, ts.k);
    let (mut tong, mut so_dau, mut qua_k) = (0.0f64, 0usize, 0usize);
    // Hàng của `da_tu_hang` đã xếp giảm dần nên phần bỏ = các ô sau k.
    for (i, &trong_vung) in vung.iter().enumerate() {
        let w = truoc_cat.hang(i).1;
        qua_k += (w.len() > ts.k) as usize;
        if trong_vung && !w.is_empty() {
            so_dau += 1;
            tong += w.iter().skip(ts.k).map(|&x| x as f64).sum::<f64>() / w.iter().map(|&x| x as f64).sum::<f64>();
        }
    }
    let mat_dau = if so_dau > 0 { (tong / so_dau as f64) as f32 } else { 0.0 };
    let bao = BaoCaoTrongSo { cat, mat_trung_binh_dau: mat_dau, so_dinh_dau: so_dau, y_tren, y_duoi,so_dinh_qua_k: qua_k, so_dinh_bu: bu.iter().filter(|&&b| b).count(), so_dinh_cung: cung.iter().flatten().count() };
    Ok(DaMat { da, truoc_cat, so_than: so_than as usize, mat_na, bao })
}

/// Đỉnh `i` thuộc vùng đầu theo da thân: có `head`, hoặc có xương thân nằm ngay dưới đầu (`neck`).
fn co_dau(v: &VaoTrongSo, i: usize, dau: u32) -> bool {
    v.da_than.hang(i).0.iter().any(|&b| b == dau || v.ten_than[b as usize] == "neck")
}

/// Ngữ cảnh chung khi dựng hàng từng đỉnh.
struct NguCanh<'a> {
    v: &'a VaoTrongSo<'a>,
    ts: &'a ThamSoTrongSo,
    dau: u32,
    so_than: u32,
    /// Xương rigify chặn bù phân tán (vùng môi–hàm).
    khoa: &'a [bool],
    /// Hệ số theo cằm φ mỗi đỉnh (`mat_na::he_cam`).
    phi: &'a [f32],
}

/// Xương vùng môi–hàm: tên `lip.*`, hoặc chuỗi cha đi tới `jaw` (gồm `jaw`). Cha hỏng/vòng: dừng sau số xương bước.
fn khoa_bu(xuong: &[XuongMat]) -> Vec<bool> {
    let theo_ham = |mut b: usize| {
        for _ in 0..=xuong.len() {
            if xuong[b].ten == HAM {
                return true;
            }
            match xuong[b].cha {
                c if c == KHONG_CHA || c as usize >= xuong.len() => return false,
                c => b = c as usize,
            }
        }
        false
    };
    (0..xuong.len()).map(|b| xuong[b].ten.starts_with("lip.") || theo_ham(b)).collect()
}

/// Phần trọng số bị bỏ khi giữ k ô nặng nhất (trên tổng hàng).
fn duoi_k(h: &Hang, k: usize) -> f32 {
    let mut w: Vec<f32> = h.iter().map(|x| x.1).collect();
    w.sort_by(|a, b| b.total_cmp(a));
    let tong: f32 = w.iter().sum();
    if tong > 0.0 { w.iter().skip(k).sum::<f32>() / tong } else { 0.0 }
}

/// Hàng một đỉnh (các bước 1–3 ở đầu file). Phần lớp Gauss s = t·c; nếu hàng khi đó cắt k vẫn mất quá
/// `mat_muc_tieu` (rigify phân tán quá k xương, vd lớp lót hốc mắt 14 xương) thì nâng s lên NHỎ NHẤT đủ đạt
/// (chia đôi trên [t·c, 1]): lệch khỏi rigify ít nhất mà k ảnh hưởng vẫn biểu diễn được. Đỉnh vùng môi–hàm không bù.
/// Trả (hàng, có bù hay không).
fn hang_dinh(nc: &NguCanh, i: usize, rig: &Hang, lop: &PhuLop, m: f32) -> (Hang, bool) {
    let s0 = if lop.hang.is_empty() { 0.0 } else { nc.ts.ty_le_lop * lop.phu };
    let ra = hang_voi(nc, i, rig, lop, m, s0);
    let khoa = rig.iter().any(|x| nc.khoa.get(x.0 as usize).copied().unwrap_or(false));
    if khoa || lop.hang.is_empty() || duoi_k(&ra, nc.ts.k) <= nc.ts.mat_muc_tieu {
        return (ra, false);
    }
    let (mut thap, mut cao) = (s0, 1.0f32);
    for _ in 0..20 {
        let giua = 0.5 * (thap + cao);
        if duoi_k(&hang_voi(nc, i, rig, lop, m, giua), nc.ts.k) <= nc.ts.mat_muc_tieu {
            cao = giua;
        } else {
            thap = giua;
        }
    }
    (hang_voi(nc, i, rig, lop, m, cao), true)
}

/// Hàng một đỉnh với phần lớp Gauss `s` trong phần mặt.
fn hang_voi(nc: &NguCanh, i: usize, rig: &Hang, lop: &PhuLop, m: f32, s: f32) -> Hang {
    let (xb, wb) = nc.v.da_than.hang(i);
    let h: f32 = xb.iter().zip(wb).filter(|(&b, _)| b == nc.dau).map(|(_, &w)| w).sum();
    let fs: f32 = rig.iter().map(|x| x.1).sum();
    let f = if fs > 0.0 { fs.min(1.0).min(h) } else { 0.0 };
    let mut ra: Hang = Vec::new();
    fn cong(ra: &mut Hang, b: u32, w: f32) {
        if w > 0.0 {
            match ra.iter_mut().find(|x| x.0 == b) {
                Some(o) => o.1 += w,
                None => ra.push((b, w)),
            }
        }
    }
    for &(b, w) in rig {
        cong(&mut ra, nc.so_than + b, (1.0 - s) * f * w / fs);
    }
    for &(b, w) in &lop.hang {
        cong(&mut ra, nc.so_than + b, s * f * w);
    }
    let mut chuyen = 0.0f32;
    let mut than: Hang = Vec::new();
    for (&b, &w) in xb.iter().zip(wb).filter(|(&b, _)| b != nc.dau) {
        cong(&mut than, b, (1.0 - m) * w);
        chuyen += m * w;
    }
    // Phần thân bị mặt nạ gỡ: phần φ·chuyển chia lại cho phần MẶT sẵn có của đỉnh (xương mặt + head còn lại) đúng
    // theo tỉ lệ hiện có — chỉ chuẩn hoá lại, không dồn riêng sang xương nào; quanh cằm (φ = 1) hàm vốn áp đảo nên
    // đỉnh môi–cằm vẫn đi cứng theo hàm (MAT-7.3). Phần (1 − φ)·chuyển dồn sang `head` như luật gốc (xa cằm φ = 0:
    // góc hàm, gáy giữ y hệt trước). Tổng hàng giữ nguyên.
    let dau0 = h - f;
    let mat: f32 = ra.iter().map(|x| x.1).sum::<f32>() + dau0;
    let chia = if mat > 0.0 { nc.phi.get(i).copied().unwrap_or(0.0) * chuyen } else { 0.0 };
    let he = if mat > 0.0 { 1.0 + chia / mat } else { 1.0 };
    ra.iter_mut().for_each(|x| x.1 *= he);
    ra.extend(than);
    cong(&mut ra, nc.dau, dau0 * he + (chuyen - chia));
    ra
}

#[cfg(test)]
#[path = "trong_so_mat_thu.rs"]
mod thu;
