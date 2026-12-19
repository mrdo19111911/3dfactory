//! Nền dùng chung cho các vùng dựng bằng TRƯỜNG DỜI trên da (mày MAT-5.1, mũi MAT-5.4, má MAT-5.5):
//! lưới da (tam giác `LoaiBe::Da`, pháp tuyến đỉnh), cặp đỉnh gương, mốc từ khớp rigify, và đóng gói
//! kết quả thành `RaVung` (xương gốc + xương theo dõi, da 100 % xương gốc, mỗi núm một hình sửa).
//! Ghi chú gộp sau: `tam_da` trùng ý `moi::tam_da`, `hinh_sua` trùng `moi::hinh_sua` (vùng môi đang sửa song song).

use crate::kieu::{BangLai, LoiMat, NutArkit, RaVung, Trs, VaoVung, Vec3, XuongMat};
use xuong_kieu::kieu::LoaiBe;
use xuong_mat::doi_xung::cap_guong;
use xuong_mat::kieu::{Da, HinhKhung, HinhSua, KhopDinh, KhopRigify, KHONG_CHA};
use xuong_mat_hinh::khung_dinh::phap_tuyen;

/// Dung sai ghép đỉnh gương (m): bằng chuẩn MAT-1.4 (cặp lệch < 0,5 mm).
pub const DUNG_SAI_GUONG: f32 = 5e-4;

/// Lưới da của một lần dựng vùng (dựng một lần, dùng cho mọi núm của vùng).
pub struct NenVung {
    pub dinh: Vec<Vec3>,
    /// Tam giác da hợp lệ (chỉ số trong phạm vi).
    pub tam: Vec<[u32; 3]>,
    /// Đỉnh thuộc ít nhất một tam giác da.
    pub la_da: Vec<bool>,
    /// Pháp tuyến đỉnh (theo tam giác da).
    pub phap: Vec<Vec3>,
    /// Cặp gương của từng đỉnh (None = không có đỉnh gương trong `DUNG_SAI_GUONG`).
    pub cap: Vec<Option<u32>>,
}

/// Tam giác da của nhân vật (nhóm `LoaiBe::Da`; không có nhóm → mọi tam giác), bỏ tam giác chỉ số vượt.
pub fn tam_da(vao: &VaoVung) -> Vec<[u32; 3]> {
    let nv = vao.luoi;
    let n = nv.dinh.len();
    let hop_le = |t: &[u32; 3]| t.iter().all(|&v| (v as usize) < n);
    if nv.nhom.is_empty() {
        return nv.tam.iter().copied().filter(hop_le).collect();
    }
    nv.nhom
        .iter()
        .filter(|g| g.loai == LoaiBe::Da)
        .flat_map(|g| g.tam.clone())
        .filter_map(|k| nv.tam.get(k as usize).copied())
        .filter(hop_le)
        .collect()
}

impl NenVung {
    /// Dựng nền từ đầu vào vùng. Lưới rỗng, không có tam giác da, hay có đỉnh da không hữu hạn → `Err`.
    pub fn moi(vao: &VaoVung) -> Result<NenVung, LoiMat> {
        let dinh = vao.luoi.dinh.clone();
        if dinh.is_empty() {
            return Err(LoiMat::ThieuDuLieu("lưới rỗng".into()));
        }
        let tam = tam_da(vao);
        if tam.is_empty() {
            return Err(LoiMat::ThieuDuLieu("không có tam giác da".into()));
        }
        let mut la_da = vec![false; dinh.len()];
        tam.iter().flatten().for_each(|&v| la_da[v as usize] = true);
        if (0..dinh.len()).any(|i| la_da[i] && !dinh[i].is_finite()) {
            return Err(LoiMat::Khac("đỉnh da không hữu hạn".into()));
        }
        let phap = phap_tuyen(&dinh, &tam);
        let cap = cap_guong(&dinh, DUNG_SAI_GUONG);
        Ok(NenVung { dinh, tam, la_da, phap, cap })
    }

    /// Đỉnh da gần vị trí khớp đầu tiên tìm thấy trong `ten` (thử lần lượt các tên thay thế).
    pub fn moc(&self, khop: &KhopRigify, ten: &[&str]) -> Result<u32, LoiMat> {
        let k = ten.iter().find_map(|t| khop.tim(t)).ok_or_else(|| LoiMat::ThieuDuLieu(format!("khớp {}", ten.join(" | "))))?;
        k.kiem(self.dinh.len())?;
        let p = k.vi_tri(&self.dinh);
        if !p.is_finite() {
            return Err(LoiMat::Khac(format!("khớp {} không hữu hạn", ten[0])));
        }
        (0..self.dinh.len())
            .filter(|&i| self.la_da[i])
            .min_by(|&a, &b| self.dinh[a].distance_squared(p).total_cmp(&self.dinh[b].distance_squared(p)))
            .map(|i| i as u32)
            .ok_or_else(|| LoiMat::ThieuDuLieu("da rỗng".into()))
    }

