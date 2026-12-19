//! Chuyển dáng L3 (MAT-2.5): hình L3 (vd `eyeBlink`) làm trên mặt gốc → mặt đã đổi dáng (thanh L2).
//! Bước 1 (`chuyen_dang`): delta đổi hướng theo khung đỉnh (MAT-2.2): delta mới = khung_moi · (khung_goc⁻¹ · delta).
//! Chỉ bước này thì độ lớn delta giữ như mặt gốc nên mắt to hơn còn hở, mắt nhỏ hơn bị đè (Python cũ: hở 2,5 /
//! đè 2,4 mm). Bước 2 (`chuyen_dang_khep`): áp hình đã chuyển lên dáng mới rồi khép lại các cặp bờ bằng
//! `khep_lan_co_huong` (MAT-2.4 có dấu, quay quanh tâm nhãn cầu của dáng mới; chiều "trên" theo dáng mới
//! đang mở nên cặp đè cũng được gỡ) và gộp phần bù vào delta.
//! Mặt gốc: nếu hình L3 vốn đã khép (khe ≤ `KHE_CHUYEN`) thì bước 2 không đụng gì → lệch L3 chỉ là sai số f32.

use crate::khep_lan::{khep_lan_co_huong, CauHinhKhep};
use crate::khung_dinh::khung_dinh;
use crate::kieu::{CapKhep, Hinh, Ke, KhungDinh, LoiHinh, Vec3};

/// Khe đích mặc định sau chuyển dáng (0,25 mm < tiêu chí 0,3 mm). Lớn hơn khe của L3 thật ở mặt gốc nên mặt
/// gốc không bị khép thêm (cặp có khe ≤ khe đích không đụng); cặp gốc khe 0,25–0,3 mm chỉ dời ≤ 0,04 mm.
pub const KHE_CHUYEN: f32 = 0.00025;

/// Một ràng buộc khép áp sau khi chuyển: cặp bờ + cấu hình khép (đã đặt tâm xoay của DÁNG MỚI nếu là mí).
#[derive(Clone, Debug, PartialEq)]
pub struct RangBuocKhep {
    pub cap: CapKhep,
    pub ch: CauHinhKhep,
}

impl RangBuocKhep {
    /// Mí: quay quanh tâm nhãn cầu `tam_nhan_cau` (dáng mới), khe `KHE_CHUYEN`, mí trên đi 0,8.
    pub fn mi(cap: CapKhep, tam_nhan_cau: Vec3) -> RangBuocKhep {
        RangBuocKhep { cap, ch: CauHinhKhep { khe: KHE_CHUYEN, tam_xoay: Some(tam_nhan_cau), ..CauHinhKhep::default() } }
    }
    /// Môi: tịnh tiến, hai môi đi như nhau, khe `KHE_CHUYEN`.
    pub fn moi(cap: CapKhep) -> RangBuocKhep {
        RangBuocKhep { cap, ch: CauHinhKhep { khe: KHE_CHUYEN, ty_le_tren: 0.5, ..CauHinhKhep::default() } }
    }
}

/// delta mới = khung_moi · (khung_goc⁻¹ · delta) cho từng đỉnh của hình (giữ chỉ số, đổi hướng delta).
/// Gọi khi đã chắc chỉ số < số khung (dùng `chuyen_dang_khep` nếu cần kiểm).
pub fn chuyen_dang(hinh: &Hinh, khung_goc: &[KhungDinh], khung_moi: &[KhungDinh]) -> Hinh {
    let delta = hinh
        .chi_so
        .iter()
        .zip(&hinh.delta)
        .map(|(&i, d)| khung_moi[i as usize].vao_the_gioi(khung_goc[i as usize].ra_khung(*d)))
        .collect();
    Hinh { ten: hinh.ten.clone(), chi_so: hinh.chi_so.clone(), delta }
}

