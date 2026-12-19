//! Mặt nạ quầng ngực (uv.y của đỉnh da, `VlDa::vung_3` trộn theo nó) + khớp thân lấy thêm từ bộ xương nguồn.
//!
//! Hệ glTF (`xuong_nguon::doi_truc`): y lên, mặt hướng +z, +x = bên trái nhân vật. Luật tất định trên lưới nền:
//! - Dải ngực: y từ khớp đầu `spine.002` tới khớp vai (`upper_arm.L/R`), |x| trong [0,2; 0,9] × nửa khoảng hai vai.
//! - Tâm mỗi bên = đỉnh da nhô trước nhất (z lớn nhất) trong dải; hai tâm lấy trung bình gương → đối xứng tuyệt đối.
//! - Mặt nạ = 1 − smoothstep(LOI·R, R, khoảng cách tới tâm gần hơn), R = R_QUANG × khoảng cách hai tâm.
//!
//! Khớp mặt của nguồn (`doc_mat`) không có thân → `them_khop_than` thêm khớp đầu của vài xương thân (tên `ten_dau`),
//! dạng `KhopDinh` nên đi theo thanh trượt như mọi khớp khác.
use xuong_kieu::kieu::{KhopDinh, KhopRigify, Vec2, Vec3};
use xuong_nguon::kieu_ncm::NcmNhanVat;

/// Bán kính ngoài quầng = khoảng cách hai tâm × hệ số này (Antonia: hai tâm ~0,137 m → R ~2,2 cm, phần ≥ 0,5
/// rộng ~3,3 cm; lưới thưa ở ngực nên mép mềm theo nội suy đỉnh).
const R_QUANG: f32 = 0.16;
/// Lõi đủ 1 (tỉ lệ của R); từ lõi ra tới R giảm smoothstep về 0.
const LOI: f32 = 0.5;
/// Xương thân cần cho luật ngực và vùng mu.
const XUONG_THAN: [&str; 5] = ["spine.002", "upper_arm.L", "upper_arm.R", "thigh.L", "thigh.R"];

/// Tên khớp đầu xương `x` khi thêm vào `KhopRigify`.
pub fn ten_dau(x: &str) -> String {
    format!("dau_xuong:{x}")
}

/// Thêm khớp đầu các xương `XUONG_THAN` (hệ glTF) của `nv.xuong` vào `khop`; thiếu xương thì bỏ qua.
pub fn them_khop_than(nv: &NcmNhanVat, khop: &mut KhopRigify) {
    let Some(x) = nv.xuong.as_ref() else { return };
    for ten in XUONG_THAN {
        let Some(j) = x.ten.iter().position(|t| t == ten).and_then(|b| usize::try_from(*x.khop_dau.get(b)?).ok()) else { continue };
        let (Some(&a), Some(&c), Some(&lech)) = (x.k_con_tro.get(j), x.k_con_tro.get(j + 1), x.k_lech.get(j)) else { continue };
        let (Some(chi_so), Some(w)) = (x.k_chi_so.get(a..c), x.k_trong_so.get(a..c)) else { continue };
        let lech = xuong_nguon::doi_truc::diem_d(lech).as_vec3();
        khop.them(&ten_dau(ten), KhopDinh { chi_so: chi_so.to_vec(), trong_so: w.iter().map(|&v| v as f32).collect(), lech });
    }
}

/// Vị trí khớp đầu xương `x` trên lưới `dinh`.
pub fn vi_tri_khop(khop: &KhopRigify, dinh: &[Vec3], x: &str) -> Result<Vec3, String> {
    let k = khop.tim(&ten_dau(x)).ok_or_else(|| format!("thiếu khớp thân {x}"))?;
    if k.chi_so.iter().any(|&i| i as usize >= dinh.len()) {
        return Err(format!("khớp {x} ngoài lưới"));
    }
    Ok(k.vi_tri(dinh))
}

/// Hai tâm quầng [trái (+x), phải (−x)], đối xứng gương qua x = 0. `da` = đỉnh chỉ thuộc da.
pub fn tam_nguc(dinh: &[Vec3], da: &[usize], khop: &KhopRigify) -> Result<[Vec3; 2], String> {
    let duoi = vi_tri_khop(khop, dinh, "spine.002")?.y;
    let (vt, vp) = (vi_tri_khop(khop, dinh, "upper_arm.L")?, vi_tri_khop(khop, dinh, "upper_arm.R")?);
    let (tren, nua) = ((vt.y + vp.y) * 0.5, (vt.x - vp.x).abs() * 0.5);
    let mot_ben = |dau: f32| {
        let trong = |p: Vec3| p.y >= duoi && p.y <= tren && p.x * dau >= 0.2 * nua && p.x * dau <= 0.9 * nua;
        da.iter().map(|&i| dinh[i]).filter(|p| trong(*p)).reduce(|a, b| if b.z > a.z { b } else { a })
    };
    let (Some(t), Some(p)) = (mot_ben(1.0), mot_ben(-1.0)) else { return Err("không thấy da vùng ngực".into()) };
    let c = Vec3::new((t.x - p.x) * 0.5, (t.y + p.y) * 0.5, (t.z + p.z) * 0.5);
    Ok([c, c * Vec3::new(-1.0, 1.0, 1.0)])
}

/// Ghi mặt nạ quầng vào `uv[i].y` của các đỉnh `da` (đỉnh khác không đụng; uv.x giữ nguyên).
pub fn mat_na(dinh: &[Vec3], da: &[usize], tam: [Vec3; 2], uv: &mut [Vec2]) {
    let r = R_QUANG * tam[0].distance(tam[1]);
    for &i in da {
        let d = dinh[i].distance(tam[0]).min(dinh[i].distance(tam[1]));
        let t = ((d - LOI * r) / (r - LOI * r)).clamp(0.0, 1.0);
        uv[i].y = 1.0 - t * t * (3.0 - 2.0 * t);
    }
}
