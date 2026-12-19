//! Làm mượt đường thô (chuỗi đỉnh dích dắc theo cạnh) thành đường trên da gần trắc địa, thô → mịn:
//! mỗi mức lấy mẫu lại đường hiện có theo độ dài cung (bước h, mốc ghim giữ đúng chỗ, điểm mới chiếu xuống tam
//! giác gần nhất), rồi lặp Gauss–Seidel "kéo về trung điểm hai láng giềng + chiếu xuống da"; h giảm một nửa mỗi
//! mức tới `BUOC_DUONG`. Một mức đơn ở bước mịn hội tụ ~n² vòng (khuếch tán), nên phải đi từ thô.
//! Mỗi điểm luôn là `DiemTam` (trên mặt tam giác) → cách da 0 tới sai số f32; dây cung giữa hai điểm liền nhau
//! lệch khỏi da cỡ h²/(8R) (R bán kính cong): h = 1 mm, R ≥ 2 mm → ≤ 0,06 mm.

use crate::be_mat::{BeMat, DiemTam};
use crate::duong_sach::don_duong;
use crate::duong_tinh::{giu_bam, tinh_chinh, HanhLang};
use crate::duong_va::va_khe;
use crate::kieu::{DuongMat, LoiMat, Vec3};

/// Khoảng cách tối đa giữa hai điểm liền nhau ở mức mịn nhất (mét).
pub const BUOC_DUONG: f32 = 1.0e-3;
/// Mức thô nhất: mỗi đoạn giữa hai mốc có khoảng chừng này điểm.
pub const DIEM_MUC_THO: f32 = 8.0;
/// Số vòng làm mượt tối đa mỗi mức.
pub const SO_LAN_MUOT: usize = 300;
/// Trung điểm dây cung được phép cách da tối đa (mét); lớn hơn thì chèn điểm (`tinh_chinh`).
pub const SAI_DAY_CUNG: f32 = 1.0e-5;
/// Số lượt chèn điểm tối đa của `tinh_chinh`.
pub const SO_LUOT_CHEN: usize = 40;
/// Bề rộng hành lang (số vòng kề quanh đường của lượt trước) mà điểm làm mượt được phép nằm trong.
pub const VONG_HANH_LANG: usize = 2;
/// Số lượt thô → mịn; mỗi lượt dựng lại hành lang quanh kết quả lượt trước (đường dời dần ≤ 2 vòng/lượt).
pub const SO_LUOT_HANH_LANG: usize = 3;
/// Bán kính cong nhỏ nhất coi là da thật (mét): dây dài L được lệch da tới L²/(8R) mà không bị coi là bắc qua khe.
pub const R_CONG_MIN: f32 = 2.0e-3;
/// Số vòng tối đa vá khe + dọn đường + chèn lại ở cuối `lam_muot`.
pub const SO_VONG_DON: usize = 4;
/// Dừng sớm một mức khi điểm dời nhiều nhất trong một vòng nhỏ hơn mức này (mét).
pub const DUNG_MUOT: f32 = 1.0e-8;

/// Đường trên da: điểm + chỉ số điểm của từng mốc ghim (cùng thứ tự mốc, không giảm).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DuongMuot {
    pub diem: Vec<DiemTam>,
    pub ghim: Vec<usize>,
}

