//! BÁM MẶT THÂN cho mảnh ÔM (VAI-3.6, kiểu surface-deform/wrap). Ở dáng nghỉ, mỗi đỉnh áo gần thân bám vào MỘT tam
//! giác thân bằng (toạ độ trọng tâm, cao dọc pháp tuyến nội suy, phần dư trong khung tam giác) — Newton
//! (`bam_truot::giai_newton`) để dựng lại ĐÚNG đỉnh gốc. Mỗi khung:
//! 1. LBS bằng trọng số MƯỢT theo không gian (`bam_mat_da`) — đường cho đỉnh xa thân.
//! 2. Đỉnh bám: p = Σ bᵢ·xᵢ + cao·n̂(b) + R_tam·lệch (n̂ = chuẩn hoá Σ bᵢ·nᵢ, nᵢ = pháp tuyến đỉnh thân tư thế), pha với
//!    vị trí LBS theo `pha` (1 = bám hẳn ≤ `kc_bam`, 0 = LBS ≥ `kc_mo`). Pháp tuyến đỉnh liên tục qua cạnh chung →
//!    hai đỉnh áo kề bám hai tam giác kề vẫn liền.
//! 3. Đẩy áo hiện có làm lưới an toàn, rồi loang độ dời đẩy dọc cạnh áo + đẩy lại (`bam_mat_day`, nếp gập thân).
//! Chọn tam giác (lọc hướng + lan theo cạnh áo): `bam_mat_chon`. Dựng O(n log m) một lần; mỗi khung O(số đỉnh thân +
//! số đỉnh áo), tuần tự → lặp lại từng bit.

use crate::bam_mat_chon::{chon_tam, ThanBam};
use crate::bam_mat_da::{da_muot, ThamSoDaMuot};
use crate::bam_mat_day::{day_tron, LoangDay, NhoDayTron};
use crate::chon_om::ThamSoChon;
use crate::bam_mat_mot::{bam_mot, dung_mot, khung_tam, muot_pha, pha_kc};
use crate::giai_lap::{LapLuoi, ThamSoLap};
use crate::kieu::{Da, ThanMac, Vec3};
use xuong_kieu::kieu::Mat4;
use xuong_kieu::lbs::{lbs_dinh, phap_tuyen};

/// Tham số bám mặt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoBamMat {
    /// Đỉnh cách thân ≤ mức này (m) bám hẳn (pha 1).
    pub kc_bam: f32,
    /// Đỉnh cách thân ≥ mức này (m) đi theo LBS mượt (pha 0); giữa hai mức: smoothstep.
    pub kc_mo: f32,
    /// Số vòng làm mượt hệ số pha dọc cạnh áo (Jacobi, thứ tự cố định).
    pub vong_muot_pha: usize,
    /// Nhận tam giác thân khi cos(pháp tuyến tam giác, pháp tuyến áo đã định hướng) ≥ mức này.
    pub cos_huong: f32,
    /// Lan theo cạnh áo: nhận tam giác đi bộ từ đỉnh kề nếu kc ≤ kc riêng·(1 + `dung_sai_ti`) + `dung_sai_kc`.
    pub dung_sai_ti: f32,
    pub dung_sai_kc: f32,
    /// Bán kính tìm kc nghỉ tới thân cho trọng số mượt (m).
    pub kc_xa: f32,
    pub da: ThamSoDaMuot,
    /// Loang độ dời đẩy: số vòng Jacobi mỗi lượt, số lượt (loang + đẩy lại).
    pub vong_loang: usize,
    pub lan_loang: usize,
    /// Bám Poisson theo cạnh (`bam_poisson`, chỉ đường `bam_om`) sau bước bám, trước bước đẩy.
    pub poisson: bool,
    /// Đẩy trơn (`bam_mat_day::day_tron`, CG trên Laplace áo) thay cho loang Jacobi; `lan_loang` = số lượt.
    pub day_tron: bool,
    /// Chọn theo mảnh × khung giữa đường thường và Poisson (`chon_om`, vòng 2); `chon.bat` dựng cả Poisson.
    pub chon: ThamSoChon,
}

