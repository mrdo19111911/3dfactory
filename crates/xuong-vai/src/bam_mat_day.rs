//! LOANG độ dời đẩy áo cho bám mặt (`bam_mat`): ở nếp gập thân tự chồng (squat: đùi lấn vào bụng) bước đẩy dời
//! đỉnh áo nằm trong phần thân kia ra hàng chục mm, đỉnh kề ngoài vùng chạm dời 0 → cạnh giãn chục lần. Luật chung:
//! δᵢ = sau − trước; lặp `vong` vòng Jacobi Dᵢ ← (trung bình Dⱼ kề nếu dài hơn δᵢ, ngược lại δᵢ) — đỉnh bị đẩy GIỮ ít
//! nhất độ dời của mình (không lút lại), vùng quanh được nâng theo dần (dốc trải qua nhiều vòng cạnh thay vì một
//! cạnh). Người gọi đẩy lại một lượt để bắt đỉnh còn vi phạm. Kề theo cạnh áo + đỉnh trùng (đường may) dùng chung
//! đại diện. Thứ tự cố định → lặp lại từng bit.

use crate::giai_lap::{giai_tq, LapLuoi, NhoLap, ThamSoLap};
use crate::kieu::Vec3;

/// Kề đỉnh áo (CSR theo đại diện đỉnh trùng).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LoangDay {
    ct: Vec<u32>,
    ke: Vec<u32>,
    dai: Vec<u32>,
}

impl LoangDay {
    /// Từ tam giác áo và đại diện đỉnh trùng `dai` (`dai[i]` = đại diện của i).
    pub fn moi(tam: &[[u32; 3]], dai: &[u32]) -> LoangDay {
        let n = dai.len();
        let mut c: Vec<(u32, u32)> = tam
            .iter()
            .flat_map(|t| (0..3).map(move |k| (t[k], t[(k + 1) % 3])))
            .filter(|e| (e.0 as usize) < n && (e.1 as usize) < n)
            .map(|(a, b)| (dai[a as usize], dai[b as usize]))
            .filter(|e| e.0 != e.1)
            .flat_map(|(a, b)| [(a, b), (b, a)])
            .collect();
        c.sort_unstable();
        c.dedup();
        let mut ct = vec![0u32; n + 1];
        c.iter().for_each(|e| ct[e.0 as usize + 1] += 1);
        (0..n).for_each(|i| ct[i + 1] += ct[i]);
        LoangDay { ct, ke: c.into_iter().map(|e| e.1).collect(), dai: dai.to_vec() }
    }

    /// `truoc` = đỉnh trước đẩy, `sau` = sau đẩy (ghi đè bằng truoc + D). `d`, `nhap` = bộ nhớ dùng lại.
    pub fn ap(&self, truoc: &[Vec3], sau: &mut [Vec3], vong: usize, d: &mut Vec<Vec3>, nhap: &mut Vec<Vec3>) {
        let n = sau.len();
        if vong == 0 || n != self.dai.len() || truoc.len() != n {
            return;
        }
        let goc: Vec<Vec3> = (0..n)
            .map(|i| {
                let r = self.dai[i] as usize;
                let x = sau[r] - truoc[r];
                if x.is_finite() { x } else { Vec3::ZERO }
            })
            .collect();
        if goc.iter().all(|x| *x == Vec3::ZERO) {
            return;
        }
        (d.clear(), d.extend_from_slice(&goc));
        nhap.resize(n, Vec3::ZERO);
        for _ in 0..vong {
            for i in 0..n {
                let lg = &self.ke[self.ct[i] as usize..self.ct[i + 1] as usize];
                nhap[i] = if lg.is_empty() {
                    d[i]
                } else {
                    let tb = lg.iter().fold(Vec3::ZERO, |s, &j| s + d[j as usize]) / lg.len() as f32;
                    if tb.length_squared() > goc[i].length_squared() { tb } else { goc[i] }
                };
            }
            std::mem::swap(d, nhap);
        }
        for i in 0..n {
            let r = self.dai[i] as usize;
            if sau[i].is_finite() && truoc[i].is_finite() {
                sau[i] = truoc[i] + d[r];
            }
        }
    }
}

