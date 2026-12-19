//! Trường hệ số của vùng mí (MAT-5.2): mỗi đỉnh da quanh mắt nhận (mí trên/dưới, bên, f ∈ [0, 1]); mọi
//! chuyển động mí là QUAY QUANH TÂM NHÃN CẦU góc f × (góc của núm). Quay quanh tâm giữ bán kính, nên da trượt
//! trên nhãn cầu thay vì cắt qua nó. f = g · a(x):
//! - g: theo khoảng cách 3D tới đường bờ mí (chuỗi khớp `lid.T/B` rigify) — 1 trong dải bờ (≤ D1), giảm
//!   smoothstep về 0 ở D2. D1, D2 tỉ lệ theo bán kính lòng trắng (luật chung, không số riêng nhân vật).
//! - a(x): góc khép cần ở cột x (mặt phẳng x = const; quay quanh trục X qua tâm mắt giữ nguyên x) chia góc
//!   lớn nhất. Góc khép cột = (góc ngẩng thấp nhất của dải bờ trên) − (cao nhất của dải bờ dưới) − khe đích,
//!   đo trên lát cắt tam giác (không chỉ đỉnh) nên cạnh giữa hai đỉnh cũng không vượt qua nhau. Chỉ đo trên
//!   da NGOÀI nhãn cầu (`mi_khuat`): lớp lót mí của lưới nguồn nằm trong nhãn cầu rủ thấp hơn mép ngoài, đo cả
//!   nó thì mép ngoài dừng sớm và khoé còn hở (Antonia: khe nhắm 1,30 → 0,70 mm).
//! Đối xứng: bên phải là gương của hàm bên trái (đánh giá f tại ảnh gương), như `vung_truong`.

use crate::kieu::{LoiMat, VaoVung, Vec3};
use crate::may::MOC_MI_TREN;
use crate::nhan_cau_hinh::MatCau;
use crate::vung_chung::NenVung;
use crate::vung_truong::{kc_duong, lat};

/// Bờ mí dưới (khoé trong → khoé ngoài).
pub const MOC_MI_DUOI: [&str; 5] = ["joint_lid.T.{B}.003_tail", "joint_lid.B.{B}_tail", "joint_lid.B.{B}.001_tail", "joint_lid.B.{B}.002_tail", "joint_lid.B.{B}.003_tail"];
/// Bước lấy mẫu cột (m).
const BUOC_X: f32 = 2.5e-4;

/// Tham số hình học của trường (tỉ lệ theo bán kính lòng trắng, trừ `khe`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DatTruongMi {
    pub d1: f32,
    pub d2: f32,
    /// Khe đích khi nhắm (m, dọc cung; âm = hai bờ chồng lên nhau).
    pub khe: f32,
    /// Bán kính làm mịn góc khép theo x (× r lòng trắng).
    pub min: f32,
}

/// Kết quả: hệ số từng đỉnh và góc khép lớn nhất (rad) của khe mắt trái.
#[derive(Clone, Debug)]
pub struct TruongMi {
    /// Some((0 = mí trên / 1 = mí dưới, 0 = L / 1 = R, f)) với f > 0.
    pub he_so: Vec<Option<(u8, u8, f32)>>,
    pub goc_khep: f32,
    /// Cột đầu (m) và số cột (bước `BUOC`) của bảng góc khép mắt trái.
    pub x0: f32,
    pub so_cot: usize,
    /// Đỉnh trong dải mí: (mí, bên, g theo khoảng cách tới bờ, x đã đưa về bên trái).
    pub dai: Vec<Option<(u8, u8, f32, f32)>>,
}

impl TruongMi {
    /// Bước cột của bảng góc (m).
    pub const BUOC: f32 = BUOC_X;
}

/// Vị trí chuỗi khớp một bên.
pub fn chuoi_khop(vao: &VaoVung, mau: &[&str], ben: &str) -> Result<Vec<Vec3>, LoiMat> {
    mau.iter()
        .map(|m| {
            let ten = m.replace("{B}", ben);
            let k = vao.khop.tim(&ten).ok_or_else(|| LoiMat::ThieuDuLieu(format!("khớp {ten}")))?;
            k.kiem(vao.luoi.dinh.len())?;
            Some(k.vi_tri(&vao.luoi.dinh)).filter(|p| p.is_finite()).ok_or_else(|| LoiMat::Khac(format!("khớp {ten} không hữu hạn")))
        })
        .collect()
}