impl Default for ThamSoBamMat {
    fn default() -> Self {
        ThamSoBamMat {
            kc_bam: 0.03, kc_mo: 0.045, vong_muot_pha: 4, cos_huong: 0.0, dung_sai_ti: 0.5, dung_sai_kc: 0.003, kc_xa: 0.5,
            da: ThamSoDaMuot::default(), vong_loang: 8, lan_loang: 3, poisson: false, day_tron: false, chon: ThamSoChon::default(),
        }
    }
}

/// Chỗ bám một đỉnh áo: tam giác thân, toạ độ trọng tâm, cao dọc pháp tuyến nội suy, phần dư (m, khung cục bộ tam giác).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChoBam {
    pub tam: u32,
    pub bary: Vec3,
    pub cao: f32,
    pub lech: Vec3,
}

/// Ánh xạ bám mặt của một mảnh (dựng một lần ở dáng nghỉ).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BamMat {
    pub cho: Vec<ChoBam>,
    /// Hệ số pha mỗi đỉnh ∈ [0, 1] (0 → giữ LBS mượt, không cần `cho`).
    pub pha: Vec<f32>,
    /// Trọng số mượt theo không gian (LBS của bước 1).
    pub da: Da,
    /// Số đỉnh không lấy nghiệm Newton (dùng điểm gần nhất + phần dư).
    pub so_xap_xi: u32,
    /// Loang độ dời đẩy áo dọc cạnh áo (`bam_mat_day`): số vòng mỗi lượt, số lượt.
    pub loang: LoangDay,
    pub vong_loang: usize,
    pub lan_loang: usize,
    /// Laplace áo (đại diện đỉnh trùng) cho đẩy trơn / Poisson; bật đẩy trơn.
    pub lap: LapLuoi,
    pub day_tron: bool,
}

impl BamMat {
    /// Bám đỉnh áo `ao` (tam giác `ao_tam`) vào thân nghỉ `than` (đỉnh, tam giác, da).
    pub fn moi(ao: &[Vec3], ao_tam: &[[u32; 3]], than: &ThanMac, ts: &ThamSoBamMat) -> BamMat {
        let n = ao.len();
        if n == 0 || than.tam.is_empty() {
            let da = Da { con_tro: vec![0; n + 1], ..Default::default() };
            return BamMat { cho: vec![ChoBam::default(); n], pha: vec![0.0; n], da, ..Default::default() };
        }
        let tb = ThanBam::moi(than.dinh, than.tam);
        let chon = chon_tam(ao, ao_tam, &tb, ts);
        let kc: Vec<f32> = ao.iter().map(|&p| tb.gan_nhat_loc(p, ts.kc_xa, |_| true).map_or(f32::INFINITY, |x| x.0.sqrt())).collect();
        let da = da_muot(ao, &kc, than.dinh, than.da, &ts.da);
        let loang = LoangDay::moi(ao_tam, &chon.dai_dien);
        let (vong_loang, lan_loang) = (ts.vong_loang, ts.lan_loang);
        let lap = LapLuoi::moi(n, ao_tam, Some(&chon.dai_dien));
        let mut bm = BamMat { cho: Vec::with_capacity(n), pha: vec![0.0; n], da, so_xap_xi: 0, loang, vong_loang, lan_loang, lap, day_tron: ts.day_tron };
        for (i, &p) in ao.iter().enumerate() {
            let Some((t, d)) = chon.tam[i] else {
                bm.cho.push(ChoBam::default());
                continue;
            };
            bm.pha[i] = pha_kc(d, ts.kc_bam, ts.kc_mo);
            bm.cho.push(bam_mot(p, t, &tb, &mut bm.so_xap_xi));
        }
        // Đỉnh trùng vị trí dùng chung một chỗ bám (và pha) với đại diện.
        for (i, &r) in chon.dai_dien.iter().enumerate() {
            if r as usize != i {
                (bm.cho[i], bm.pha[i]) = (bm.cho[r as usize], bm.pha[r as usize]);
            }
        }
        let co: Vec<bool> = chon.tam.iter().map(|x| x.is_some()).collect();
        muot_pha(&mut bm.pha, &co, ao_tam, &chon.dai_dien, ts.vong_muot_pha);
        bm
    }