/// Chuỗi đỉnh → điểm đúng tại từng đỉnh; `ghim_dinh` = chỉ số mốc trong chuỗi (từ `duong::noi_moc`), không
/// giảm. Đường rỗng, mốc ngoài chuỗi hoặc giảm, đỉnh ngoài lưới → `LoiMat` (không panic).
pub fn tu_chuoi(be: &BeMat, tho: &DuongMat, ghim_dinh: &[usize]) -> Result<DuongMuot, LoiMat> {
    if tho.dinh.is_empty() || ghim_dinh.iter().any(|&g| g >= tho.dinh.len()) {
        return Err(LoiMat::ThieuDuLieu(format!("{}: đường rỗng hoặc mốc ngoài chuỗi", tho.ten)));
    }
    if ghim_dinh.windows(2).any(|w| w[1] < w[0]) {
        return Err(LoiMat::Khac(format!("{}: chỉ số mốc phải không giảm {ghim_dinh:?}", tho.ten)));
    }
    if let Some(&v) = tho.dinh.iter().find(|&&v| v as usize >= be.dinh.len()) {
        return Err(LoiMat::KichThuoc { vat: format!("{}: đỉnh {v}", tho.ten), can: v as usize + 1, co: be.dinh.len() });
    }
    let diem = tho.dinh.iter().map(|&v| be.tai_dinh(v).ok_or_else(|| LoiMat::Khac(format!("{}: đỉnh {v} rời", tho.ten))));
    Ok(DuongMuot { diem: diem.collect::<Result<_, _>>()?, ghim: ghim_dinh.to_vec() })
}

/// Lấy mẫu lại theo độ dài cung, bước ≤ `h`, giữ đúng điểm ghim. Đường hở: mốc đầu/cuối phải là hai đầu đường.
pub fn lay_mau_lai(be: &BeMat, d: &DuongMuot, kin: bool, h: f32, hl: &HanhLang) -> DuongMuot {
    let n = d.diem.len();
    if n < 2 || d.ghim.is_empty() {
        return d.clone();
    }
    let p: Vec<Vec3> = d.diem.iter().map(|x| be.vi_tri(x)).collect();
    let (g, mut ra) = (&d.ghim, DuongMuot { diem: Vec::new(), ghim: vec![0; d.ghim.len()] });
    let so_doan = if kin { g.len() } else { g.len() - 1 };
    for k in 0..so_doan {
        let b = if k + 1 == g.len() { g[0] + n } else { g[k + 1] };
        let idx: Vec<usize> = (g[k]..=b).map(|i| i % n).collect();
        let mut cum = vec![0.0f32];
        for w in idx.windows(2) {
            cum.push(cum[cum.len() - 1] + p[w[0]].distance(p[w[1]]));
        }
        let l = cum[cum.len() - 1];
        let m = ((l / h.max(1e-6)).ceil() as usize).max(1);
        ra.ghim[k] = ra.diem.len();
        ra.diem.push(d.diem[idx[0]]);
        let mut j = 0;
        for s in (1..m).map(|i| l * i as f32 / m as f32) {
            while j + 2 < cum.len() && cum[j + 1] < s {
                j += 1;
            }
            let den = cum[j + 1] - cum[j];
            let t = if den > 0.0 { ((s - cum[j]) / den).clamp(0.0, 1.0) } else { 0.0 };
            let q = p[idx[j]].lerp(p[idx[j + 1]], t);
            ra.diem.push(be.chieu_lan(q, d.diem[idx[j]].tam, hl.cua_doan(k)));
        }
    }
    if !kin {
        ra.ghim[g.len() - 1] = ra.diem.len();
        ra.diem.push(d.diem[n - 1]);
    }
    ra
}

/// Làm mượt tại chỗ (`so_lan` vòng tối đa). Hai đầu đường hở và mọi điểm ghim đứng yên; bước dời nào làm dây
/// cung tới láng giềng bắc qua khe (lệch da quá mức cong cho phép, `giu_bam`) thì bỏ. Trả số vòng đã chạy.
pub fn muot(be: &BeMat, d: &mut DuongMuot, kin: bool, so_lan: usize, hl: &HanhLang) -> usize {
    let n = d.diem.len();
    if n < 3 {
        return 0;
    }
    let mut co_dinh = vec![false; n];
    for &g in &d.ghim {
        co_dinh[g] = true;
    }
    if !kin {
        co_dinh[0] = true;
        co_dinh[n - 1] = true;
    }
    for vong in 0..so_lan {
        let mut doi_max = 0.0f32;
        for i in (0..n).filter(|&i| !co_dinh[i]) {
            let (t, s) = ((i + n - 1) % n, (i + 1) % n);
            let q = (be.vi_tri(&d.diem[t]) + be.vi_tri(&d.diem[s])) * 0.5;
            let cu = be.vi_tri(&d.diem[i]);
            let cho = hl.cho(&d.ghim, kin, i);
            let moi = be.chieu_lan(q, d.diem[i].tam, cho);
            if !giu_bam(be, &d.diem[t], &d.diem[i], &moi, cho) || !giu_bam(be, &d.diem[s], &d.diem[i], &moi, cho) {
                continue;
            }
            doi_max = doi_max.max(be.vi_tri(&moi).distance(cu));
            d.diem[i] = moi;
        }
        if doi_max < DUNG_MUOT {
            return vong + 1;
        }
    }
    so_lan
}

