//! Mặt nạ vùng mặt (MAT-4.4, luật B1): trong mặt nạ chỉ `head` + xương mặt (không `neck`); mép mặt nạ đặt
//! `duoi_moi` (≥ 15 mm) dưới mép dưới môi dưới, dưới đó là dải chuyển tiếp dày `dai_chuyen` về da thân.
//! Mặt nạ đi theo trục y của lưới nghỉ (đầu đứng thẳng, hệ glTF y lên).

use crate::kieu::{BoXuongPhim, LoiMat, Vec3};

/// Tiền tố tên xương nằm trên môi dưới / viền môi ngoài (rigify `lip.B*`, lớp mới `moi.ngoai.*`).
const TIEN_TO_MOI: [&str; 2] = ["lip.B", "moi.ngoai."];

/// Mép dưới môi dưới = y nhỏ nhất của đầu/đuôi các xương môi (`lip.B*`, `moi.ngoai.*`) trên lưới `dinh`.
/// Viền môi ngoài là vòng kín quanh môi nên điểm thấp nhất của nó là mép dưới môi dưới. Khớp xương môi có chỉ
/// số ngoài `dinh` → `Err(LoiMat::Kieu)`; không có xương môi (hoặc mọi y không hữu hạn) → `Err(ThieuDuLieu)`.
pub fn y_moi_duoi(bo: &BoXuongPhim, dinh: &[Vec3]) -> Result<f32, LoiMat> {
    let mut thap: Option<f32> = None;
    for x in bo.xuong.iter().filter(|x| TIEN_TO_MOI.iter().any(|t| x.ten.starts_with(t))) {
        for k in [&x.dau, &x.duoi] {
            k.kiem(dinh.len())?;
            let y = k.vi_tri(dinh).y;
            if y.is_finite() && thap.is_none_or(|t| y < t) {
                thap = Some(y);
            }
        }
    }
    thap.ok_or_else(|| LoiMat::ThieuDuLieu("xương môi dưới (`lip.B*`, `moi.ngoai.*`) có vị trí hữu hạn".into()))
}

/// Đáy cằm (menton) đo trên lưới `dinh`: y nhỏ nhất của đầu/đuôi các xương `chin*` (rigify). Mép trên dải chuyển
/// tiếp cổ không được cao hơn mốc này, để mọi đỉnh từ viền môi dưới tới menton (kể cả mặt dưới cằm) có trọng số
/// cổ = 0 (MAT-7.3). Không có xương cằm → `None` (chỉ dùng luật 15 mm dưới viền môi).
pub fn y_cam_duoi(bo: &BoXuongPhim, dinh: &[Vec3]) -> Result<Option<f32>, LoiMat> {
    let mut thap: Option<f32> = None;
    for x in bo.xuong.iter().filter(|x| x.ten.starts_with("chin")) {
        for k in [&x.dau, &x.duoi] {
            k.kiem(dinh.len())?;
            let y = k.vi_tri(dinh).y;
            if y.is_finite() && thap.is_none_or(|t| y < t) {
                thap = Some(y);
            }
        }
    }
    Ok(thap)
}

/// Hệ số mặt nạ m ∈ [0, 1] mỗi đỉnh: đỉnh ngoài `vung` → 0; y ≥ `y_tren` → 1; y ≤ `y_tren − dai` → 0; giữa:
/// smoothstep (liên tục, đạo hàm 0 ở hai mép). `dai ≤ 0` → bậc thang tại `y_tren`.
pub fn mat_na_y(dinh: &[Vec3], vung: &[bool], y_tren: f32, dai: f32) -> Vec<f32> {
    dinh.iter().zip(vung).map(|(p, &v)| if v { m_y(p.y, y_tren, dai) } else { 0.0 }).collect()
}

