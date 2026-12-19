//! Đế chân lúc nghỉ: mũi bàn chân và các điểm tì (gót, đế, đầu ngón) trên sàn — dùng chung cho IK và đo.
//! Port `mui_nghi`, `diem_de` của `bo_xuong/_dong_chan.py` (md5 7b29da87…). Sàn: y = `huong::SAN` (Python z = SAN);
//! "khoảng ngang" = bỏ thành phần y (Python bỏ z).

use crate::huong::{don_vi, SAN, TRUOC};
use crate::kieu::{Ben, BoDiemDe, BoKhung, DiemDe, LoiDong, TenVrm, M4, V3};
use crate::tra_xuong::theo_ben;

/// Gót ở sau cổ chân = tỉ lệ này × khoảng ngang cổ chân→mũi.
pub const TI_LE_GOT: f64 = 0.30;
/// Đầu ngón ở trước mũi ít nhất = tỉ lệ này × khoảng ngang cổ chân→mũi.
pub const TI_LE_NGON: f64 = 0.80;

/// Bỏ thành phần thẳng đứng.
fn ngang(v: V3) -> V3 {
    V3::new(v.x, 0.0, v.z)
}

/// Đặt điểm xuống sàn (y = SAN).
fn xuong_san(v: V3) -> V3 {
    V3::new(v.x, SAN, v.z)
}

fn bat(tra: &impl Fn(TenVrm) -> Option<usize>, ben: Ben, t: TenVrm) -> Result<usize, LoiDong> {
    let t = theo_ben(ben, t);
    tra(t).ok_or_else(|| LoiDong::ThieuXuong(vec![t]))
}

/// Thuần f64: mũi bàn chân lúc nghỉ — đầu Toes nếu có, không thì đuôi Foot (đầu + cột Y · dai). `nghi`, `dai`:
/// ma trận nghỉ và độ dài mọi xương; `tra` = tra xương theo tên VRM. Thiếu cả Toes lẫn Foot → `ThieuXuong`.
pub fn mui_nghi_thuan(nghi: &[M4], dai: &[f64], tra: impl Fn(TenVrm) -> Option<usize>, ben: Ben) -> Result<V3, LoiDong> {
    if let Some(i_t) = tra(theo_ben(ben, TenVrm::LeftToes)) {
        return Ok(nghi[i_t].w_axis.truncate());
    }
    let i_f = bat(&tra, ben, TenVrm::LeftFoot)?;
    Ok(nghi[i_f].w_axis.truncate() + nghi[i_f].y_axis.truncate() * dai[i_f])
}

/// Thuần f64: điểm tì của đế bàn chân lúc nghỉ (trên sàn). "got": sau cổ chân `TI_LE_GOT` × khoảng ngang cổ
/// chân→mũi (xương Foot); "de": ngay dưới mũi (Toes nếu có, không thì Foot); "dau_ngon" (chỉ khi có Toes): trước
/// mũi max(dai_Toes·|dọc ngang|, `TI_LE_NGON` × khoảng ngang) theo hướng ngang của Toes. Thiếu Foot → `ThieuXuong`.
pub fn diem_de_thuan(nghi: &[M4], dai: &[f64], tra: impl Fn(TenVrm) -> Option<usize>, ben: Ben) -> Result<BoDiemDe, LoiDong> {
    let i_f = bat(&tra, ben, TenVrm::LeftFoot)?;
    let i_t = tra(theo_ben(ben, TenVrm::LeftToes));
    let co0 = nghi[i_f].w_axis.truncate();
    let mui0 = mui_nghi_thuan(nghi, dai, &tra, ben)?;
    let ng = ngang(mui0 - co0);
    let got = DiemDe { xuong: i_f, vi_tri: xuong_san(co0 - TI_LE_GOT * ng) };
    let de = DiemDe { xuong: i_t.unwrap_or(i_f), vi_tri: xuong_san(mui0) };
    let dau_ngon = i_t.map(|i_t| {
        let doc = ngang(nghi[i_t].y_axis.truncate());
        let d = (dai[i_t] * doc.length()).max(TI_LE_NGON * ng.length());
        let h = don_vi(doc, Some(don_vi(ng, Some(TRUOC))));
        DiemDe { xuong: i_t, vi_tri: xuong_san(mui0 + d * h) }
    });
    Ok(BoDiemDe { got, de, dau_ngon })
}

/// Ma trận nghỉ f64 + độ dài của `k` (đổi ở biên, không trực chuẩn hoá — như `khung.nghi` Python).
fn nghi_dai(k: &BoKhung) -> (Vec<M4>, Vec<f64>) {
    k.xuong.iter().map(|x| (x.nghi.as_dmat4(), x.dai as f64)).unzip()
}

/// Mũi bàn chân lúc nghỉ: đầu Toes nếu có, không thì đuôi Foot. Thiếu Foot (và Toes) → `ThieuXuong`.
pub fn mui_nghi(k: &BoKhung, ben: Ben) -> Result<V3, LoiDong> {
    let (nghi, dai) = nghi_dai(k);
    mui_nghi_thuan(&nghi, &dai, |t| k.vrm_xuong(t), ben)
}

/// Điểm tì của đế bàn chân bên `ben` lúc nghỉ (nằm trên sàn). Thiếu Foot → `ThieuXuong`.
pub fn diem_de(k: &BoKhung, ben: Ben) -> Result<BoDiemDe, LoiDong> {
    let (nghi, dai) = nghi_dai(k);
    diem_de_thuan(&nghi, &dai, |t| k.vrm_xuong(t), ben)
}