/// Bước mức thô nhất: BUOC_DUONG·2^k sao cho đoạn mốc dài nhất có ~DIEM_MUC_THO điểm.
fn buoc_tho(be: &BeMat, d: &DuongMuot, kin: bool) -> f32 {
    let p: Vec<Vec3> = d.diem.iter().map(|x| be.vi_tri(x)).collect();
    let n = p.len();
    let mut ds_moc = d.ghim.clone();
    ds_moc.push(if kin { d.ghim.first().map_or(n, |&g| g + n) } else { n.saturating_sub(1) });
    let doan_max = ds_moc
        .windows(2)
        .map(|w| (w[0]..w[1]).map(|i| p[i % n].distance(p[(i + 1) % n])).sum::<f32>())
        .fold(0.0f32, f32::max);
    let mut h = BUOC_DUONG;
    while h * DIEM_MUC_THO * 2.0 <= doan_max {
        h *= 2.0;
    }
    h
}

/// Toàn bộ: `SO_LUOT_HANH_LANG` lượt thô → mịn (mỗi lượt hành lang dựng quanh đường lượt trước, lượt đầu quanh
/// chuỗi đỉnh thô), rồi chèn điểm cho dây cung sát da (`tinh_chinh`).
pub fn lam_muot(be: &BeMat, tho: &DuongMat, ghim_dinh: &[usize]) -> Result<DuongMuot, LoiMat> {
    let mut d = tu_chuoi(be, tho, ghim_dinh)?;
    for _ in 0..SO_LUOT_HANH_LANG {
        let hl = HanhLang::tu_diem(be, &d, tho.kin, VONG_HANH_LANG);
        let mut h = buoc_tho(be, &d, tho.kin);
        loop {
            d = lay_mau_lai(be, &d, tho.kin, h, &hl);
            muot(be, &mut d, tho.kin, SO_LAN_MUOT, &hl);
            if h <= BUOC_DUONG {
                break;
            }
            h = (h * 0.5).max(BUOC_DUONG);
        }
    }
    let hl = HanhLang::tu_diem(be, &d, tho.kin, VONG_HANH_LANG);
    tinh_chinh(be, &mut d, tho.kin, BUOC_DUONG, SAI_DAY_CUNG, &hl, SO_LUOT_CHEN);
    // Vá dây bắc qua khe, gộp điểm trùng + cắt nhánh quay lại (luật chung, `duong_sach`), rồi chèn lại dây
    // cung còn dài/lệch da; lặp tới khi không còn gì để vá/cắt (thường 1–2 vòng).
    for _ in 0..SO_VONG_DON {
        let hl = HanhLang::tu_diem(be, &d, tho.kin, VONG_HANH_LANG);
        let va = va_khe(be, &mut d, tho.kin, BUOC_DUONG, SAI_DAY_CUNG, &hl)?;
        let bo = don_duong(be, &mut d, tho.kin);
        if va + bo == 0 {
            break;
        }
        let hl = HanhLang::tu_diem(be, &d, tho.kin, VONG_HANH_LANG);
        tinh_chinh(be, &mut d, tho.kin, BUOC_DUONG, SAI_DAY_CUNG, &hl, SO_LUOT_CHEN);
    }
    Ok(d)
}

#[cfg(test)]
#[path = "duong_muot_thu.rs"]
mod thu;
