//! Kiểm tính nhất quán của `NcmNhanVat` vừa đọc (file con của `doc_ncm`, gắn bằng `#[path]`): độ dài các bảng,
//! con trỏ CSR (M+1, bắt đầu 0, không giảm, cuối = nnz), chỉ số trong miền, `kieu_mac_dinh` < số kiểu.
//! Npz hỏng bị chặn ở đây (trả `LoiNguon`) thay vì làm panic ở nơi dùng (MayHinh, doc_mat…).

use crate::kieu::{BoXuongNguon, LoiNguon, NcmNhanVat};

struct Kiem<'a> {
    tep: &'a str,
}

impl Kiem<'_> {
    fn dai(&self, vat: &str, can: usize, co: usize) -> Result<(), LoiNguon> {
        if can == co {
            Ok(())
        } else {
            Err(LoiNguon::SaiCo { vat: format!("{}: {vat}", self.tep), can, co })
        }
    }

    /// Con trỏ CSR: `so_hang + 1` phần tử, [0] = 0, không giảm, cuối = `nnz`.
    fn csr(&self, vat: &str, ct: &[usize], so_hang: usize, nnz: usize) -> Result<(), LoiNguon> {
        self.dai(&format!("{vat} (số hàng + 1)"), so_hang + 1, ct.len())?;
        if ct[0] != 0 {
            return Err(LoiNguon::KhongHoTro(format!("{}: {vat}[0] = {}, cần 0", self.tep, ct[0])));
        }
        if let Some(i) = ct.windows(2).position(|c| c[1] < c[0]) {
            return Err(LoiNguon::KhongHoTro(format!("{}: {vat} giảm ở hàng {i}", self.tep)));
        }
        self.dai(&format!("{vat} (phần tử cuối = nnz)"), nnz, ct[so_hang])
    }

    /// Mọi chỉ số trong [lo, hi).
    fn mien<T: Copy + Into<i64>>(&self, vat: &str, v: &[T], lo: i64, hi: usize) -> Result<(), LoiNguon> {
        let hi = hi as i64;
        match v.iter().position(|&x| !(lo..hi).contains(&x.into())) {
            None => Ok(()),
            Some(i) => Err(LoiNguon::KhongHoTro(format!(
                "{}: {vat}[{i}] = {} ngoài [{lo}, {hi})",
                self.tep,
                v[i].into()
            ))),
        }
    }
}

/// Kiểm toàn bộ nhân vật; `tep` để báo lỗi.
pub(super) fn kiem(nv: &NcmNhanVat, tep: &str) -> Result<(), LoiNguon> {
    let k = Kiem { tep };
    let (n, m, l) = (nv.kho.n_dinh, nv.kho.ten.len(), nv.kieu_ten.len());
    let kho = &nv.kho;
    k.csr("kho.con_tro", &kho.con_tro, m, kho.chi_so.len())?;
    k.dai("kho.delta", kho.chi_so.len(), kho.delta.len())?;
    k.mien("kho.chi_so", &kho.chi_so, 0, n)?;
    k.mien("tam", nv.tam.as_flattened(), 0, n)?;
    k.dai("nen (số kiểu)", l, nv.nen.len())?;
    k.dai("bat (số kiểu)", l, nv.bat.len())?;
    if let Some((i, h)) = nv.bat.iter().enumerate().find(|(_, h)| h.len() != m) {
        k.dai(&format!("bat[{i}] (số morph)"), m, h.len())?;
    }
    if nv.kieu_mac_dinh >= l {
        let s = format!("{tep}: kieu_mac_dinh = {} ngoài [0, {l})", nv.kieu_mac_dinh);
        return Err(LoiNguon::KhongHoTro(s));
    }
    let t = &nv.thanh;
    let so_thanh = t.ten.len();
    for (vat, co) in [("thanh.nho_nhat", t.nho_nhat.len()), ("thanh.lon_nhat", t.lon_nhat.len())] {
        k.dai(vat, so_thanh, co)?;
    }
    k.dai("thanh.mac_dinh", so_thanh, t.mac_dinh.len())?;
    k.dai("thanh.nguon", so_thanh, t.nguon.len())?;
    k.dai("thanh.loai (số morph)", m, t.loai.len())?;
    k.mien("thanh.loai", &t.loai, -1, 4)?;
    k.csr("thanh.tr_con_tro", &t.tr_con_tro, m, t.tr_thanh.len())?;
    k.dai("thanh.tr_dau", t.tr_thanh.len(), t.tr_dau.len())?;
    k.mien("thanh.tr_thanh", &t.tr_thanh, 0, so_thanh)?;
    let me = &nv.meta;
    k.csr("meta.con_tro", &me.con_tro, me.ten.len(), me.thanh.len())?;
    k.dai("meta.c0", me.thanh.len(), me.c0.len())?;
    k.dai("meta.c1", me.thanh.len(), me.c1.len())?;
    k.mien("meta.thanh", &me.thanh, 0, so_thanh)?;
    match &nv.xuong {
        Some(x) => kiem_xuong(&k, x, n),
        None => Ok(()),
    }
}

fn kiem_xuong(k: &Kiem, x: &BoXuongNguon, n: usize) -> Result<(), LoiNguon> {
    let (b, j) = (x.ten.len(), x.khop_ten.len());
    k.dai("xuong.cha", b, x.cha.len())?;
    k.dai("xuong.khop_dau", b, x.khop_dau.len())?;
    k.dai("xuong.khop_duoi", b, x.khop_duoi.len())?;
    k.mien("xuong.cha", &x.cha, -1, b)?;
    k.mien("xuong.khop_dau", &x.khop_dau, -1, j)?;
    k.mien("xuong.khop_duoi", &x.khop_duoi, -1, j)?;
    k.csr("xuong.k_con_tro", &x.k_con_tro, j, x.k_chi_so.len())?;
    k.dai("xuong.k_trong_so", x.k_chi_so.len(), x.k_trong_so.len())?;
    k.dai("xuong.k_lech (số khớp)", j, x.k_lech.len())?;
    k.mien("xuong.k_chi_so", &x.k_chi_so, 0, n)?;
    k.csr("xuong.d_con_tro", &x.d_con_tro, n, x.d_xuong.len())?;
    k.dai("xuong.d_trong_so", x.d_xuong.len(), x.d_trong_so.len())?;
    k.mien("xuong.d_xuong", &x.d_xuong, 0, b)
}

#[cfg(test)]
#[path = "doc_ncm_kiem_thu.rs"]
mod thu;
