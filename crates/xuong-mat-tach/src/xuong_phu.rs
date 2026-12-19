//! Xương riêng của lưới tách (MAT-3.3), mọi khớp là tổ hợp đỉnh (đi theo dáng):
//! - `mat.L/R` (treo dưới head): đầu = tâm cầu mắt (khớp cầu có cắt ngoại lai trên mảnh cầu mắt, viết thành tổ
//!   hợp affine của đỉnh cầu), đuôi = điểm trên mặt cầu theo hướng tâm → trọng tâm mống mắt cùng bên. Bên theo dấu
//!   x của tâm (+x = trái nhân vật); cầu = mảnh Mat nhiều đỉnh nhất mỗi bên, còn lại là mống (như `tach_mat`).
//! - `rang_tren` (dưới head), `rang_duoi` (dưới hàm): đầu = trọng tâm mảnh, đuôi = trọng tâm nửa trước (z lớn hơn).
//! - `luoi.0–4`: `luoi.0` dưới hàm, `luoi.k` dưới `luoi.{k-1}` (xem `xuong_luoi`).
//!
//! Da: đỉnh mảnh mắt/răng → 1 xương trọng số 1; lưỡi → trộn hai đốt kề. Đỉnh khác: hàng rỗng.

use crate::cau::{khop_cau, to_hop_affine};
use crate::kieu::{ChaNgoai, KetQuaTach, KhopDinh, LoaiBe, LoiMat, Manh, Vec3, XuongMat, XuongPhu, KHONG_CHA};
use crate::tach_dinh::{O_MANH, RANG_TREN};
use crate::xuong_luoi::chuoi_luoi;

fn trong_tam(cs: &[u32]) -> KhopDinh {
    let n = cs.len().max(1) as f32;
    KhopDinh { chi_so: cs.to_vec(), trong_so: vec![1.0 / n; cs.len()], lech: Vec3::ZERO }
}

/// Xương dựng dần + da tạm theo đỉnh (đỉnh gốc → [(xương, w)]).
struct Dung<'a> {
    dinh: &'a [Vec3],
    ra: XuongPhu,
    da: Vec<(u32, Vec<(usize, f32)>)>,
}

impl Dung<'_> {
    fn them(&mut self, ten: String, cha: Result<usize, ChaNgoai>, dau: KhopDinh, duoi: KhopDinh) -> usize {
        let (cha, ngoai) = match cha {
            Ok(c) => (c as u16, None),
            Err(n) => (KHONG_CHA, Some(n)),
        };
        self.ra.xuong.push(XuongMat { ten, cha, dau, duoi });
        self.ra.cha_ngoai.push(ngoai);
        self.ra.xuong.len() - 1
    }
    fn mot_xuong(&mut self, cs: &[u32], x: usize) {
        self.da.extend(cs.iter().map(|&i| (i, vec![(x, 1.0)])));
    }
    fn mat(&mut self, cau: &Manh, mong: Option<&Manh>) -> Result<(), LoiMat> {
        let (tam, r, _) = khop_cau(self.dinh, &cau.dinh_goc)?;
        let huong = mong.map(|m| trong_tam(&m.dinh_goc).vi_tri(self.dinh) - tam).unwrap_or(Vec3::Z);
        let huong = huong.try_normalize().unwrap_or(Vec3::Z);
        let ten = if tam.x >= 0.0 { "mat.L" } else { "mat.R" };
        let (dau, duoi) = (to_hop_affine(self.dinh, &cau.dinh_goc, tam), to_hop_affine(self.dinh, &cau.dinh_goc, tam + huong * r));
        let x = self.them(ten.into(), Err(ChaNgoai::Head), dau, duoi);
        self.mot_xuong(&cau.dinh_goc, x);
        if let Some(m) = mong {
            self.mot_xuong(&m.dinh_goc, x);
        }
        Ok(())
    }
    fn rang(&mut self, m: &Manh) {
        let tren = m.ten == O_MANH[RANG_TREN as usize].0;
        let dau = trong_tam(&m.dinh_goc);
        let z = dau.vi_tri(self.dinh).z;
        let truoc: Vec<u32> = m.dinh_goc.iter().copied().filter(|&i| self.dinh[i as usize].z > z).collect();
        let duoi = if truoc.is_empty() { KhopDinh { lech: Vec3::Z * 0.01, ..dau.clone() } } else { trong_tam(&truoc) };
        let (ten, cha) = if tren { ("rang_tren", ChaNgoai::Head) } else { ("rang_duoi", ChaNgoai::Ham) };
        let x = self.them(ten.into(), Err(cha), dau, duoi);
        self.mot_xuong(&m.dinh_goc, x);
    }
    fn luoi(&mut self, m: &Manh) {
        let Some(c) = chuoi_luoi(self.dinh, &m.dinh_goc) else { return };
        let mut truoc: Result<usize, ChaNgoai> = Err(ChaNgoai::Ham);
        let mut so = Vec::with_capacity(c.khop.len());
        for k in 0..c.khop.len() - 1 {
            let x = self.them(format!("luoi.{k}"), truoc, c.khop[k].clone(), c.khop[k + 1].clone());
            so.push(x);
            truoc = Ok(x);
        }
        self.da.extend(c.da.into_iter().map(|(i, h)| (i, h.into_iter().map(|(k, w)| (so[k], w)).collect())));
    }
}

