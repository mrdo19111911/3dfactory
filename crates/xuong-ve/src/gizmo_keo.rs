//! Gizmo xoay (XEM-6.2) — kéo vòng: bắt đầu / đang kéo / kết thúc → góc tích luỹ + quaternion delta.

use std::f32::consts::{FRAC_PI_2, TAU};

use super::{ban_kinh_the_gioi, boc_goc, chieu, co_so_vong, goc_giao, Gizmo, Keo, Truc, COS_SONG_SONG};
use crate::chon::tia;
use crate::kieu::{MayQuay, Quat, Vec2};

/// Đạo hàm px theo góc nhỏ nhất (phần của bán kính px) dùng để ước độ rộng cửa sổ tìm góc (vòng sát cạnh).
const DAO_HAM_MIN: f32 = 0.3;
/// Đo theo tiếp tuyến: chia quãng chuột thành các bước con ≤ chừng này điểm ảnh (tuyến tính hoá chỉ đúng
/// với bước nhỏ; bước thô ở vòng sát cạnh làm sai vài độ).
const BUOC_CON_PX: f32 = 2.0;
/// Số điểm dò thô mỗi bên của cửa sổ tìm góc gần con trỏ nhất (vòng sát cạnh).
const SO_DO: i32 = 32;
/// Phạt độ lệch góc (px²/rad²) để chọn nghiệm gần góc đang nắm khi hai nghiệm trùng điểm ảnh.
const PHAT: f32 = 1e-4;
/// Phạt (px²) nghiệm ngược chiều đang quay: hai nghiệm chênh < 0,01 px coi là hoà.
const PHAT_NGUOC: f32 = 1e-4;
/// Số điểm dò trên cả vòng khi tìm lại góc nắm ban đầu.
const SO_DO_NAM: usize = 256;
/// Tỉ lệ vàng (tinh chỉnh góc).
const PHI: f32 = 0.618_034;

/// Tinh chỉnh vàng cực tiểu của `f` trong [x − h, x + h]; không tốt hơn `f(x)` thì giữ x.
fn vang(f: &dyn Fn(f32) -> f32, x: f32, h: f32) -> f32 {
    let (mut a, mut b) = (x - h, x + h);
    for _ in 0..30 {
        let (c, d) = (b - PHI * (b - a), a + PHI * (b - a));
        if f(c) < f(d) {
            b = d;
        } else {
            a = c;
        }
    }
    let m = 0.5 * (a + b);
    if f(m) <= f(x) { m } else { x }
}
/// Trần số bước con mỗi sự kiện chuột (≈ 2 000 px) — chặn vòng lặp khi toạ độ hỏng/khổng lồ.
const BUOC_CON_TOI_DA: usize = 1024;

/// `he` đơn vị (đầu vào có thể chưa chuẩn hoá); hỏng (0, NaN, ∞) → đơn vị gốc.
fn he_chuan(he: Quat) -> Quat {
    let n = he.length();
    if n.is_finite() && n > 1e-12 { he / n } else { Quat::IDENTITY }
}

impl Gizmo {
    /// Con trỏ lướt qua (không giữ nút): cập nhật vòng sáng, trả vòng dưới con trỏ. Đang kéo thì giữ nguyên.
    pub fn luot(&mut self, px: Vec2, may: &MayQuay, vung: [u32; 4]) -> Option<Truc> {
        if self.keo.is_none() {
            self.he = he_chuan(self.he);
            self.sang = self.chon_vong(px, may, vung);
        }
        self.sang
    }

    /// Nhấn chuột: nếu trúng vòng thì bắt đầu kéo vòng đó, trả trục; không trúng → None (không đổi trạng thái).
    pub fn bat_dau(&mut self, px: Vec2, may: &MayQuay, vung: [u32; 4]) -> Option<Truc> {
        self.he = he_chuan(self.he);
        let (truc, _, goc) = self.do_chon(px, may, vung)?;
        let goc = self.tinh_goc_nam(truc, goc, px, may, vung);
        self.bat_dau_goc(truc, goc, px, may, vung);
        Some(truc)
    }

    /// Bắt đầu kéo vòng `truc` bất kể con trỏ có trúng vòng không (ví dụ chọn trục bằng phím).
    /// Điểm nắm = giao tia với mặt vòng nếu đo được; không thì điểm nửa trước của vòng gần con trỏ nhất trên
    /// màn hình; không nữa thì điểm vòng gần mắt nhất.
    pub fn bat_dau_truc(&mut self, truc: Truc, px: Vec2, may: &MayQuay, vung: [u32; 4]) {
        self.he = he_chuan(self.he);
        let t = tia(may, px, vung);
        let goc = goc_giao(&t, self.tam, co_so_vong(self.he, truc), COS_SONG_SONG)
            .or_else(|| self.do_vong(truc, px, may, vung).map(|d| self.tinh_goc_nam(truc, d.2, px, may, vung)))
            .unwrap_or_else(|| self.goc_gan_mat(truc, may));
        self.bat_dau_goc(truc, goc, px, may, vung);
    }

