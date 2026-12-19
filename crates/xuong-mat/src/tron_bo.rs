//! Bộ trộn toàn mặt tối ưu (MAT-7.1) — đường phát lại mỗi khung hình.
//!
//! Cùng phép tính với bản tham chiếu `tron::tron` (+ hình sửa thêm như `MatGhep`): mỗi đỉnh p của vùng dời
//! Σ k·(dau + r·(s ⊙ (p − dau)) + t − p) theo da CSR của vùng, cộng Σ kích × delta hình sửa. Khác ở cách làm:
//! - DỰNG một lần cho mỗi dáng (`BoTron::moi`): gộp da mọi vùng thành CỘT theo xương (xương → các mục
//!   (đỉnh, k, k·(p − dau))), bỏ mục k = 0; đầu xương, delta hình sửa tính sẵn ra hệ thế giới (hình sửa ghi theo
//!   khung đỉnh được đổi bằng khung của chính lưới nghỉ này — `HeSua::Khung`).
//! - MỖI KHUNG (`chay`): không cấp phát; xương ở tư thế đơn vị (vd xương gốc của vùng trường dời) bị bỏ qua cả cột;
//!   xương động: M = R·S − I một lần, mỗi mục chỉ còn `out[v] += M·kq + k·t`; hình sửa trải phẳng một mảng.
//!
//! Núm DẪN XUẤT (`tron_doi`, mặc định BẬT mouthClose = Close/jawOpen theo ARKit): w đổi biến trên stack ở đầu `chay`,
//! rồi trộn như cũ — mọi nơi dùng `BoTron` tự nhận; `dat_doi_bien(&[])` về đúng phép trộn cũ.
//!
//! Quy ước delta: `RaVung::sua` của các vùng là HỆ THẾ GIỚI trên chính lưới nghỉ đã dựng vùng (vùng dựng lại cho
//! từng dáng nên khung đỉnh không cần); hình sửa lưu theo khung đỉnh (MAT-6.2) thêm qua `them_sua(…, Khung)`.

#[cfg(test)]
use crate::kieu::HinhSua;
use crate::kieu::{LoiMat, RaVung, TrongNut, VungMat};
use crate::tron_doi::{ap_doi_bien, doi_bien_mac_dinh, DoiBien};
use std::ops::Range;
use xuong_kieu::kieu::{Mat3, Trs, Vec3};

mod cot;
mod sua;
use cot::{dung_cot, MucDa};

/// Hệ của `delta_khung` trong các hình sửa đưa vào `them_sua`.
pub enum HeSua<'a> {
    /// Delta hệ thế giới (quy ước của vùng và của hình sửa phối hợp MAT-6.3).
    TheGioi,
    /// Delta trong khung đỉnh: hàm (đỉnh, toạ độ khung) → delta thế giới, dùng khung của lưới nghỉ `nen`.
    Khung(&'a dyn Fn(u32, [f32; 3]) -> Vec3),
}


/// Hình sửa đã trải phẳng: khoảng trong `kich` và trong `sua_dinh`/`sua_delta`.
#[derive(Clone, Debug)]
struct SuaPhang {
    kich: Range<usize>,
    dinh: Range<usize>,
}

/// Bộ trộn đã dựng cho một bộ vùng trên một lưới nghỉ.
pub struct BoTron<'a> {
    vung: &'a [&'a dyn VungMat],
    ra: &'a [RaVung],
    nen: Vec<Vec3>,
    /// Tư thế mọi xương (nối các vùng), `dau_vung[k]..dau_vung[k + 1]` là của vùng k.
    tu_the: Vec<Trs>,
    dau_vung: Vec<usize>,
    /// Cột xương g = `muc[cot[g]..cot[g + 1]]`.
    cot: Vec<usize>,
    muc: Vec<MucDa>,
    /// (chỉ số núm, mốc > 0) của mọi hình sửa.
    kich: Vec<(usize, f32)>,
    sua: Vec<SuaPhang>,
    sua_dinh: Vec<u32>,
    sua_delta: Vec<Vec3>,
    so_sua_vung: usize,
    /// Núm dẫn xuất áp lên w trước khi trộn (`tron_doi`; mặc định `doi_bien_mac_dinh`).
    doi: Vec<DoiBien>,
}