    /// Mốc một bên: `mau` là các tên khớp thay thế có chỗ `{B}` = "L" hoặc "R".
    pub fn moc_ben(&self, khop: &KhopRigify, mau: &[&str], ben: &str) -> Result<u32, LoiMat> {
        let ten: Vec<String> = mau.iter().map(|m| m.replace("{B}", ben)).collect();
        self.moc(khop, &ten.iter().map(String::as_str).collect::<Vec<_>>())
    }

    /// Mốc hai bên [L, R].
    pub fn moc_hai_ben(&self, khop: &KhopRigify, mau: &[&str]) -> Result<[u32; 2], LoiMat> {
        Ok([self.moc_ben(khop, mau, "L")?, self.moc_ben(khop, mau, "R")?])
    }

    /// Vị trí các đỉnh.
    pub fn vi_tri(&self, v: &[u32]) -> Vec<Vec3> {
        v.iter().map(|&i| self.dinh[i as usize]).collect()
    }

    /// Chuỗi mốc một bên (mỗi phần tử một tên khớp có `{B}`), theo thứ tự.
    pub fn chuoi_ben(&self, khop: &KhopRigify, mau: &[&str], ben: &str) -> Result<Vec<u32>, LoiMat> {
        mau.iter().map(|m| self.moc_ben(khop, &[m], ben)).collect()
    }
}

/// Delta thưa (bỏ đỉnh dời < 1e-9 m) thành hình sửa kích bằng `nut` (tuyến tính theo w).
pub fn hinh_sua(ten: String, nut: NutArkit, d: &[Vec3]) -> HinhSua {
    let mut hinh = HinhKhung::default();
    for (i, v) in d.iter().enumerate().filter(|(_, v)| v.length_squared() > 1e-18) {
        hinh.chi_so.push(i as u32);
        hinh.delta_khung.push(v.to_array());
    }
    HinhSua { ten, kich: vec![(nut, 1.0)], hinh }
}

/// Đóng gói một vùng: xương `<tt>.goc` (giữ mọi đỉnh, không dời) + xương theo dõi đặt tại các đỉnh `theo`
/// (bảng lái = dời của đỉnh đó theo núm, để vật gắn theo), mỗi núm một hình sửa `<tt>.<tên núm>`.
/// Quyết định tạm giống vùng môi (chờ MAT-6.1/6.2 khớp xương theo hình): lưới chỉ đổi qua hình sửa.
pub fn ra_vung(tt: &str, dinh: &[Vec3], theo: &[(String, u32)], truong: &[(NutArkit, Vec<Vec3>)]) -> RaVung {
    let tam = theo.iter().map(|t| dinh[t.1 as usize]).sum::<Vec3>() / theo.len().max(1) as f32;
    let mut xuong = vec![XuongMat { ten: format!("{tt}.goc"), cha: KHONG_CHA, dau: KhopDinh::co_dinh(tam), duoi: KhopDinh::co_dinh(tam + Vec3::Y * 0.01) }];
    for (ten, i) in theo {
        let dau = KhopDinh { chi_so: vec![*i], trong_so: vec![1.0], lech: Vec3::ZERO };
        let duoi = KhopDinh { lech: Vec3::Z * 0.005, ..dau.clone() };
        xuong.push(XuongMat { ten: ten.clone(), cha: 0, dau, duoi });
    }
    let mut bang = BangLai::default();
    let mut sua = Vec::new();
    for (n, d) in truong {
        for (b, (_, i)) in theo.iter().enumerate() {
            let t = d[*i as usize];
            if t.length_squared() > 1e-18 {
                bang.dong.push((*n, b as u16 + 1, Trs { t, ..Trs::DON_VI }));
            }
        }
        sua.push(hinh_sua(format!("{tt}.{}", n.ten()), *n, d));
    }
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for _ in 0..dinh.len() {
        da.xuong.push(0);
        da.trong_so.push(1.0);
        da.con_tro.push(da.xuong.len() as u32);
    }
    RaVung { xuong, da, bang, sua }
}