    fn bat_dau_goc(&mut self, truc: Truc, goc_dau: f32, px: Vec2, may: &MayQuay, vung: [u32; 4]) {
        self.keo = Some(Keo { truc, goc_dau, goc: 0.0, px, tia: tia(may, px, vung), chieu: 0.0 });
        self.sang = Some(truc);
    }

    /// Góc trên vòng của điểm gần mắt nhất (hình chiếu hướng tâm→mắt lên mặt vòng).
    fn goc_gan_mat(&self, truc: Truc, may: &MayQuay) -> f32 {
        let (_, e1, e2) = co_so_vong(self.he, truc);
        let d = may.mat() - self.tam;
        let g = d.dot(e2).atan2(d.dot(e1));
        if g.is_finite() { g } else { 0.0 }
    }

    /// Con trỏ di chuyển khi đang kéo: cộng góc nhỏ vào góc tích luỹ, trả quaternion delta TỪ LÚC BẮT ĐẦU kéo.
    /// Không đang kéo → None.
    pub fn keo(&mut self, px: Vec2, may: &MayQuay, vung: [u32; 4]) -> Option<Quat> {
        let k = self.keo?;
        self.he = he_chuan(self.he);
        // con trỏ chưa rời điểm cũ → góc giữ NGUYÊN (dò góc gần nhất có thể ra lệch rất nhỏ ≠ 0)
        if px == k.px {
            return self.quat_keo();
        }
        let t1 = tia(may, px, vung);
        let cs = co_so_vong(self.he, k.truc);
        let (d, chieu) = match (goc_giao(&k.tia, self.tam, cs, COS_SONG_SONG), goc_giao(&t1, self.tam, cs, COS_SONG_SONG)) {
            (Some(a), Some(b)) => (boc_goc(b - a), k.chieu),
            _ => self.goc_tiep_tuyen_chia(&k, px, may, vung),
        };
        let (goc, chieu) = if d.is_finite() { (k.goc + d, if d.abs() > 1e-7 { d.signum() } else { chieu }) } else { (k.goc, k.chieu) };
        self.keo = Some(Keo { goc, px, tia: t1, chieu, ..k });
        self.quat_keo()
    }

    /// Góc đo theo tiếp tuyến cho cả quãng chuột `k.px → px`: chia thành bước con ≤ `BUOC_CON_PX` px (đường
    /// thẳng giữa hai sự kiện), mỗi bước con lấy tiếp tuyến tại góc đã tích luỹ tới đó rồi cộng dồn.
    /// Trả (tổng góc, chiều của bước con khác 0 cuối).
    fn goc_tiep_tuyen_chia(&self, k: &Keo, px: Vec2, may: &MayQuay, vung: [u32; 4]) -> (f32, f32) {
        let d = px - k.px;
        // NaN/∞ → `as usize` cho 0 hoặc trần → kẹp vào [1, trần]
        let n = ((d.length() / BUOC_CON_PX).ceil() as usize).clamp(1, BUOC_CON_TOI_DA);
        let (mut kk, mut tong) = (*k, 0.0);
        for i in 1..=n {
            let p = k.px + d * (i as f32 / n as f32);
            let g = self.goc_tiep_tuyen(&kk, p, may, vung);
            if !g.is_finite() {
                break;
            }
            (tong, kk.goc, kk.px) = (tong + g, kk.goc + g, p);
            if g.abs() > 1e-7 {
                kk.chieu = g.signum();
            }
        }
        (tong, kk.chieu)
    }

    /// Góc nhỏ cho một bước con `k.px → px` khi vòng gần song song tia nhìn. Tuyến tính hoá dθ = Δm·T/|T|²
    /// (T = d(px)/dθ) sai lớn ở hai đầu vòng sát cạnh (T → 0, sai tới ~13°), nên tìm THẲNG góc quanh góc đang
    /// nắm có điểm chiếu GẦN con trỏ nhất (`tim_goc`). Con trỏ đi đúng trên vòng → sai ≪ 0,5°. Hỏng → 0.
    fn goc_tiep_tuyen(&self, k: &Keo, px: Vec2, may: &MayQuay, vung: [u32; 4]) -> f32 {
        let ti = (px - k.px).length() / self.ban_kinh_px.max(1e-3);
        if !ti.is_finite() || ti == 0.0 {
            return 0.0;
        }
        // P(θ) ≈ đỉnh − ½R·Δθ² ở đầu vòng → Δθ ≈ √(2·Δm/R); xa đầu vòng Δθ ≤ Δm/(DAO_HAM_MIN·R)
        let w = (2.0 * ti.sqrt()).max(ti / DAO_HAM_MIN).min(FRAC_PI_2) + 1e-4;
        self.tim_goc(k.truc, k.goc_dau + k.goc, w, k.chieu, px, may, vung).unwrap_or(0.0)
    }

