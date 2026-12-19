//! Nền vùng lưỡi: tách lưỡi theo nhóm lưới `LoaiBe::Luoi` (đỉnh dùng chung với mảnh khác — chỗ lưỡi nối sàn
//! miệng/lợi — KHÔNG thuộc lưỡi, đứng yên), tam giác răng (`Rang`, `Loi`), trục lưỡi = chuỗi khớp rigify gốc →
//! đầu, tham số dọc trục u ∈ [0, 1] của từng đỉnh lưỡi, trọng số 5 đốt (hàm mũ tam giác quanh tâm đốt).

use crate::kieu::{LoiMat, VaoVung, Vec3};
use crate::luoi_kieu::{CHUOI_LUOI, MOC_KHOE, SO_DOT};
use xuong_kieu::kieu::{KhopDinh, LoaiBe};

/// Dữ liệu dựng vùng lưỡi.
pub struct NenLuoi {
    pub dinh: Vec<Vec3>,
    /// Đỉnh lưỡi (tăng dần).
    pub luoi: Vec<u32>,
    /// u của từng đỉnh lưỡi (song song `luoi`).
    pub u: Vec<f32>,
    /// Tam giác răng + lợi.
    pub tam_rang: Vec<[u32; 3]>,
    /// Trục lưỡi gốc → đầu.
    pub truc: Vec<Vec3>,
    /// Rộng miệng (m).
    pub rong: f32,
}

/// Tam giác thuộc các nhóm có loại trong `loai` (bỏ chỉ số vượt).
fn tam_loai(vao: &VaoVung, loai: &[LoaiBe]) -> Vec<[u32; 3]> {
    let nv = vao.luoi;
    let n = nv.dinh.len();
    nv.nhom
        .iter()
        .filter(|g| loai.contains(&g.loai))
        .flat_map(|g| g.tam.clone())
        .filter_map(|k| nv.tam.get(k as usize).copied())
        .filter(|t| t.iter().all(|&v| (v as usize) < n))
        .collect()
}

/// Vị trí khớp `ten` (kiểm chỉ số, hữu hạn).
pub fn vi_tri(vao: &VaoVung, ten: &str) -> Result<Vec3, LoiMat> {
    let k: &KhopDinh = vao.khop.tim(ten).ok_or_else(|| LoiMat::ThieuDuLieu(format!("khớp {ten}")))?;
    k.kiem(vao.luoi.dinh.len())?;
    let p = k.vi_tri(&vao.luoi.dinh);
    if p.is_finite() { Ok(p) } else { Err(LoiMat::Khac(format!("khớp {ten} không hữu hạn"))) }
}

/// Tham số u ∈ [0, 1] (độ dài cung chuẩn hoá) của hình chiếu gần nhất của `p` lên đường gấp khúc `truc`.
pub fn tham_so_u(p: Vec3, truc: &[Vec3]) -> f32 {
    let dai: Vec<f32> = truc.windows(2).map(|w| w[0].distance(w[1])).collect();
    let tong = dai.iter().sum::<f32>().max(1e-12);
    let (mut tot, mut u, mut da_di) = (f32::INFINITY, 0.0, 0.0);
    for (k, w) in truc.windows(2).enumerate() {
        let ab = w[1] - w[0];
        let t = ((p - w[0]).dot(ab) / ab.length_squared().max(1e-20)).clamp(0.0, 1.0);
        let d = p.distance(w[0] + ab * t);
        if d < tot {
            (tot, u) = (d, (da_di + t * dai[k]) / tong);
        }
        da_di += dai[k];
    }
    u
}

/// Trọng số đốt theo u: tam giác quanh tâm đốt c_k = (k + ½)/5; hai đầu bão hoà. Trả (đốt, w) ≤ 2 ô.
pub fn trong_so_dot(u: f32) -> [(usize, f32); 2] {
    let x = (u * SO_DOT as f32 - 0.5).clamp(0.0, (SO_DOT - 1) as f32);
    let k = (x.floor() as usize).min(SO_DOT - 2);
    let t = x - k as f32;
    [(k, 1.0 - t), (k + 1, t)]
}