/// Mặt nạ có mép trên thay đổi theo đỉnh: y_tren_i = `y_chuan` + φ_i·(`y_cam` − `y_chuan`) (φ = `he_cam`), nên
/// mép chỉ hạ xuống đáy cằm quanh cằm và trở lại luật 15 mm (`y_chuan`) xa cằm (góc hàm, gáy). φ ≡ 0 → `mat_na_y`.
pub fn mat_na_cam(dinh: &[Vec3], vung: &[bool], y_chuan: f32, y_cam: f32, phi: &[f32], dai: f32) -> Vec<f32> {
    let ha = y_cam.min(y_chuan) - y_chuan;
    dinh.iter().zip(vung).zip(phi).map(|((p, &v), &f)| if v { m_y(p.y, y_chuan + f * ha, dai) } else { 0.0 }).collect()
}

fn m_y(y: f32, y_tren: f32, dai: f32) -> f32 {
    if y >= y_tren {
        return 1.0;
    }
    if dai <= 0.0 {
        return 0.0;
    }
    let s = ((y - (y_tren - dai)) / dai).clamp(0.0, 1.0);
    s * s * (3.0 - 2.0 * s)
}

/// Hệ số "theo cằm" φ ∈ [0, 1] mỗi đỉnh (MAT-7.3): trường trơn theo khoảng cách d tới viền cằm (đoạn đầu–đuôi các
/// xương `chin*`, đo trên lưới `dinh`). Thước L = khoảng cách bản lề hàm (đầu xương `jaw`) tới viền cằm = chiều dài
/// thân hàm giữa, nên trường co giãn theo cỡ mặt, không hằng riêng nhân vật: φ = 1 khi d ≤ 0,7·L (thân cằm trước
/// bản lề, gồm mặt dưới cằm), giảm smoothstep về 0 ở d = L (tới bản lề: góc hàm, họng sau, gáy giữ luật gốc).
/// Đo (Antonia, phép đo người kiểm đợt 13): dải [L, 2L] làm họng dưới cằm đổi theo → ngửa 30° có 18 cạnh > 2×
/// (gốc 0); [0,7L, L] giữ mọi số giãn như gốc mà B1 vẫn 0,000 mm. Không có xương cằm/`jaw` → mọi φ = 0.
pub fn he_cam(bo: &BoXuongPhim, dinh: &[Vec3]) -> Result<Vec<f32>, LoiMat> {
    let mut doan: Vec<(Vec3, Vec3)> = Vec::new();
    for x in bo.xuong.iter().filter(|x| x.ten.starts_with("chin")) {
        x.dau.kiem(dinh.len())?;
        x.duoi.kiem(dinh.len())?;
        doan.push((x.dau.vi_tri(dinh), x.duoi.vi_tri(dinh)));
    }
    let Some(ham) = bo.xuong.iter().find(|x| x.ten == crate::cay::HAM) else { return Ok(vec![0.0; dinh.len()]) };
    ham.dau.kiem(dinh.len())?;
    let kc = |p: Vec3| doan.iter().map(|&(a, b)| kc_doan(p, a, b)).fold(f32::INFINITY, f32::min);
    let l = kc(ham.dau.vi_tri(dinh));
    if !(l.is_finite() && l > 0.0) {
        return Ok(vec![0.0; dinh.len()]);
    }
    Ok(dinh.iter().map(|&p| 1.0 - m_y(kc(p), l, 0.3 * l)).collect())
}