    /// Góc nắm ban đầu lấy từ `do_vong` (nội suy dây cung, sai vài độ ở đầu vòng sát cạnh) → tìm lại CHÍNH XÁC
    /// trên cả vòng: dò `SO_DO_NAM` điểm, tinh chỉnh vàng mọi cực tiểu, chỉ xét nửa trước; hoà (vòng nhìn đúng
    /// cạnh: điểm trước và ảnh gương sau chỗ gập trùng điểm ảnh) → điểm gần mắt hơn (phạt `PHAT_NGUOC`·(1 − sâu)).
    pub(crate) fn tinh_goc_nam(&self, truc: Truc, goc: f32, px: Vec2, may: &MayQuay, vung: [u32; 4]) -> f32 {
        let Some(r) = ban_kinh_the_gioi(may, self.tam, self.ban_kinh_px, vung[3]) else { return goc };
        let (vp, gan) = (may.nhin_chieu(), may.gan_xa().0);
        let ve_mat = (may.mat() - self.tam).normalize_or_zero();
        let gia = |g: f32| -> f32 {
            let p = self.diem_vong(truc, g, r);
            let f = self.phia_truoc(p, ve_mat, r).then(|| chieu(vp, gan, p, vung)).flatten();
            let f = f.map(|q| (q - px).length_squared() + PHAT_NGUOC * (1.0 - (p - self.tam).dot(ve_mat) / r));
            f.filter(|f| f.is_finite()).unwrap_or(f32::INFINITY)
        };
        let h = TAU / SO_DO_NAM as f32;
        let mau: Vec<f32> = (0..SO_DO_NAM).map(|i| gia(goc + h * i as f32)).collect();
        let mut tot = (goc, gia(goc));
        for i in 0..SO_DO_NAM {
            let (a, b, c) = (mau[(i + SO_DO_NAM - 1) % SO_DO_NAM], mau[i], mau[(i + 1) % SO_DO_NAM]);
            if !(b.is_finite() && b <= a && b <= c) {
                continue;
            }
            let g = vang(&gia, goc + h * i as f32, h);
            if gia(g) < tot.1 {
                tot = (g, gia(g));
            }
        }
        tot.0
    }

    /// Độ lệch d ∈ [−w, w] quanh góc `g` có điểm chiếu GẦN `px` nhất (phạt `PHAT`·d² → hoà thì chọn gần `g`).
    /// Dò thô `SO_DO` điểm mỗi bên rồi tinh chỉnh vàng RIÊNG từng bên, lấy bên tốt hơn — vòng nhìn đúng cạnh:
    /// quanh chỗ gập (tia mắt tiếp xúc vòng) θ và ảnh gương chiếu CÙNG điểm ảnh; bên ngược `chieu_quay` (chiều
    /// đang quay, 0 = chưa có) bị phạt thêm `PHAT_NGUOC` để hoà thì quay tiếp, không giật lùi.
    #[allow(clippy::too_many_arguments)]
    fn tim_goc(&self, truc: Truc, g: f32, w: f32, chieu_quay: f32, px: Vec2, may: &MayQuay, vung: [u32; 4]) -> Option<f32> {
        let r = ban_kinh_the_gioi(may, self.tam, self.ban_kinh_px, vung[3])?;
        let (vp, gan) = (may.nhin_chieu(), may.gan_xa().0);
        let gia = |d: f32| -> f32 {
            let f = chieu(vp, gan, self.diem_vong(truc, g + d, r), vung).map(|q| (q - px).length_squared() + PHAT * d * d);
            f.filter(|f| f.is_finite()).unwrap_or(f32::INFINITY)
        };
        let h = w / SO_DO as f32;
        let mut tot: Option<(f32, f32)> = None;
        for ben in [-1.0f32, 1.0] {
            let Some((d0, _)) = (0..=SO_DO).map(|i| ben * h * i as f32).map(|d| (d, gia(d))).filter(|x| x.1.is_finite()).min_by(|a, b| a.1.total_cmp(&b.1)) else { continue };
            let d = vang(&gia, d0, h);
            let f = gia(d) + if chieu_quay * ben < 0.0 && d.abs() > 1e-7 { PHAT_NGUOC } else { 0.0 };
            if tot.is_none_or(|t| f < t.1) {
                tot = Some((d, f));
            }
        }
        tot.map(|t| t.0)
    }

    /// Góc đã kéo (rad, tích luỹ) của lần kéo hiện tại.
    pub fn goc_keo(&self) -> Option<(Truc, f32)> {
        self.keo.map(|k| (k.truc, k.goc))
    }

    /// Quaternion delta (thế giới) của lần kéo hiện tại: xoay `goc` quanh trục vòng.
    pub fn quat_keo(&self) -> Option<Quat> {
        self.keo.map(|k| Quat::from_axis_angle(co_so_vong(he_chuan(self.he), k.truc).0, k.goc))
    }

    /// Thả chuột: kết thúc kéo, trả (trục, góc tích luỹ, quaternion delta). Không đang kéo → None.
    pub fn ket_thuc(&mut self) -> Option<(Truc, f32, Quat)> {
        let q = self.quat_keo()?;
        let k = self.keo.take()?;
        Some((k.truc, k.goc, q))
    }

    /// Huỷ kéo (ví dụ nhấn Esc): bỏ góc đã kéo.
    pub fn huy(&mut self) {
        self.keo = None;
    }
}
