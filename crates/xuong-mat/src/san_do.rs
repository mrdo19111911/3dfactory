//! Đo SÀN BIÊN ĐỘ + HƯỚNG + KIỂM HÌNH HỌC từng núm (thay "≥ bản Python" của MAT-7.2; quyết định 2026-12-11).
//! Sàn viết bằng TỈ LỆ theo kích thước mặt đo trên lưới nghỉ (không mm cứng, trừ hàm/nhãn cầu đo bằng góc/mm
//! khớp): tỉ lệ = ngưỡng MAT-1.5 (`bien_do.rs`) chia cho kích thước người lớn trung bình (khe mắt cao 10 mm,
//! rộng 30 mm; miệng rộng 50 mm; cánh mũi 35 mm; mày–bờ mí 20 mm) → mặt trung bình ra đúng số MAT-1.5.
//! Mốc: tên chuẩn của NGUON (`mat_moc`, 48 + ước lượng) + mốc môi từ khớp (`bang_duong::MOC_TU_KHOP`).
//! Điểm đo của một mốc = max thành phần dời theo hướng trong lân cận da bán kính r quanh mốc (r = 0,25 × rộng khe
//! mắt cho mắt/mày/má/mũi, 0,1 × rộng miệng cho môi) → không phụ thuộc mốc trúng đúng đỉnh dời nhiều nhất.
//! Hướng chủ đạo = Σ dời của các đỉnh lân cận có |dời| ≥ ½ max; đạt khi cos với hướng giải phẫu ≥ `COS_HUONG`.

use crate::kieu::{LoiMat, NutArkit};
use xuong_kieu::kieu::Vec3;

/// cos tối thiểu giữa hướng chủ đạo và hướng giải phẫu (lệch ≤ 60°).
pub const COS_HUONG: f32 = 0.5;
/// Dung sai làm tròn f32 khi so sàn/trần (đơn vị của đại lượng: mm hoặc °); không phải nới ngưỡng.
pub const DUNG_SAI_F32: f32 = 1e-3;

/// ĐỊNH NGHĨA CHUNG của độ rộng khe mắt W (MAT-7.2): khoảng cách góc ngoài (exocanthion) – góc trong
/// (endocanthion) của khe mắt = hai đầu chuỗi bờ mí trên. Vùng mày (`xuong-mat-vung::may`) và sàn dùng cùng hàm
/// này trên cùng hai điểm (đầu/cuối chuỗi mí trên của khớp rigify, nguồn của xương mí); sàn mặc định lấy từ mốc
/// `khoe_mat_ngoai/trong` của NGUON (lệch vài mm) và được ghi đè bằng `BoDoSan::dat_rong_khe_mat`.
pub fn rong_khe_mat(goc_ngoai: Vec3, goc_trong: Vec3) -> f32 {
    goc_ngoai.distance(goc_trong)
}

/// Hàm: bản lề, đỉnh mép răng cửa dưới, đỉnh mép răng cửa trên (đứng yên khi há).
#[derive(Clone, Copy, Debug)]
pub struct HamDo { pub ban_le: Vec3, pub rang_duoi: u32, pub rang_tren: u32 }

/// Đầu vào: lưới nghỉ, mặt nạ da / mắt / lưỡi, mốc (tên, đỉnh), hàm.
pub struct VaoSan<'a> {
    pub nen: &'a [Vec3],
    pub la_da: &'a [bool],
    pub la_mat: &'a [bool],
    pub la_luoi: &'a [bool],
    pub moc: &'a [(String, u32)],
    pub ham: Option<HamDo>,
}

/// Kích thước mặt trên lưới nghỉ (m). Chỉ số [0] = Left (+x), [1] = Right.
#[derive(Clone, Copy, Debug)]
pub struct KichThuoc {
    pub cao_khe_mat: [f32; 2],
    pub rong_khe_mat: [f32; 2],
    pub may_mi: [f32; 2],
    pub rong_mieng: f32,
    pub rong_mui: f32,
}

/// Một kết quả: đại lượng sàn (giá trị, sàn, trần tuỳ chọn, đơn vị), hướng, kiểm hình học.
#[derive(Clone, Debug)]
pub struct SoDoSan {
    pub nut: NutArkit,
    pub do_gi: &'static str,
    pub don_vi: &'static str,
    pub gia_tri: f32,
    pub san: f32,
    pub tran: Option<f32>,
    pub cos: f32,
    pub kiem_gi: &'static str,
    pub kiem: f32,
    /// (ngưỡng, true = kiem ≥ ngưỡng / false = kiem ≤ ngưỡng).
    pub kiem_nguong: (f32, bool),
}

