//! Khớp bản lề THẬT (khuỷu, gối) suy từ hình học nghỉ của CHÍNH khung (DONG-8.1). Luật chung, không theo tên:
//! - u = đầu tren → đầu giua, w = đầu giua → đầu duoi (nghỉ); trục bản lề thật n = (u × w)/‖·‖, g0 = acos(u·w).
//! - Góc gập TUYỆT ĐỐI α đạt bằng MỘT phép quay q(n, α − g0): đoạn dưới chỉ quay trong mặt phẳng gập nghỉ của
//!   khung, không bao giờ bị bẻ ngang (khớp bản lề không bẻ ngang được). Hướng mặt phẳng gập theo ý động tác
//!   phải đạt bằng XOẮN xương cha (`q_xoan_ve` với `truc_xoan`), không bằng bẻ khớp.
//! - n kém xác định khi khớp nghỉ gần thẳng (sai số hướng ~ sai số vị trí / sin g0): trọng số
//!   s = smoothstep(g0; 5°, 15°) — CÙNG ngưỡng với nhánh đo `xuong_dong::gioi_han_ban_le` (G0_THAP_DO/G0_CAO_DO) để
//!   bộ sinh và phép đo cùng tin một trục — nhân smoothstep(n·f; 0, sin 10°) để không dùng n khi khung nghỉ gập
//!   NGƯỢC `toi` hoặc gần thuần sang ngang. s = 0 (vd khung giả 1,72°) → NGUYÊN đường cũ (`q_gap_phan_ra(.., 0)`
//!   quanh trục lý tưởng f) nên trùng bit; 0 < s < 1 → slerp liên tục cũ → mới.
use crate::kieu::{dau_nghi, huong, phan_ra, q_gap_phan_ra, q_truc, BoKhung, LoiDong, PhanRa, Q, V3};

/// Ngưỡng g0 (độ): dưới → trục cũ, trên → trục thật (giống `gioi_han_ban_le`).
pub const NGUONG_DUOI_DO: f64 = 5.0;
pub const NGUONG_TREN_DO: f64 = 15.0;
/// n·f từ mức này trở lên mới tin trục thật hoàn toàn (sin 10°).
pub const NF_TIN: f64 = 0.173_648_177_666_930_3;

/// Bản lề của một khớp lúc nghỉ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BanLeThat {
    /// Phân rã cũ theo trục lý tưởng f (⟂ u và `toi`).
    pub pr: PhanRa,
    /// Trục bản lề thật (s > 0) hoặc `pr.f` (s = 0). Quay DƯƠNG = gập thêm.
    pub n: V3,
    /// Hướng đoạn trên, đoạn dưới lúc nghỉ.
    pub u: V3,
    pub w: V3,
    /// Trọng số tin trục thật ∈ [0, 1].
    pub s: f64,
}

fn smoothstep(x: f64, a: f64, b: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Trọng số s từ g0 (rad) và n·f (xem đầu module).
pub fn trong_so(g0: f64, nf: f64) -> f64 {
    smoothstep(g0.to_degrees(), NGUONG_DUOI_DO, NGUONG_TREN_DO) * smoothstep(nf, 0.0, NF_TIN)
}

/// Dựng bản lề từ ba xương (tren, giua, duoi); `toi` = phía đoạn dưới đi tới khi gập (khuỷu TRUOC, gối −TRUOC).
pub fn ban_le_that(k: &BoKhung, tren: usize, giua: usize, duoi: usize, toi: V3) -> Result<BanLeThat, LoiDong> {
    let pr = phan_ra(k, tren, giua, duoi, toi)?;
    let (a, b, c) = (dau_nghi(k, tren), dau_nghi(k, giua), dau_nghi(k, duoi));
    let (u, w) = (huong(a, b), huong(b, c));
    let (n, s) = match u.cross(w).try_normalize() {
        Some(n) => (n, trong_so(pr.g0, n.dot(pr.f))),
        None => (pr.f, 0.0),
    };
    let n = if s > 0.0 { n } else { pr.f };
    Ok(BanLeThat { pr, n, u, w, s })
}

impl BanLeThat {
    /// Trục dùng cho `q_xoan_ve` của xương cha: f (s = 0), n (s = 1), trộn chuẩn hoá ở giữa.
    pub fn truc_xoan(&self) -> V3 {
        if self.s <= 0.0 {
            self.pr.f
        } else if self.s >= 1.0 {
            self.n
        } else {
            ((1.0 - self.s) * self.pr.f + self.s * self.n).try_normalize().unwrap_or(self.pr.f)
        }
    }

    /// Quaternion THẾ GIỚI (cha coi như nghỉ) cho đoạn giữa để góc gập tuyệt đối = `alpha` (rad).
    pub fn q_gap(&self, alpha: f64) -> Q {
        if self.s <= 0.0 {
            return q_gap_phan_ra(&self.pr, alpha, 0.0);
        }
        let moi = q_truc(self.n, alpha - self.pr.g0);
        if self.s >= 1.0 {
            moi
        } else {
            q_gap_phan_ra(&self.pr, alpha, 0.0).slerp(moi, self.s)
        }
    }

    /// Góc gập hình học (rad) sau khi đoạn giữa quay `q` (thế giới, cha nghỉ).
    pub fn goc_sau(&self, q: Q) -> f64 {
        self.u.dot(q * self.w).clamp(-1.0, 1.0).acos()
    }

    /// Góc (rad) của phần quay `q` NGOÀI trục bản lề `n`: bẻ ngang khớp (0 = bản lề thuần).
    pub fn goc_be_ngang(&self, q: Q) -> f64 {
        let q = if q.w < 0.0 { -q } else { q };
        let v = V3::new(q.x, q.y, q.z);
        let doc = v.dot(self.n);
        // Phân rã swing–twist quanh n: twist = (doc·n, w); swing = q · twist⁻¹.
        let tw = Q::from_xyzw(doc * self.n.x, doc * self.n.y, doc * self.n.z, q.w);
        let tw = if tw.length() > 1e-12 { tw.normalize() } else { Q::IDENTITY };
        let sw = q * tw.conjugate();
        2.0 * sw.w.abs().clamp(-1.0, 1.0).acos()
    }
}