impl NenLuoi {
    /// Dựng nền. Thiếu nhóm lưỡi/răng, khớp lưỡi/khoé, hay đỉnh lưỡi không hữu hạn → `Err`.
    pub fn moi(vao: &VaoVung) -> Result<NenLuoi, LoiMat> {
        let dinh = vao.luoi.dinh.clone();
        let tam_l = tam_loai(vao, &[LoaiBe::Luoi]);
        let tam_rang = tam_loai(vao, &[LoaiBe::Rang, LoaiBe::Loi]);
        if tam_l.is_empty() || tam_rang.is_empty() {
            return Err(LoiMat::ThieuDuLieu("nhóm lưới lưỡi/răng".into()));
        }
        let mut la = vec![0u8; dinh.len()];
        tam_l.iter().flatten().for_each(|&v| la[v as usize] = 1);
        let khac = tam_loai(vao, &[LoaiBe::Da, LoaiBe::Mat, LoaiBe::Rang, LoaiBe::Loi, LoaiBe::Toc, LoaiBe::Vai, LoaiBe::Khac]);
        khac.iter().flatten().for_each(|&v| la[v as usize] = 0);
        let luoi: Vec<u32> = (0..dinh.len() as u32).filter(|&i| la[i as usize] == 1).collect();
        if luoi.is_empty() || luoi.iter().any(|&i| !dinh[i as usize].is_finite()) {
            return Err(LoiMat::Khac("đỉnh lưỡi rỗng hoặc không hữu hạn".into()));
        }
        let truc = CHUOI_LUOI.iter().map(|t| vi_tri(vao, t)).collect::<Result<Vec<_>, _>>()?;
        let rong = vi_tri(vao, MOC_KHOE[0])?.distance(vi_tri(vao, MOC_KHOE[1])?);
        if rong < 1e-4 {
            return Err(LoiMat::Khac("rộng miệng ≈ 0".into()));
        }
        let u = luoi.iter().map(|&i| tham_so_u(dinh[i as usize], &truc)).collect();
        Ok(NenLuoi { dinh, luoi, u, tam_rang, truc, rong })
    }

    /// Đốt chính (trọng số lớn nhất) của từng đỉnh lưỡi.
    pub fn dot_chinh(&self) -> Vec<usize> {
        self.u.iter().map(|&u| trong_so_dot(u).iter().fold((0, -1.0), |a, &(k, w)| if w > a.1 { (k, w) } else { a }).0).collect()
    }

    /// Trọng tâm từng đốt theo đỉnh có đốt chính đó: (chỉ số đỉnh, trọng tâm). Đốt rỗng → `Err`.
    pub fn tam_dot(&self) -> Result<Vec<(Vec<u32>, Vec3)>, LoiMat> {
        let chinh = self.dot_chinh();
        (0..SO_DOT)
            .map(|k| {
                let v: Vec<u32> = self.luoi.iter().zip(&chinh).filter(|x| *x.1 == k).map(|x| *x.0).collect();
                if v.is_empty() {
                    return Err(LoiMat::ThieuDuLieu(format!("đốt lưỡi {k} không có đỉnh")));
                }
                let c = v.iter().map(|&i| self.dinh[i as usize]).sum::<Vec3>() / v.len() as f32;
                Ok((v, c))
            })
            .collect()
    }

    /// Đỉnh đầu lưỡi: u lớn nhất (hoà: z lớn hơn, rồi chỉ số nhỏ hơn).
    pub fn dau_luoi(&self) -> u32 {
        let k = (0..self.luoi.len())
            .max_by(|&a, &b| {
                let (pa, pb) = (self.dinh[self.luoi[a] as usize], self.dinh[self.luoi[b] as usize]);
                self.u[a].total_cmp(&self.u[b]).then(pa.z.total_cmp(&pb.z)).then(b.cmp(&a))
            })
            .unwrap_or(0);
        self.luoi[k]
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn u_va_trong_so() {
        let truc = [Vec3::ZERO, Vec3::Z, Vec3::Z * 2.0];
        assert!((tham_so_u(Vec3::new(0.3, 0.0, 1.5), &truc) - 0.75).abs() < 1e-6);
        assert_eq!(trong_so_dot(0.0), [(0, 1.0), (1, 0.0)]);
        assert_eq!(trong_so_dot(1.0), [(3, 0.0), (4, 1.0)]);
        let w = trong_so_dot(0.4);
        assert!((w[0].1 + w[1].1 - 1.0).abs() < 1e-6 && w[0].0 == 1 && (w[0].1 - 0.5).abs() < 1e-5);
    }
}