/// Chuyển `hinh` (làm trên `goc`) sang dáng `moi` (cùng topology `tam`), rồi khép theo `khep` (rỗng = chỉ bước 1).
/// Khép VÔ ĐIỀU KIỆN: mọi cặp trong `khep` có khe > `KHE_CHUYEN` (sau khi áp hình) đều bị kéo về `KHE_CHUYEN`,
/// không xét hình có phải hình khép hay không. Vì vậy hình KHÔNG phải khép mắt/miệng (eyeLook*, eyeWide*,
/// jawOpen…) phải truyền `khep` rỗng, nếu không mí/môi sẽ bị khép sai.
/// Kết quả là hình thưa trên `moi`: chỉ số = chỉ số của `hinh` ∪ các đỉnh bị khép lan dời (vùng quanh bờ trong
/// bán kính lan), tăng dần — tức `chi_so` có thể dài hơn của `hinh`.
/// Lỗi: kích thước lệch, chỉ số ngoài phạm vi, toạ độ/delta không hữu hạn, và mọi lỗi của `khep_lan`
/// (dời bờ lớn so với bán kính lan không còn là lỗi — xem `KetQuaKhep::doi_vuot_lan`).
pub fn chuyen_dang_khep(hinh: &Hinh, goc: &[Vec3], moi: &[Vec3], tam: &[[u32; 3]], khep: &[RangBuocKhep]) -> Result<Hinh, LoiHinh> {
    let n = moi.len();
    kiem(hinh, goc, moi, tam)?;
    let ke = Ke::tu_tam(tam, n);
    let chuyen = chuyen_dang(hinh, &khung_dinh(goc, tam, &ke), &khung_dinh(moi, tam, &ke));
    if khep.is_empty() {
        return Ok(chuyen);
    }
    let mut dong = moi.to_vec();
    for (&i, d) in chuyen.chi_so.iter().zip(&chuyen.delta) {
        dong[i as usize] += *d;
    }
    for r in khep {
        let mut out = dong.clone();
        // Chiều "trên" lấy ở dáng mới chưa áp hình (`moi`): mắt nhỏ hơn gốc thì mí đã đè, phải kéo xuyên lại.
        khep_lan_co_huong(&dong, &ke, &r.cap, &r.ch, moi, &mut out)?;
        dong = out;
    }
    let mut co = vec![false; n];
    for &i in &hinh.chi_so {
        co[i as usize] = true;
    }
    let chi_so: Vec<u32> = (0..n).filter(|&i| co[i] || dong[i] != moi[i]).map(|i| i as u32).collect();
    let delta = chi_so.iter().map(|&i| dong[i as usize] - moi[i as usize]).collect();
    Ok(Hinh { ten: hinh.ten.clone(), chi_so, delta })
}

/// Kiểm kích thước, chỉ số và tính hữu hạn của đầu vào.
fn kiem(hinh: &Hinh, goc: &[Vec3], moi: &[Vec3], tam: &[[u32; 3]]) -> Result<(), LoiHinh> {
    let n = moi.len();
    if goc.len() != n {
        return Err(LoiHinh::KichThuoc { vat: "goc".into(), can: n, co: goc.len() });
    }
    if hinh.delta.len() != hinh.chi_so.len() {
        return Err(LoiHinh::KichThuoc { vat: "hinh.delta".into(), can: hinh.chi_so.len(), co: hinh.delta.len() });
    }
    let lon_hinh = hinh.chi_so.iter().max().map_or(0, |&v| v as usize + 1);
    let lon_tam = tam.iter().flatten().max().map_or(0, |&v| v as usize + 1);
    for (vat, can) in [("dinh (theo hinh.chi_so)", lon_hinh), ("dinh (theo tam)", lon_tam)] {
        if can > n {
            return Err(LoiHinh::KichThuoc { vat: vat.into(), can, co: n });
        }
    }
    for (vat, v) in [("hinh.delta", &hinh.delta[..]), ("goc", goc), ("moi", moi)] {
        if !v.iter().all(|p| p.is_finite()) {
            return Err(LoiHinh::KhongHuuHan(vat.into()));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "chuyen_dang_thu.rs"]
mod thu;