/// Dựng xương riêng + da cho các mảnh Mat / Rang / Luoi của `kq` trên lưới `dinh` (cùng topology lưới gốc).
pub fn dung_xuong_phu(kq: &KetQuaTach, dinh: &[Vec3]) -> Result<XuongPhu, LoiMat> {
    if dinh.len() != kq.so_dinh_goc {
        return Err(LoiMat::KichThuoc { vat: "đỉnh (= số đỉnh gốc của kết quả tách)".into(), can: kq.so_dinh_goc, co: dinh.len() });
    }
    let mut b = Dung { dinh, ra: XuongPhu::default(), da: Vec::new() };
    let tx = |m: &Manh| trong_tam(&m.dinh_goc).vi_tri(dinh).x;
    for trai in [true, false] {
        let mut ben: Vec<&Manh> = kq.manh.iter().filter(|m| m.loai == LoaiBe::Mat && !m.dinh_goc.is_empty() && (tx(m) >= 0.0) == trai).collect();
        ben.sort_by_key(|m| std::cmp::Reverse(m.dinh_goc.len()));
        if let Some((cau, mong)) = ben.split_first() {
            b.mat(cau, mong.first().copied())?;
        }
    }
    kq.manh.iter().filter(|m| m.loai == LoaiBe::Rang && !m.dinh_goc.is_empty()).for_each(|m| b.rang(m));
    kq.manh.iter().filter(|m| m.loai == LoaiBe::Luoi).for_each(|m| b.luoi(m));
    let mut hang: Vec<Vec<(usize, f32)>> = vec![Vec::new(); dinh.len()];
    for (i, h) in b.da {
        hang[i as usize] = h;
    }
    let da = &mut b.ra.da;
    da.con_tro.push(0);
    for h in hang {
        for (x, w) in h {
            da.xuong.push(x as u32);
            da.trong_so.push(w);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    Ok(b.ra)
}

/// Bản rút gọn (giữ từ khung MAT-3.1): chỉ danh sách xương; lỗi → rỗng. Cần lỗi + da: dùng `dung_xuong_phu`.
pub fn xuong_phu(kq: &KetQuaTach, dinh: &[Vec3]) -> Vec<XuongMat> {
    dung_xuong_phu(kq, dinh).map(|x| x.xuong).unwrap_or_default()
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::{dau_gia, TAM_MAT_L, TAM_MAT_R};
    use crate::tach::tach;

    #[test]
    fn mat_dung_tam_cau() {
        let g = dau_gia();
        let x = xuong_phu(&tach(&g.nv, &g.nhom).unwrap(), &g.nv.dinh);
        assert_eq!(x.len(), 2);
        let l = x.iter().find(|b| b.ten == "mat.L").unwrap();
        let r = x.iter().find(|b| b.ten == "mat.R").unwrap();
        assert!(l.dau.vi_tri(&g.nv.dinh).distance(TAM_MAT_L) < 5e-4);
        assert!(r.dau.vi_tri(&g.nv.dinh).distance(TAM_MAT_R) < 5e-4);
    }
}
