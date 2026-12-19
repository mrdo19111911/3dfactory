//! GD-7.6 — Kho clip THẬT: 7 động tác thủ tục của DONG (`xuong_dong_tac::dang_ky::danh_sach`, trait
//! `xuong_dong::kieu::BoSinhDongTac`), sinh với tham số mặc định ở `FPS`. Khung thiếu xương VRM → Err đúng tên
//! xương (DONG-4.5) → bảng lỗi; app không sập.
use crate::kieu_ghep::KhoClip;
use std::sync::Arc;
use xuong_bang::kieu::ClipXem;
use xuong_dong::kieu::{BoSinhDongTac, LoiDong, ThamSo};
use xuong_kieu::kieu::{BoKhung, ChuyenDong, NhanVat};

/// Khung/giây khi sinh động tác.
pub const FPS: f64 = 30.0;

pub struct KhoClipDong {
    bo: Vec<Box<dyn BoSinhDongTac>>,
    /// Độ dài (giây) từng clip, đo trên khung mẫu lúc dựng kho (0 = chưa biết).
    dai: Vec<f32>,
}

impl KhoClipDong {
    /// Kho 7 động tác. `khung_mau` (nếu có) dùng để đo độ dài cho danh mục.
    pub fn moi(khung_mau: Option<&BoKhung>) -> Self {
        let bo = xuong_dong_tac::dang_ky::danh_sach();
        let dai = bo
            .iter()
            .map(|b| {
                let cd = khung_mau.and_then(|k| b.sinh(k, &ThamSo::moi(FPS)).ok());
                cd.map_or(0.0, |r| r.cd.so_khung as f32 / r.cd.fps.max(1e-6))
            })
            .collect();
        KhoClipDong { bo, dai }
    }
}

impl KhoClip for KhoClipDong {
    fn danh_muc(&self) -> Vec<ClipXem> {
        self.bo.iter().zip(&self.dai).map(|(b, &dai)| ClipXem { ten: b.ten().into(), dai }).collect()
    }

    fn chuyen_dong(&mut self, ten: &str, nv: &NhanVat) -> Result<Arc<ChuyenDong>, String> {
        let b = self.bo.iter().find(|b| b.ten() == ten).ok_or_else(|| format!("không có động tác \"{ten}\""))?;
        let r = b.sinh(&nv.khung, &ThamSo::moi(FPS)).map_err(|e| match e {
            LoiDong::ThieuXuong(_) => format!("khung xương của thân này không nhận ra được là người nên chưa phát được động tác \"{ten}\"."),
            e => format!("động tác \"{ten}\": {e}"),
        })?;
        Ok(Arc::new(r.cd))
    }
}