impl<'a> BoTron<'a> {
    /// Dựng bộ trộn: `ra[k]` là kết quả `vung[k].dung` trên lưới nghỉ `nen`. Lỗi: số vùng lệch, chỉ số xương/đỉnh
    /// vượt, khớp đầu xương hỏng, hình sửa lệch độ dài.
    pub fn moi(vung: &'a [&'a dyn VungMat], ra: &'a [RaVung], nen: &[Vec3]) -> Result<BoTron<'a>, LoiMat> {
        if vung.len() != ra.len() {
            return Err(LoiMat::KichThuoc { vat: "ra (kết quả dựng vùng)".into(), can: vung.len(), co: ra.len() });
        }
        let n = nen.len();
        let mut dau_vung = vec![0usize];
        let mut dau = Vec::new();
        for r in ra {
            for x in &r.xuong {
                x.dau.kiem(n)?;
                dau.push(x.dau.vi_tri(nen));
            }
            dau_vung.push(dau.len());
        }
        let (cot, muc) = dung_cot(ra, &dau_vung, &dau, nen)?;
        let mut bo = BoTron {
            vung,
            ra,
            nen: nen.to_vec(),
            tu_the: vec![Trs::DON_VI; dau.len()],
            dau_vung,
            cot,
            muc,
            kich: Vec::new(),
            sua: Vec::new(),
            sua_dinh: Vec::new(),
            sua_delta: Vec::new(),
            so_sua_vung: 0,
            doi: doi_bien_mac_dinh().to_vec(),
        };
        for r in ra {
            bo.them_sua(&r.sua, HeSua::TheGioi)?;
        }
        bo.so_sua_vung = bo.sua.len();
        Ok(bo)
    }


    /// Đặt bảng núm dẫn xuất (`&[]`: tắt, về đúng phép trộn cũ theo w thô).
    pub fn dat_doi_bien(&mut self, bang: &[DoiBien]) {
        self.doi = bang.to_vec();
    }

    /// Bảng núm dẫn xuất đang dùng.
    pub fn doi_bien(&self) -> &[DoiBien] {
        &self.doi
    }

    /// Một khung: `out` = lưới ở trọng số `w` (sau đổi biến `doi_bien`). Không cấp phát (trừ cấp phát bên trong
    /// `VungMat::lai` của vùng).
    pub fn chay(&mut self, w: &TrongNut, out: &mut [Vec3]) -> Result<(), LoiMat> {
        if out.len() != self.nen.len() {
            return Err(LoiMat::KichThuoc { vat: "out".into(), can: self.nen.len(), co: out.len() });
        }
        let w = &ap_doi_bien(&self.doi, w);
        out.copy_from_slice(&self.nen);
        for (k, (v, r)) in self.vung.iter().zip(self.ra).enumerate() {
            let tt = &mut self.tu_the[self.dau_vung[k]..self.dau_vung[k + 1]];
            tt.fill(Trs::DON_VI);
            v.lai(r, w, tt);
        }
        for (g, t) in self.tu_the.iter().enumerate() {
            let m = Mat3::from_quat(t.r) * Mat3::from_diagonal(t.s) - Mat3::IDENTITY;
            if t.t == Vec3::ZERO && m == Mat3::ZERO {
                continue;
            }
            for e in &self.muc[self.cot[g]..self.cot[g + 1]] {
                out[e.dinh as usize] += m * e.kq + t.t * e.k;
            }
        }
        for s in &self.sua {
            let k: f32 = self.kich[s.kich.clone()].iter().map(|&(i, m)| (w[i] / m).clamp(0.0, 1.0)).product();
            if k > 0.0 {
                for j in s.dinh.clone() {
                    out[self.sua_dinh[j] as usize] += self.sua_delta[j] * k;
                }
            }
        }
        Ok(())
    }

    /// Tư thế (TRS lệch hệ thế giới quanh đầu xương) các xương vùng `k` sau lần `chay` gần nhất.
    pub fn tu_the(&self, k: usize) -> &[Trs] {
        self.dau_vung.get(k + 1).map_or(&[], |&b| &self.tu_the[self.dau_vung[k]..b])
    }

    /// Các vùng và kết quả dựng đã đưa vào `moi` (để nướng MAT-7.2 đọc xương/da).
    pub fn nguon(&self) -> (&'a [&'a dyn VungMat], &'a [RaVung]) {
        (self.vung, self.ra)
    }

    /// Lưới nghỉ đã dựng bộ trộn.
    pub fn nen(&self) -> &[Vec3] {
        &self.nen
    }

    /// (số đỉnh, số xương, số mục da, số hình sửa, số delta hình sửa).
    pub fn co(&self) -> (usize, usize, usize, usize, usize) {
        (self.nen.len(), self.tu_the.len(), self.muc.len(), self.sua.len(), self.sua_delta.len())
    }
}

#[cfg(test)]
#[path = "tron_bo_thu.rs"]
mod thu;
