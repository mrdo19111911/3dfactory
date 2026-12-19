//! Chuyển động và bộ sinh giả của khung người que, tách từ `gia` (chỉ dời chỗ mã).

use crate::huong::{q_sang_f, sang_f, xoay_nghi};
use crate::kieu::{BoKhung, BoSinhDongTac, ChuyenDong, DongTacRa, LoiDong, MoTaThamSo, TenVrm, ThamSo, Q, V3};
use glam::{Quat, Vec3};

/// Chuyển động đứng nghỉ giả `so_khung` khung (toàn đơn vị), lặp kín.
pub fn chuyen_dong_nghi_gia(k: &BoKhung, so_khung: usize, fps: f64) -> ChuyenDong {
    ChuyenDong::nghi(k, so_khung, fps as f32, "nghi_gia")
}

/// Độ lệch cục bộ làm xương `i` (cha ĐỨNG NGHỈ) xoay thêm `r_tg` trong hệ thế giới: q = R0⁻¹ · r_tg · R0.
pub fn delta_tu_xoay_tg_nghi(k: &BoKhung, i: usize, r_tg: Q) -> Quat {
    let r0 = Q::from_mat3(&xoay_nghi(k, i)).normalize();
    q_sang_f((r0.inverse() * r_tg * r0).normalize())
}

/// Tịnh tiến cục bộ (hệ cha lúc nghỉ; gốc: thế giới) dời xương `i` thêm `d` thế giới khi cha đứng nghỉ.
pub fn tinh_tien_tu_doi_tg_nghi(k: &BoKhung, i: usize, d: V3) -> Vec3 {
    match k.xuong[i].cha {
        Some(c) => sang_f(xoay_nghi(k, c).transpose() * d),
        None => sang_f(d),
    }
}

/// Nghiệm giải tích của con lắc: góc (rad) ở khung `f` = A·sin(2π·tần_số·f/fps).
pub fn goc_con_lac(bien_do: f64, tan_so_hz: f64, f: usize, fps: f64) -> f64 {
    bien_do * (std::f64::consts::TAU * tan_so_hz * f as f64 / fps).sin()
}

/// Con lắc một xương: xương `i` xoay quanh trục X CỤC BỘ (⟂ hướng xương) góc `goc_con_lac`; mọi xương khác
/// nghỉ ⇒ hướng thế giới của xương lệch nghỉ đúng |góc|. Không lặp kín.
pub fn con_lac_gia(k: &BoKhung, i: usize, bien_do: f64, tan_so_hz: f64, so_khung: usize, fps: f64) -> ChuyenDong {
    let mut cd = ChuyenDong::nghi(k, so_khung, fps as f32, "con_lac_gia");
    cd.lap = false;
    for f in 0..so_khung {
        let o = cd.o(f, i);
        cd.xoay[o] = q_sang_f(Q::from_axis_angle(V3::X, goc_con_lac(bien_do, tan_so_hz, f, fps)));
    }
    cd
}

/// Bộ sinh giả: luôn trả đứng nghỉ `so_khung` khung, không khoảng chạm.
#[derive(Clone, Copy, Debug, Default)]
pub struct DongTacGia;

const THAM_SO_GIA: &[MoTaThamSo] =
    &[MoTaThamSo { ten: "so_khung", nho: 1.0, lon: 600.0, mac_dinh: 30.0, don_vi: "khung" }];

impl BoSinhDongTac for DongTacGia {
    fn ten(&self) -> &'static str {
        "gia"
    }
    fn tham_so(&self) -> &'static [MoTaThamSo] {
        THAM_SO_GIA
    }
    fn xuong_can(&self) -> &'static [TenVrm] {
        &[TenVrm::Hips]
    }
    fn sinh(&self, khung: &BoKhung, ts: &ThamSo) -> Result<DongTacRa, LoiDong> {
        ts.kiem(THAM_SO_GIA)?;
        let n = ts.lay(&THAM_SO_GIA[0]).round() as usize;
        Ok(DongTacRa { cd: chuyen_dong_nghi_gia(khung, n, ts.fps), cham: Vec::new(), moc: Vec::new() })
    }
}