impl SoDoSan {
    pub fn dat_san(&self) -> bool {
        self.gia_tri + DUNG_SAI_F32 >= self.san && self.tran.is_none_or(|t| self.gia_tri <= t + DUNG_SAI_F32)
    }
    pub fn dat_huong(&self) -> bool {
        self.cos >= COS_HUONG
    }
    pub fn dat_kiem(&self) -> bool {
        if self.kiem_nguong.1 { self.kiem >= self.kiem_nguong.0 } else { self.kiem <= self.kiem_nguong.0 }
    }
    pub fn dat(&self) -> bool {
        self.dat_san() && self.dat_huong() && self.dat_kiem()
    }
}

/// Bộ đo đã chuẩn bị trên lưới nghỉ.
pub struct BoDoSan<'a> {
    pub vao: VaoSan<'a>,
    pub kt: KichThuoc,
    /// Hậu tố mốc bên Left (+x) và Right: ("_t", "_p") hoặc ngược lại, dò theo dấu x.
    hau_to: [&'static str; 2],
}

impl<'a> BoDoSan<'a> {
    pub fn moi(vao: VaoSan<'a>) -> Result<BoDoSan<'a>, LoiMat> {
        let n = vao.nen.len();
        if vao.la_da.len() != n || vao.la_mat.len() != n || vao.la_luoi.len() != n {
            return Err(LoiMat::KichThuoc { vat: "mặt nạ da/mắt/lưỡi".into(), can: n, co: vao.la_da.len() });
        }
        let mut bo = BoDoSan { vao, kt: KichThuoc { cao_khe_mat: [0.0; 2], rong_khe_mat: [0.0; 2], may_mi: [0.0; 2], rong_mieng: 0.0, rong_mui: 0.0 }, hau_to: ["_t", "_p"] };
        if bo.p_ten("khoe_mat_ngoai_t")?.x < 0.0 {
            bo.hau_to = ["_p", "_t"];
        }
        for b in 0..2 {
            bo.kt.cao_khe_mat[b] = bo.p(b, "mi_tren_giua")?.distance(bo.p(b, "mi_duoi_giua")?);
            bo.kt.rong_khe_mat[b] = rong_khe_mat(bo.p(b, "khoe_mat_ngoai")?, bo.p(b, "khoe_mat_trong")?);
            bo.kt.may_mi[b] = bo.p(b, "dau_may")?.y - bo.p(b, "mi_tren_giua")?.y;
        }
        bo.kt.rong_mieng = bo.p(0, "khoe_mieng")?.distance(bo.p(1, "khoe_mieng")?);
        bo.kt.rong_mui = bo.p(0, "canh_mui")?.distance(bo.p(1, "canh_mui")?);
        Ok(bo)
    }

    /// Ghi đè W (m, [Left, Right]) bằng số đo cùng nguồn với vùng mày (xem `rong_khe_mat`).
    pub fn dat_rong_khe_mat(&mut self, w: [f32; 2]) {
        self.kt.rong_khe_mat = w;
    }

    /// Đỉnh của mốc tên đầy đủ.
    pub fn dinh(&self, ten: &str) -> Result<u32, LoiMat> {
        self.vao.moc.iter().find(|m| m.0 == ten).map(|m| m.1).ok_or_else(|| LoiMat::ThieuDuLieu(format!("mốc {ten}")))
    }
    /// Đỉnh của mốc có bên: `ben` 0 = Left, 1 = Right.
    pub fn dinh_ben(&self, ben: usize, goc: &str) -> Result<u32, LoiMat> {
        self.dinh(&format!("{goc}{}", self.hau_to[ben]))
    }
    fn p_ten(&self, ten: &str) -> Result<Vec3, LoiMat> {
        Ok(self.vao.nen[self.dinh(ten)? as usize])
    }
    pub fn p(&self, ben: usize, goc: &str) -> Result<Vec3, LoiMat> {
        Ok(self.vao.nen[self.dinh_ben(ben, goc)? as usize])
    }
    /// Bán kính lân cận cho mắt/mày/má/mũi và cho môi.
    pub fn r_mat(&self) -> f32 {
        0.125 * (self.kt.rong_khe_mat[0] + self.kt.rong_khe_mat[1])
    }
    pub fn r_moi(&self) -> f32 {
        0.1 * self.kt.rong_mieng
    }

    /// Đo núm `nut`: `goc` = lưới gốc của phép dời (nghỉ; jawOpen = 1 với mouthClose/tongueOut), `dang` = ở w = 1.
    pub fn do_nut(&self, nut: NutArkit, goc: &[Vec3], dang: &[Vec3]) -> Result<SoDoSan, LoiMat> {
        use crate::{san_mat as m, san_mieng as g};
        use NutArkit::*;
        let n = self.vao.nen.len();
        if goc.len() != n || dang.len() != n {
            return Err(LoiMat::KichThuoc { vat: "lưới đo sàn".into(), can: n, co: dang.len().min(goc.len()) });
        }
        let f = match nut {
            EyeBlinkLeft | EyeBlinkRight | EyeWideLeft | EyeWideRight | EyeSquintLeft | EyeSquintRight => m::mi,
            EyeLookDownLeft | EyeLookInLeft | EyeLookOutLeft | EyeLookUpLeft | EyeLookDownRight | EyeLookInRight | EyeLookOutRight
            | EyeLookUpRight => m::nhin,
            BrowDownLeft | BrowDownRight | BrowInnerUp | BrowOuterUpLeft | BrowOuterUpRight => m::may,
            CheekSquintLeft | CheekSquintRight | CheekPuff | NoseSneerLeft | NoseSneerRight => m::ma_mui,
            JawForward | JawLeft | JawRight | JawOpen => m::ham,
            MouthSmileLeft | MouthSmileRight | MouthFrownLeft | MouthFrownRight | MouthDimpleLeft | MouthDimpleRight
            | MouthStretchLeft | MouthStretchRight => g::khoe,
            MouthPressLeft | MouthPressRight | MouthLowerDownLeft | MouthLowerDownRight | MouthUpperUpLeft | MouthUpperUpRight => g::ben_moi,
            MouthClose | TongueOut => g::ngu_canh,
            _ => g::mieng,
        };
        f(self, nut, goc, dang)
    }

    /// Pháp tuyến da cục bộ tại đỉnh `i` (không cần tam giác): véc-tơ riêng NHỎ nhất của hiệp phương sai các đỉnh
    /// da trong bán kính `r` trên lưới nghỉ (lặp luỹ thừa trên tr·I − C), chiều ra xa điểm `trong`. Ít hơn 3 đỉnh
    /// → hướng (p − trong).
    pub fn phap_cuc_bo(&self, i: u32, r: f32, trong: Vec3) -> Vec3 {
        let (nen, c) = (self.vao.nen, self.vao.nen[i as usize]);
        let lc: Vec<Vec3> = (0..nen.len()).filter(|&k| self.vao.la_da[k] && nen[k].distance(c) <= r).map(|k| nen[k]).collect();
        let ra = (c - trong).normalize_or_zero();
        if lc.len() < 3 {
            return ra;
        }
        let tb = lc.iter().copied().sum::<Vec3>() / lc.len() as f32;
        let q: Vec<Vec3> = lc.iter().map(|p| *p - tb).collect();
        let tr: f32 = q.iter().map(|v| v.length_squared()).sum();
        let mut v = if ra == Vec3::ZERO { Vec3::Z } else { ra };
        for _ in 0..200 {
            let cv: Vec3 = q.iter().map(|p| *p * p.dot(v)).sum();
            v = (v * tr - cv).normalize_or_zero();
        }
        if v == Vec3::ZERO {
            ra
        } else if v.dot(ra) < 0.0 {
            -v
        } else {
            v
        }
    }

    /// (max dời theo `huong`, cos hướng chủ đạo) trong lân cận da bán kính `r` quanh đỉnh `i`; dời = dang − goc.
    pub fn doi_lan_can(&self, goc: &[Vec3], dang: &[Vec3], i: u32, r: f32, huong: Vec3) -> (f32, f32) {
        let (c, h) = (self.vao.nen[i as usize], huong.normalize_or_zero());
        let lc: Vec<usize> = (0..self.vao.nen.len()).filter(|&k| self.vao.la_da[k] && self.vao.nen[k].distance(c) <= r).collect();
        let d = |k: usize| dang[k] - goc[k];
        let lon = lc.iter().map(|&k| d(k).length()).fold(0.0, f32::max);
        let doi = lc.iter().map(|&k| d(k).dot(h)).fold(f32::NEG_INFINITY, f32::max);
        let tong: Vec3 = lc.iter().map(|&k| d(k)).filter(|v| lon > 0.0 && v.length() >= 0.5 * lon).sum();
        (doi.max(0.0), if lon > 1e-7 { tong.normalize_or_zero().dot(h) } else { 0.0 })
    }
}

#[cfg(test)]
#[path = "san_thu.rs"]
mod thu;