fn em(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Góc ngẩng quanh trục X qua `c` (0 = phía trước +z, dương = lên).
fn ngang(p: Vec3, c: Vec3) -> f32 {
    (p.y - c.y).atan2(p.z - c.z)
}

/// (mí, khoảng cách) của điểm `q` (đã đưa về bên trái) tới hai đường bờ.
fn phan_mi(q: Vec3, tren: &[Vec3], duoi: &[Vec3]) -> (u8, f32) {
    let (a, b) = (kc_duong(q, tren, true, false), kc_duong(q, duoi, true, false));
    if a <= b { (0, a) } else { (1, b) }
}

/// Bảng góc khép theo cột x (bên trái) từ lát cắt các tam giác dải bờ. Trả (x đầu, góc từng cột).
fn bang_khep(nen: &NenVung, an: &[bool], c: Vec3, (tren, duoi): (&[Vec3], &[Vec3]), dat: &DatTruongMi, d1: f32) -> (f32, Vec<f32>) {
    let xs = tren.iter().chain(duoi).map(|p| p.x);
    let (x0, x1) = xs.fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)));
    let so = ((x1 - x0) / BUOC_X).ceil() as usize + 1;
    let (mut thap, mut cao) = (vec![(f32::MAX, 0.0f32); so], vec![(f32::MIN, 0.0f32); so]);
    let mi: Vec<Option<u8>> = nen.dinh.iter().zip(&nen.la_da).enumerate().map(|(i, (p, &da))| {
        let (m, d) = phan_mi(*p, tren, duoi);
        (da && !an.get(i).copied().unwrap_or(false) && p.x > 0.0 && d <= d1).then_some(m)
    }).collect();
    for t in &nen.tam {
        let m = t.map(|i| mi[i as usize]);
        let Some(m0) = m[0] else { continue };
        if m.iter().any(|x| *x != Some(m0)) {
            continue;
        }
        let p = t.map(|i| nen.dinh[i as usize]);
        let (lo, hi) = p.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.x), b.max(v.x)));
        let k0 = ((lo - x0) / BUOC_X).ceil().max(0.0) as usize;
        for k in k0..so {
            let x = x0 + k as f32 * BUOC_X;
            if x > hi {
                break;
            }
            for e in 0..3 {
                let (a, b) = (p[e], p[(e + 1) % 3]);
                if (a.x - x) * (b.x - x) > 0.0 || a.x == b.x {
                    continue;
                }
                let q = a + (b - a) * ((x - a.x) / (b.x - a.x));
                let (g, r) = (ngang(q, c), Vec3::new(0.0, q.y - c.y, q.z - c.z).length());
                if m0 == 0 && g < thap[k].0 {
                    thap[k] = (g, r);
                } else if m0 == 1 && g > cao[k].0 {
                    cao[k] = (g, r);
                }
            }
        }
    }
    let goc = (0..so).map(|k| {
        let ((a, ra), (b, rb)) = (thap[k], cao[k]);
        if a == f32::MAX || b == f32::MIN { 0.0 } else { (a - b - dat.khe / (0.5 * (ra + rb)).max(1e-6)).max(0.0) }
    }).collect();
    (x0, goc)
}

/// Làm mịn bảng góc theo x (hộp bán kính `k` ô, hai lượt, đệm 0 hai đầu), giữ ≥ bảng gốc: giảm cắt trượt da
/// ở khoé (góc khép đổi gấp theo x) và cho da khoé một chút hệ số (để được đẩy ra khi nhìn ngang).
fn lam_min(x0: f32, goc: &[f32], k: usize) -> (f32, Vec<f32>) {
    let dem = 2 * k;
    let mut a: Vec<f32> = std::iter::repeat_n(0.0, dem).chain(goc.iter().copied()).chain(std::iter::repeat_n(0.0, dem)).collect();
    let goc_dem = a.clone();
    for _ in 0..2 {
        let b = a.clone();
        for (i, v) in a.iter_mut().enumerate() {
            let (lo, hi) = (i.saturating_sub(k), (i + k).min(b.len() - 1));
            *v = b[lo..=hi].iter().sum::<f32>() / (2 * k + 1) as f32;
        }
    }
    a.iter_mut().zip(&goc_dem).for_each(|(v, g)| *v = v.max(*g));
    (x0 - dem as f32 * BUOC_X, a)
}

/// Dựng trường hệ số mí cho cả hai bên (dựng ở bên trái, bên phải là gương của hàm). `an[i]` = đỉnh nằm trong
/// nhãn cầu ở nghỉ (`mi_khuat::khuat`), không dùng để đo góc khép.
pub fn truong_mi(vao: &VaoVung, nen: &NenVung, mat: &[MatCau; 2], an: &[bool], dat: &DatTruongMi) -> Result<TruongMi, LoiMat> {
    let tren = chuoi_khop(vao, &MOC_MI_TREN, "L")?;
    let duoi = chuoi_khop(vao, &MOC_MI_DUOI, "L")?;
    let r0 = mat[0].r_long_trang();
    let (d1, d2) = (dat.d1 * r0, (dat.d2 * r0).max(dat.d1 * r0 + 1e-6));
    if !(d1 >= 0.0 && d2.is_finite() && dat.khe.is_finite()) {
        return Err(LoiMat::Khac("tham số trường mí không hợp lệ".into()));
    }
    let c = mat[0].tam;
    let (x0, goc) = bang_khep(nen, an, c, (&tren, &duoi), dat, d1);
    let (x0, goc) = lam_min(x0, &goc, (dat.min * r0 / BUOC_X).round() as usize);
    let goc_khep = goc.iter().copied().fold(0.0, f32::max);
    if goc_khep <= 0.0 {
        return Err(LoiMat::Khac("không thấy khe mắt giữa hai đường bờ mí".into()));
    }
    let a = |x: f32| {
        let t = (x - x0) / BUOC_X;
        if t < 0.0 || t > (goc.len() - 1) as f32 {
            return 0.0;
        }
        let k = (t.floor() as usize).min(goc.len() - 2);
        let s = t - k as f32;
        (goc[k] * (1.0 - s) + goc[k + 1] * s) / goc_khep
    };
    let dai: Vec<Option<(u8, u8, f32, f32)>> = nen.dinh.iter().zip(&nen.la_da).map(|(p, &da)| {
        let (ben, q) = if p.x >= 0.0 { (0u8, *p) } else { (1, lat(*p)) };
        let (m, d) = phan_mi(q, &tren, &duoi);
        let g = if da && d < d2 { 1.0 - em((d - d1) / (d2 - d1)) } else { 0.0 };
        (g > 1e-6).then_some((m, ben, g, q.x))
    }).collect();
    let he_so = dai.iter().map(|h| h.and_then(|(m, ben, g, x)| Some((m, ben, g * a(x))).filter(|v| v.2 > 1e-6))).collect();
    Ok(TruongMi { he_so, goc_khep, x0, so_cot: goc.len(), dai })
}