/// Khoảng cách điểm `p` tới đoạn [a, b].
fn kc_doan(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ab = b - a;
    let t = if ab.length_squared() > 0.0 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
    (p - (a + ab * t)).length()
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::kieu::{KhopDinh, XuongMat, KHONG_CHA};

    fn xuong(ten: &str, y0: f32, y1: f32) -> XuongMat {
        let co = |y| KhopDinh::co_dinh(Vec3::new(0.0, y, 0.0));
        XuongMat { ten: ten.into(), cha: KHONG_CHA, dau: co(y0), duoi: co(y1) }
    }

    #[test]
    fn moi_duoi_thap_nhat() {
        let bo = BoXuongPhim {
            xuong: vec![xuong("lip.T.L", 1.0, 0.5), xuong("lip.B.L", 1.56, 1.558), xuong("moi.ngoai.L.03", 1.557, 1.5565), xuong("chin", 1.52, 1.53)],
            so_rigify: 3,
            tren_duong: vec![],
        };
        assert_eq!(y_moi_duoi(&bo, &[]), Ok(1.5565));
        assert!(matches!(y_moi_duoi(&BoXuongPhim::default(), &[]), Err(LoiMat::ThieuDuLieu(_))));
        // Khớp trỏ ra ngoài lưới (lưới rỗng hoặc ngắn) → Err, không panic.
        let mut hong = bo.clone();
        hong.xuong[1].dau = KhopDinh { chi_so: vec![3], trong_so: vec![1.0], lech: Vec3::ZERO };
        assert!(y_moi_duoi(&hong, &[]).is_err());
        assert!(y_moi_duoi(&hong, &[Vec3::ZERO; 3]).is_err());
        assert_eq!(y_moi_duoi(&hong, &[Vec3::ZERO; 4]), Ok(0.0));
    }

    #[test]
    fn doc_y() {
        let dinh: Vec<Vec3> = (0..=10).map(|k| Vec3::new(0.0, k as f32 * 0.01, 0.0)).collect();
        let mut vung = vec![true; 11];
        vung[10] = false;
        let m = mat_na_y(&dinh, &vung, 0.055, 0.03);
        assert_eq!(&m[..3], &[0.0, 0.0, 0.0]);
        assert!((m[4] - 0.5).abs() < 1e-5);
        assert!(m[3] > 0.0 && m[3] < m[4] && m[4] < m[5] && m[5] < 1.0);
        assert_eq!(&m[6..10], &[1.0; 4]);
        assert_eq!(m[10], 0.0);
        assert_eq!(mat_na_y(&dinh, &[true; 11], 0.055, 0.0)[5], 0.0);
        // φ ≡ 0 → như mặt nạ phẳng; φ = 1 → mép hạ tới y_cam.
        assert_eq!(mat_na_cam(&dinh, &vung, 0.055, 0.025, &[0.0; 11], 0.03), m);
        let ha = mat_na_cam(&dinh, &vung, 0.055, 0.025, &[1.0; 11], 0.03);
        assert_eq!(&ha[3..10], &[1.0; 7]);
        assert!(ha[0] > 0.0 && ha[0] < ha[1] && ha[2] < 1.0);
    }

    #[test]
    fn truong_cam() {
        // Bản lề hàm ở gốc, viền cằm là đoạn z ∈ [1, 2] → L = 1: φ = 1 khi d ≤ 0,7, 0 khi d ≥ 1, giảm đơn điệu giữa.
        let co = |z: f32| KhopDinh::co_dinh(Vec3::new(0.0, 0.0, z));
        let x = |ten: &str, a: f32, b: f32| XuongMat { ten: ten.into(), cha: KHONG_CHA, dau: co(a), duoi: co(b) };
        let bo = BoXuongPhim { xuong: vec![x("jaw", 0.0, 1.0), x("chin", 1.0, 2.0)], so_rigify: 2, tren_duong: vec![] };
        let p: Vec<Vec3> = [0.0f32, 0.5, 0.8, 0.9, 1.2].iter().map(|&d| Vec3::new(d, 0.0, 1.5)).collect();
        let phi = he_cam(&bo, &p).unwrap();
        assert_eq!((phi[0], phi[1], phi[4]), (1.0, 1.0, 0.0));
        assert!(phi[2] < 1.0 && phi[3] > 0.0 && phi[3] < phi[2]);
        // Gương L/R cho cùng φ; thiếu xương cằm → 0.
        assert_eq!(he_cam(&bo, &[Vec3::new(-0.8, 0.0, 1.5)]).unwrap()[0], phi[2]);
        let khong = BoXuongPhim { xuong: vec![x("jaw", 0.0, 1.0)], so_rigify: 1, tren_duong: vec![] };
        assert_eq!(he_cam(&khong, &p).unwrap(), vec![0.0; 5]);
    }
}
