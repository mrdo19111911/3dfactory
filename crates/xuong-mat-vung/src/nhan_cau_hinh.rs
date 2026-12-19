//! Hình học nhãn cầu dùng chung cho vùng mí (MAT-5.2) và vùng nhãn cầu (MAT-5.3).
//! Mắt = tam giác nhóm `LoaiBe::Mat` của lưới, chia bên theo khớp mắt rigify gần hơn. Tâm quay = đầu khớp
//! `joint_eye.{B}_head` (tổ hợp đỉnh, đi theo dáng; Antonia: lệch tâm cầu khớp 0,065 mm theo biên bản MAT-3.3).
//! Chưa dùng `xuong_mat_tach::xuong_phu` (MAT-3.3) vì crate này chưa phụ thuộc crate đó — Cargo.toml ngoài
//! phạm vi; hai cách cho cùng tâm trong 0,07 mm. Mặt ngoài nhãn cầu (lòng trắng + giác mạc lồi) mô tả bằng
//! bảng bán kính LỚN NHẤT theo góc lệch trục nhìn (max theo phương vị: bảo thủ với mọi hướng).

use crate::kieu::{LoiMat, VaoVung, Vec3};
use glam::Quat;
use xuong_kieu::kieu::{KhopDinh, LoaiBe};

/// Tên khớp mắt (đầu = tâm, đuôi = phía trước), thử lần lượt: rigify `eye`, rồi xương riêng `mat` (MAT-3.3,
/// đầu giả `xuong_mat::gia`); `{B}` = L/R.
pub const KHOP_MAT: [[&str; 2]; 2] = [["joint_eye.{B}_head", "joint_eye.{B}_tail"], ["joint_mat.{B}_head", "joint_mat.{B}_tail"]];
/// Bước góc của bảng bán kính (độ) và số phương vị lấy mẫu.
const BUOC: f32 = 2.0;
const PHUONG_VI: usize = 24;

/// Một nhãn cầu (bên trái nhân vật = chỉ số 0, +x).
#[derive(Clone, Debug)]
pub struct MatCau {
    pub dau: KhopDinh,
    pub duoi: KhopDinh,
    pub tam: Vec3,
    /// Hướng nhìn ở tư thế nghỉ (đơn vị).
    pub truc: Vec3,
    /// Đỉnh lưới mắt bên này (cầu + mống), tăng dần.
    pub dinh: Vec<u32>,
    pub tam_giac: Vec<[u32; 3]>,
    /// Bán kính mặt ngoài lớn nhất (m) theo góc lệch trục 0, 2, …, 180 độ.
    pub ban_kinh: Vec<f32>,
}

impl MatCau {
    /// Bán kính mặt ngoài (m) theo hướng `huong` (không cần đơn vị) khi nhãn cầu quay `q` quanh tâm.
    pub fn r_ngoai(&self, huong: Vec3, q: Quat) -> f32 {
        let truc = q * self.truc;
        let g = truc.angle_between(huong.normalize_or_zero()).to_degrees() / BUOC;
        let k = (g.floor() as usize).min(self.ban_kinh.len() - 2);
        let t = (g - k as f32).clamp(0.0, 1.0);
        self.ban_kinh[k] * (1.0 - t) + self.ban_kinh[k + 1] * t
    }

    /// Bán kính lớn nhất của mặt ngoài (đỉnh giác mạc).
    pub fn r_lon_nhat(&self) -> f32 {
        self.ban_kinh.iter().copied().fold(0.0, f32::max)
    }

    /// Bán kính lòng trắng (trung vị bảng từ 60° trở ra) — thước đo cỡ mắt cho các luật tỉ lệ.
    pub fn r_long_trang(&self) -> f32 {
        let mut v: Vec<f32> = self.ban_kinh[(60.0 / BUOC) as usize..].to_vec();
        v.sort_by(f32::total_cmp);
        v[v.len() / 2]
    }
}

/// Khoảng cách xa nhất dọc tia `goc + t·huong` (t > 0) tới các tam giác; None = không trúng.
pub(crate) fn tia_xa(dinh: &[Vec3], tam: &[[u32; 3]], goc: Vec3, huong: Vec3) -> Option<f32> {
    let mut xa: Option<f32> = None;
    for t in tam {
        let [a, b, c] = t.map(|i| dinh[i as usize]);
        let (e1, e2) = (b - a, c - a);
        let h = huong.cross(e2);
        let det = e1.dot(h);
        if det.abs() < 1e-14 {
            continue;
        }
        let s = goc - a;
        let u = s.dot(h) / det;
        let q = s.cross(e1);
        let v = huong.dot(q) / det;
        let k = e2.dot(q) / det;
        if (0.0..=1.0).contains(&u) && v >= 0.0 && u + v <= 1.0 && k > 0.0 {
            xa = Some(xa.map_or(k, |x: f32| x.max(k)));
        }
    }
    xa
}

