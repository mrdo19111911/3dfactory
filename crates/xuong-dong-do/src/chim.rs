//! Đo chìm sàn: điểm thấp nhất của đế chân (điểm tì của xương) so với sàn y = 0, mọi khung.
//!
//! Điểm tì gắn CỨNG vào xương mang nó (Foot/Toes): toạ độ cục bộ c = nghi⁻¹ · vị_trí_nghỉ (cố định), vị trí thế
//! giới ở khung f = W_f · c với W_f = FK f64 (`the_gioi_d`). Phần lấy điểm (`diem_ti`) dùng chung với `truot`.
//!
//! Nguồn điểm tì: `xuong_dong::de_chan::diem_de` (gót, đế, đầu ngón), dùng NGUYÊN kết quả khi nó trả `Ok` (kể cả
//! điểm lạ: toạ độ không hữu hạn → cuc_bo NaN; chỉ số xương ngoài phạm vi → điểm NaN trên Foot) để lỗi của
//! `diem_de` lộ ra thành số đo NaN thay vì bị che. CHỈ khi `diem_de` trả `Err` (khung thiếu xương) mới dùng điểm
//! DỰ PHÒNG: gót = đầu Foot, đế = đuôi Foot (cùng xương Foot), đầu ngón = đuôi Toes (nếu có) — chiếu xuống sàn
//! (y = `SAN`) lúc nghỉ.
//!
//! Định nghĩa: chim = min_{f, điểm} (y_thế_giới − SAN) · 1000 (mm, có dấu; âm = chìm). Lõi thuần: `chim_mang`.
//! `do_chim`: quỹ đạo điểm tì có điểm không hữu hạn (NaN trong xoay/tịnh tiến chân) → NaN (clip hỏng không PASS).

use crate::kieu::{diem_de, theo_ben, Ben, BoKhung, ChuyenDong, DiemDe, TenVrm, DIEM_DAU_NGON, DIEM_DE, DIEM_GOT, M4, SAN, V3};
use xuong_dong::huong::m4_sang_d;
use xuong_dong::xoay_tg::the_gioi_d;

/// Một điểm tì: tên (`DIEM_*`), xương mang, toạ độ cục bộ trong hệ xương đó.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiemTi {
    pub ten: &'static str,
    pub xuong: usize,
    pub cuc_bo: V3,
}

/// Đổi một `DiemDe` (vị trí thế giới lúc nghỉ) sang toạ độ cục bộ của xương mang nó.
fn sang_cuc_bo(k: &BoKhung, ten: &'static str, d: DiemDe) -> DiemTi {
    let cuc_bo = m4_sang_d(k.xuong[d.xuong].nghi).inverse().transform_point3(d.vi_tri);
    DiemTi { ten, xuong: d.xuong, cuc_bo }
}

/// Điểm dự phòng (xem doc đầu file) cho chân `ben`; thiếu Foot → rỗng.
fn diem_du_phong(k: &BoKhung, ben: Ben) -> Vec<DiemTi> {
    let Some(f) = k.vrm_xuong(theo_ben(ben, TenVrm::LeftFoot)) else { return Vec::new() };
    let san = |p: glam::Vec3| V3::new(p.x as f64, SAN, p.z as f64);
    let mut v = vec![
        sang_cuc_bo(k, DIEM_GOT, DiemDe { xuong: f, vi_tri: san(k.dau(f)) }),
        sang_cuc_bo(k, DIEM_DE, DiemDe { xuong: f, vi_tri: san(k.duoi(f)) }),
    ];
    if let Some(t) = k.vrm_xuong(theo_ben(ben, TenVrm::LeftToes)) {
        v.push(sang_cuc_bo(k, DIEM_DAU_NGON, DiemDe { xuong: t, vi_tri: san(k.duoi(t)) }));
    }
    v
}

/// Các điểm tì của chân `ben`: từ `diem_de` khi `Ok` (xem doc đầu file), dự phòng khi `Err`. Thiếu Foot → rỗng.
pub fn diem_ti(k: &BoKhung, ben: Ben) -> Vec<DiemTi> {
    let Some(foot) = k.vrm_xuong(theo_ben(ben, TenVrm::LeftFoot)) else { return Vec::new() };
    let doi = |ten: &'static str, d: DiemDe| {
        if d.xuong < k.so_xuong() {
            sang_cuc_bo(k, ten, d)
        } else {
            DiemTi { ten, xuong: foot, cuc_bo: V3::NAN }
        }
    };
    match diem_de(k, ben) {
        Ok(b) => {
            let mut v = vec![doi(DIEM_GOT, b.got), doi(DIEM_DE, b.de)];
            v.extend(b.dau_ngon.map(|d| doi(DIEM_DAU_NGON, d)));
            v
        }
        Err(_) => diem_du_phong(k, ben),
    }
}

/// FK f64 mọi khung: phần tử f = ma trận thế giới mọi xương ở khung f.
pub fn the_gioi_moi_khung(k: &BoKhung, cd: &ChuyenDong) -> Vec<Vec<M4>> {
    (0..cd.so_khung).map(|f| the_gioi_d(k, cd, f)).collect()
}

/// Vị trí thế giới của điểm tì `d` theo từng khung.
pub fn quy_dao(tg: &[Vec<M4>], d: &DiemTi) -> Vec<V3> {
    tg.iter().map(|w| w[d.xuong].transform_point3(d.cuc_bo)).collect()
}

/// Lõi thuần: min (y − SAN) trên mọi điểm của mọi quỹ đạo (mét). Rỗng → 0; bỏ điểm không hữu hạn.
pub fn chim_mang(quy_dao: &[Vec<V3>]) -> f64 {
    let m = quy_dao.iter().flatten().filter(|p| p.y.is_finite()).map(|p| p.y - SAN).fold(f64::INFINITY, f64::min);
    if m.is_finite() { m } else { 0.0 }
}

/// min theo khung của cao độ thấp nhất các điểm tì (mm; âm = chìm). Thiếu xương chân → 0; điểm không hữu hạn → NaN.
pub fn do_chim(k: &BoKhung, cd: &ChuyenDong) -> f64 {
    let diem: Vec<DiemTi> = [Ben::Trai, Ben::Phai].into_iter().flat_map(|b| diem_ti(k, b)).collect();
    if diem.is_empty() || cd.so_khung == 0 {
        return 0.0;
    }
    let tg = the_gioi_moi_khung(k, cd);
    let qd: Vec<Vec<V3>> = diem.iter().map(|d| quy_dao(&tg, d)).collect();
    if qd.iter().flatten().any(|p| !p.is_finite()) {
        return f64::NAN;
    }
    chim_mang(&qd) * 1000.0
}