    /// Một khung: LBS mượt của đỉnh nghỉ `ao` theo ma trận da `mt`, rồi dựng lại đỉnh bám trên thân tư thế
    /// (`than_dinh`, `than_tam` cùng topology lúc bám). `pt` = bộ nhớ pháp tuyến đỉnh thân. Trả số đỉnh không hữu hạn.
    pub fn dung(&self, ao: &[Vec3], mt: &[Mat4], than_dinh: &[Vec3], than_tam: &[[u32; 3]], pt: &mut Vec<Vec3>, ra: &mut Vec<Vec3>) -> u32 {
        assert_eq!(ao.len(), self.cho.len(), "BamMat::dung: số đỉnh áo khác lúc bám");
        lbs_dinh(ao, &self.da, mt, ra);
        if self.pha.iter().all(|&a| a == 0.0) {
            return ra.iter().filter(|p| !p.is_finite()).count() as u32;
        }
        phap_tuyen(than_dinh, than_tam, pt);
        let mut hong = 0u32;
        for ((o, c), &a) in ra.iter_mut().zip(&self.cho).zip(&self.pha) {
            if a > 0.0 {
                let tg = than_tam[c.tam as usize];
                let (x, n) = (tg.map(|k| than_dinh[k as usize]), tg.map(|k| pt[k as usize]));
                let k = khung_tam(x);
                let q = dung_mot(c, x, n) + c.lech.x * k[0] + c.lech.y * k[1] + c.lech.z * k[2];
                *o = if a >= 1.0 { q } else { *o + (q - *o) * a };
            }
            hong += (!o.is_finite()) as u32;
        }
        hong
    }

    /// MỘT khung của mảnh ôm (đường sản phẩm): `dung` (LBS mượt + bám) → `day` (đẩy áo, lưới an toàn) → `lan_loang`
    /// lượt [loang độ dời dọc cạnh áo `vong_loang` vòng → `day` lại]. `nho` = bộ nhớ dùng lại giữa các khung.
    pub fn khung(&self, ao: &[Vec3], mt: &[Mat4], than_dinh: &[Vec3], than_tam: &[[u32; 3]], nho: &mut NhoBam, ra: &mut Vec<Vec3>,
        mut day: impl FnMut(&mut [Vec3])) -> u32 {
        let hong = self.dung(ao, mt, than_dinh, than_tam, &mut nho.pt, ra);
        self.day_loang(ra, nho, &mut day);
        hong
    }

    /// Bước 3 của `khung` trên `ra` đã dựng: đẩy → loang/đẩy trơn + đẩy lại. Trả số vòng CG (0 nếu loang Jacobi).
    pub fn day_loang(&self, ra: &mut [Vec3], nho: &mut NhoBam, day: &mut impl FnMut(&mut [Vec3])) -> u32 {
        (nho.truoc.clear(), nho.truoc.extend_from_slice(ra));
        if self.day_tron {
            return day_tron(&self.lap, &ThamSoLap::default(), &nho.truoc, ra, self.lan_loang, &mut nho.tron, day);
        }
        day(ra);
        for _ in 0..self.lan_loang {
            self.loang.ap(&nho.truoc, ra, self.vong_loang, &mut nho.d, &mut nho.nhap);
            day(ra);
        }
        0
    }
}

/// Bộ nhớ dùng lại mỗi khung của `BamMat::khung`.
#[derive(Clone, Debug, Default)]
pub struct NhoBam {
    pt: Vec<Vec3>,
    truoc: Vec<Vec3>,
    d: Vec<Vec3>,
    nhap: Vec<Vec3>,
    tron: NhoDayTron,
}

impl NhoBam {
    /// Bộ nhớ pháp tuyến đỉnh thân (cho người gọi `dung` trực tiếp, ví dụ `bam_om` khi bật Poisson).
    pub fn pt_mut(&mut self) -> &mut Vec<Vec3> {
        &mut self.pt
    }
}