/// Bảng bán kính ngoài theo góc lệch trục (max theo phương vị).
fn bang_ban_kinh(dinh: &[Vec3], tam: &[[u32; 3]], c: Vec3, truc: Vec3) -> Result<Vec<f32>, LoiMat> {
    let vuong = truc.any_orthonormal_vector();
    let so = (180.0 / BUOC) as usize + 1;
    (0..so)
        .map(|k| {
            let lech = Quat::from_axis_angle(vuong, (k as f32 * BUOC).to_radians()) * truc;
            (0..PHUONG_VI)
                .filter_map(|j| tia_xa(dinh, tam, c, Quat::from_axis_angle(truc, std::f32::consts::TAU * j as f32 / PHUONG_VI as f32) * lech))
                .reduce(f32::max)
                .ok_or_else(|| LoiMat::Khac(format!("nhãn cầu hở: tia lệch {}° không trúng", k as f32 * BUOC)))
        })
        .collect()
}

/// Hai nhãn cầu [L, R] của nhân vật. Thiếu khớp mắt / nhóm tam giác mắt / mắt hở → `Err`.
pub fn tim_mat(vao: &VaoVung) -> Result<[MatCau; 2], LoiMat> {
    let nv = vao.luoi;
    let n = nv.dinh.len();
    if nv.dinh.iter().any(|v| !v.is_finite()) {
        return Err(LoiMat::Khac("đỉnh không hữu hạn".into()));
    }
    let khop = |k: usize, b: &str| -> Result<KhopDinh, LoiMat> {
        let k = KHOP_MAT.iter().find_map(|m| vao.khop.tim(&m[k].replace("{B}", b))).ok_or_else(|| LoiMat::ThieuDuLieu(format!("khớp mắt {b}")))?.clone();
        k.kiem(n)?;
        Ok(k)
    };
    let mut ben: [(KhopDinh, KhopDinh); 2] = [(khop(0, "L")?, khop(1, "L")?), (khop(0, "R")?, khop(1, "R")?)];
    let tam: [Vec3; 2] = [ben[0].0.vi_tri(&nv.dinh), ben[1].0.vi_tri(&nv.dinh)];
    let mut tg: [Vec<[u32; 3]>; 2] = [Vec::new(), Vec::new()];
    for g in nv.nhom.iter().filter(|g| g.loai == LoaiBe::Mat) {
        for k in g.tam.clone() {
            let t = *nv.tam.get(k as usize).ok_or_else(|| LoiMat::KichThuoc { vat: "nhóm mắt: tam".into(), can: k as usize + 1, co: nv.tam.len() })?;
            if t.iter().any(|&i| i as usize >= n) {
                return Err(LoiMat::KichThuoc { vat: "tam giác mắt: đỉnh".into(), can: n, co: n });
            }
            let p = t.iter().map(|&i| nv.dinh[i as usize]).sum::<Vec3>() / 3.0;
            tg[usize::from(p.distance(tam[1]) < p.distance(tam[0]))].push(t);
        }
    }
    let mut ra = Vec::with_capacity(2);
    for b in 0..2 {
        let (dau, duoi) = std::mem::replace(&mut ben[b], (KhopDinh::co_dinh(Vec3::ZERO), KhopDinh::co_dinh(Vec3::ZERO)));
        let tam_giac = std::mem::take(&mut tg[b]);
        if tam_giac.is_empty() {
            return Err(LoiMat::ThieuDuLieu(format!("tam giác mắt bên {}", ["L", "R"][b])));
        }
        let truc = (duoi.vi_tri(&nv.dinh) - tam[b]).try_normalize().ok_or_else(|| LoiMat::Khac("khớp mắt suy biến".into()))?;
        if !tam[b].is_finite() {
            return Err(LoiMat::Khac("khớp mắt không hữu hạn".into()));
        }
        let mut dinh: Vec<u32> = tam_giac.iter().flatten().copied().collect();
        dinh.sort_unstable();
        dinh.dedup();
        let ban_kinh = bang_ban_kinh(&nv.dinh, &tam_giac, tam[b], truc)?;
        ra.push(MatCau { dau, duoi, tam: tam[b], truc, dinh, tam_giac, ban_kinh });
    }
    let r = ra.pop();
    let l = ra.pop();
    l.zip(r).map(|(l, r)| [l, r]).ok_or_else(|| LoiMat::Khac("thiếu mắt".into()))
}