/// Neo không đẩy (tỉ lệ κ) của đẩy trơn: dốc trải ~1/√(κ·MU) cạnh (κ = 100 → ~100 cạnh); giữ thành phần lưới không
/// có đỉnh bị đẩy về độ dời 0 thay vì trôi theo khởi động ấm.
pub const MU_DAY_TRON: f32 = 1e-6;

/// Bộ nhớ của đẩy trơn (giữ qua các khung: `d` = độ dời khung trước làm khởi động ấm).
#[derive(Clone, Debug, Default)]
pub struct NhoDayTron {
    d: Vec<Vec3>,
    bi_day: Vec<bool>,
    tam: Vec<Vec3>,
    w: Vec<f32>,
    vp: Vec<Vec3>,
    lap: NhoLap,
}

/// ĐẨY TRƠN (thay `LoangDay::ap`): `day(ra)` lần đầu đánh dấu đỉnh bị đẩy V; rồi ≤ `lan` lượt [giải
/// (L + κ·diag(V + MU))·D = κ·V·δ (δ = ra − truoc) bằng `giai_lap` → bù một phía D·δ̂ ≥ |δ| ở V → ra = truoc + D →
/// đẩy lại, đỉnh mới bị đẩy vào V]; dừng sớm khi lượt đẩy lại không dời đỉnh nào. Trả tổng số vòng CG.
pub fn day_tron(lap: &LapLuoi, ts: &ThamSoLap, truoc: &[Vec3], ra: &mut [Vec3], lan: usize, nho: &mut NhoDayTron,
    day: &mut impl FnMut(&mut [Vec3])) -> u32 {
    let n = ra.len();
    (nho.bi_day.clear(), nho.bi_day.resize(n, false));
    if nho.d.len() != n {
        (nho.d.clear(), nho.d.resize(n, Vec3::ZERO));
    }
    if danh_day(ra, day, nho) == 0 || lap.n != n || truoc.len() != n {
        nho.d.iter_mut().for_each(|x| *x = Vec3::ZERO);
        return 0;
    }
    let mut vong = 0;
    for _ in 0..lan {
        let dai = lap.dai();
        nho.w.clear();
        nho.vp.clear();
        for i in 0..n {
            let r = dai[i] as usize;
            let v = nho.bi_day[i] || nho.bi_day[r];
            let dl = ra[i] - truoc[i];
            nho.w.push(if v { 1.0 } else { MU_DAY_TRON });
            nho.vp.push(if v && dl.is_finite() { dl * ts.kappa } else { Vec3::ZERO });
        }
        vong += giai_tq(lap, &nho.w, &nho.vp, ts, &mut nho.d, &mut nho.lap);
        for i in 0..n {
            let dl = ra[i] - truoc[i];
            let l = dl.length();
            if nho.bi_day[i] && l > 0.0 && l.is_finite() {
                let h = dl / l;
                let s = nho.d[i].dot(h);
                if s < l {
                    nho.d[i] += h * (l - s);
                }
            }
            let p = truoc[i] + nho.d[i];
            if p.is_finite() {
                ra[i] = p;
            }
        }
        if danh_day(ra, day, nho) == 0 {
            break;
        }
    }
    vong
}

/// Gọi `day(ra)`, đánh dấu đỉnh bị dời vào `bi_day` (cộng dồn). Trả số đỉnh bị dời lần này.
fn danh_day(ra: &mut [Vec3], day: &mut impl FnMut(&mut [Vec3]), nho: &mut NhoDayTron) -> usize {
    (nho.tam.clear(), nho.tam.extend_from_slice(ra));
    day(ra);
    let mut so = 0;
    for i in 0..ra.len() {
        if ra[i] != nho.tam[i] {
            nho.bi_day[i] = true;
            so += 1;
        }
    }
    so
}
