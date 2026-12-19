//! LƯỢT 5, bản sao THỬ của `day_mat` với ba chế độ (chỉ để so sánh trong tệp test; KHÔNG dùng ở `src/`):
//! `L4` = đúng lõi lượt 4 (pháp tuyến đo lại mỗi lượt, nâng thử ở pha 1); `V1` = như L4 nhưng hướng nâng là pháp tuyến đo MỘT lần trên
//! hình gốc; `V2` = như V1 + bỏ nâng thử, `hq = min n_i·g(p)` trên mọi mẫu gần da (kc < khe + NANG_TRAN).
#![allow(dead_code)]
use std::cell::Cell;
use xuong_toc::day_mat::{BK_CONG, BUOC_MAU, CANH_BO_QUA, CHIA_TOI_DA, HIEU_QUA, LUOT_TOI_DA, NANG_TRAN};
use xuong_toc::kieu::{TruongKc, Vec3};

pub const THIEU_BO: f32 = 1e-5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    L4,
    V1,
    V2,
    V3a,
    V3b,
}

/// Bọc trường kc để đếm số lần gọi.
pub struct Dem<'a>(pub &'a dyn TruongKc, pub Cell<usize>);
impl TruongKc for Dem<'_> {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        self.1.set(self.1.get() + 1);
        self.0.kc(p)
    }
}

pub fn canh_dai(v: &[Vec3; 3]) -> f32 {
    v[0].distance(v[1]).max(v[1].distance(v[2])).max(v[2].distance(v[0]))
}

pub fn chia(v: &[Vec3; 3]) -> usize {
    ((canh_dai(v) / BUOC_MAU).ceil() as usize).clamp(2, CHIA_TOI_DA)
}

/// Điểm mẫu (vị trí, trọng tâm) theo thứ tự cố định, bỏ ba đỉnh.
pub fn mau(v: &[Vec3; 3], n: usize) -> Vec<(Vec3, [f32; 3])> {
    let mut r = Vec::new();
    for i in 0..=n {
        for j in 0..=n - i {
            let k = n - i - j;
            if i != n && j != n && k != n {
                let b = [i as f32 / n as f32, j as f32 / n as f32, k as f32 / n as f32];
                r.push(((v[0] * i as f32 + v[1] * j as f32 + v[2] * k as f32) / n as f32, b));
            }
        }
    }
    r
}

/// kc nhỏ nhất (≤ khe) kèm chỉ số điểm mẫu, có cắt tỉa 1-Lipschitz (giống lõi).
pub fn min_mau(v: &[Vec3; 3], k: [f32; 3], da: &dyn TruongKc, khe: f32) -> (f32, Option<usize>) {
    let (mut thap, mut at) = (khe, None);
    for (idx, (p, _)) in mau(v, chia(v)).into_iter().enumerate() {
        let can = (0..3).map(|j| k[j] - p.distance(v[j])).fold(f32::MIN, f32::max);
        if can < thap {
            let d = da.kc(p).0;
            if d < thap {
                thap = d;
                at = Some(idx);
            }
        }
    }
    (thap, at)
}

#[derive(Default)]
pub struct Ket {
    pub dinh: Vec<Vec3>,
    pub tong: Vec<f32>,
    /// (tam giác, hq) mảnh võng theo pha 1.
    pub vong: Vec<(usize, f32)>,
    /// Mọi mảnh thiếu khe ở pha 1: (tam giác, là võng, thiếu, điểm mẫu thấp nhất).
    pub thieu_ds: Vec<(usize, bool, f32, Vec3)>,
    pub thieu_cuoi: Vec<f32>,
    /// thiếu của từng mảnh võng sau mỗi lượt đo (lich_su[lượt][j]).
    pub lich_su: Vec<Vec<f32>>,
    pub snap: Vec<Vec<Vec3>>,
    /// mức nâng thật áp vào từng đỉnh ở mỗi lượt.
    pub ap: Vec<Vec<f32>>,
    pub so_bo: usize,
    pub so_vuot: usize,
    pub thieu_con: f32,
    pub so_luot: usize,
    pub kc_goi: usize,
    /// Lượt 6: (tam giác, mã lý do pha 1, hq hình gốc); mã 0 võng, 1 hq gốc<0,7, 2 nâng thử, 3 n·g<0 (V3b), 4 thiếu>L²/(6BK) hoặc pháp tuyến hỏng.
    pub ly_do: Vec<(usize, u8, f32)>,
    /// Mảnh bị da đối diện chặn ở pha 2: (tam giác, điểm mẫu thấp nhất lúc bị chặn).
    pub chan: Vec<(usize, Vec3)>,
    pub hq_su: Vec<Vec<f32>>,
}

impl Ket {
    pub fn tran(&self, tam: &[[u32; 3]], ti: usize) -> bool {
        tam[ti].iter().any(|&i| self.tong[i as usize] >= NANG_TRAN - 1e-7)
    }
}

/// `luu`: giữ ảnh chụp đỉnh + mức nâng từng lượt (cho bảng chẩn đoán).
pub fn chay(mode: Mode, dinh0: &[Vec3], tam: &[[u32; 3]], kc0: &dyn TruongKc, khe: f32, luu: bool) -> Ket {
    let da = Dem(kc0, Cell::new(0));
    let mut dinh = dinh0.to_vec();
    let mut kcs: Vec<Option<(f32, Vec3)>> = vec![None; dinh.len()];
    let mut ket = Ket::default();
    // Pha 1
    for (ti, t) in tam.iter().enumerate() {
        let v = t.map(|i| dinh[i as usize]);
        let k = t.map(|i| *kcs[i as usize].get_or_insert_with(|| da.kc(dinh0[i as usize])));
        let l = canh_dai(&v);
        if !(l >= CANH_BO_QUA) || k.iter().any(|x| !x.0.is_finite()) || k[0].0.min(k[1].0).min(k[2].0) - l >= khe {
            continue;
        }
        let (mn, at) = min_mau(&v, k.map(|x| x.0), &da, khe);
        let thieu = khe - mn;
        let Some(at) = at.filter(|_| thieu > THIEU_BO) else { continue };
        let pstar = mau(&v, chia(&v))[at].0;
        let hong = thieu > l * l / (6.0 * BK_CONG) || k.iter().any(|x| !x.1.is_finite() || x.1 == Vec3::ZERO);
        let hq = if hong { None } else if mode == Mode::V2 { hq_v2(&v, &k, &da, khe) } else { hq_thu(&v, &k, thieu, &da, khe) };
        match hq {
            Some(h) => {
                ket.vong.push((ti, h));
                ket.thieu_ds.push((ti, true, thieu, pstar));
            }
            None => {
                ket.so_bo += 1;
                ket.thieu_ds.push((ti, false, thieu, pstar));
            }
        }
    }
    // Pha 2
    let nv = ket.vong.len();
    let mut tong = vec![0.0f32; dinh.len()];
    let mut thieu_cuoi = vec![0.0f32; nv];
    let mut n0: Vec<Vec3> = vec![Vec3::ZERO; dinh.len()];
    let mut act: Vec<bool> = Vec::new();
    for luot in 0..=LUOT_TOI_DA {
        if luot > 0 || mode == Mode::L4 {
            kcs.fill(None);
        }
        if luu {
            ket.snap.push(dinh.clone());
        }
        let mut nang = vec![0.0f32; dinh.len()];
        for (j, &(ti, hq)) in ket.vong.iter().enumerate() {
            if luot > 0 && !tam[ti].iter().any(|&i| act[i as usize]) {
                continue;
            }
            let v = tam[ti].map(|i| dinh[i as usize]);
            let k = tam[ti].map(|i| *kcs[i as usize].get_or_insert_with(|| da.kc(dinh[i as usize])));
            if luot == 0 {
                for (x, &i) in tam[ti].iter().enumerate() {
                    n0[i as usize] = k[x].1;
                }
            }
            thieu_cuoi[j] = (khe - min_mau(&v, k.map(|x| x.0), &da, khe).0).max(0.0);
            if thieu_cuoi[j] > THIEU_BO {
                tam[ti].iter().for_each(|&i| nang[i as usize] = nang[i as usize].max(thieu_cuoi[j] / hq));
            }
        }
        ket.lich_su.push(thieu_cuoi.clone());
        if luot == LUOT_TOI_DA || nang.iter().all(|&x| x <= 0.0) {
            break;
        }
        act = vec![false; dinh.len()];
        let mut ap = vec![0.0f32; dinh.len()];
        for i in 0..dinh.len() {
            let n = if mode == Mode::L4 { kcs[i].map_or(Vec3::ZERO, |k| k.1) } else { n0[i] };
            let d = nang[i].min(NANG_TRAN - tong[i]);
            if d > 0.0 && n.is_finite() && n != Vec3::ZERO {
                dinh[i] += n * d;
                tong[i] += d;
                act[i] = true;
                ap[i] = d;
            }
        }
        if luu {
            ket.ap.push(ap);
        }
        if !act.iter().any(|&x| x) {
            break;
        }
        ket.so_luot += 1;
    }
    if luu {
        ket.snap.push(dinh.clone());
    }
    for (j, &(ti, _)) in ket.vong.iter().enumerate().filter(|&(j, _)| thieu_cuoi[j] > THIEU_BO) {
        if tam[ti].iter().any(|&i| tong[i as usize] >= NANG_TRAN - 1e-7) {
            ket.so_vuot += 1;
        } else {
            ket.thieu_con = ket.thieu_con.max(thieu_cuoi[j]);
        }
    }
    ket.dinh = dinh;
    ket.tong = tong;
    ket.thieu_cuoi = thieu_cuoi;
    ket.kc_goi = da.1.get();
    ket
}

/// Nâng thử (lượt 4 và V1): hq = (thiếu − thiếu sau nâng thử) / a.
fn hq_thu(v: &[Vec3; 3], k: &[(f32, Vec3); 3], thieu: f32, da: &dyn TruongKc, khe: f32) -> Option<f32> {
    let a = thieu.min(NANG_TRAN);
    let moi = [0, 1, 2].map(|j| v[j] + k[j].1 * a);
    let kn = moi.map(|p| da.kc(p).0);
    let hq = (thieu - (khe - min_mau(&moi, kn, da, khe).0)) / a;
    (hq >= HIEU_QUA && kn.iter().all(|x| x.is_finite())).then_some(hq)
}

/// V2: hq = min trên mọi mẫu gần da (kc < khe + NANG_TRAN) và ba đỉnh của n_i · g(p); đo kc + hướng ở MỌI điểm mẫu.
fn hq_v2(v: &[Vec3; 3], k: &[(f32, Vec3); 3], da: &dyn TruongKc, khe: f32) -> Option<f32> {
    let mut hq = f32::MAX;
    for (p, _) in mau(v, chia(v)) {
        let (d, g) = da.kc(p);
        if d < khe + NANG_TRAN {
            hq = k.iter().map(|x| x.1.dot(g)).fold(hq, f32::min);
        }
    }
    (hq.is_finite() && hq >= HIEU_QUA && hq != f32::MAX).then_some(hq)
}

/// Vùng của điểm mẫu thấp nhất `p` của tam giác có trọng tâm `cent` (cùng luật vùng với `quet_chan_doan`).
pub fn vung_cua(b: &super::Boi, x: &super::Ctx, cent: Vec3, p: Vec3) -> &'static str {
    let (d, np) = b.kc.kc(p);
    let q = p - np * d;
    let (r, h) = ((cent - x.o).length(), (cent - x.o) / (cent - x.o).length());
    let cao = r - b.bang.tra(h).0;
    let vi = h.y.clamp(-1.0, 1.0).acos().to_degrees();
    let pv = x.moc.phuong_vi(q);
    let (dq, tai) = (q - x.o, &x.tai);
    if dq.x.abs() >= tai.dx0 && q.y >= tai.y.0 && q.y <= tai.y.1 && dq.z >= tai.z.0 && dq.z <= tai.z.1 { "tai" }
    else if cao > 0.080 || q.y < x.moc.cam { "vai" }
    else if vi > 100.0 { "gay_co" }
    else if pv < 70.0 && q.y < x.moc.y_chan(pv) { "tran_mat" }
    else { "dinh_sau" }
}

/// Mẫu dày (bước 5 mm, 3..16 ô, không cắt tỉa trừ cận `nguong`): (kc, hướng ra ngoài) của các mẫu có thể < nguong.
pub fn day(v: &[Vec3; 3], k: [f32; 3], da: &dyn TruongKc, nguong: f32, buoc: f32) -> Vec<(f32, Vec3)> {
    let n = ((canh_dai(v) / buoc).ceil() as usize).clamp(2, if buoc < BUOC_MAU { 16 } else { CHIA_TOI_DA });
    mau(v, n)
        .into_iter()
        .filter(|(p, _)| (0..3).map(|j| k[j] - p.distance(v[j])).fold(f32::MIN, f32::max) < nguong)
        .map(|(p, _)| da.kc(p))
        .collect()
}

/// KIỂM ĐỘC LẬP (mã riêng, không cắt tỉa trừ cận; `buoc` = bước mẫu: 0,010 = lưới của luật, 0,005 = mịn hơn): mảnh võng theo định nghĩa của biến thể, đo trên hình TRƯỚC nâng; sau nâng, mảnh võng không đỉnh
/// nào chạm trần phải thiếu ≤ 0,1 mm. Trả (số vi phạm, số võng, số xuyên) của các mảnh thiếu khe.
pub fn kiem_doc_lap(buoc: f32, mode: Mode, v0: &[Vec3], ket: &Ket, tam: &[[u32; 3]], da: &dyn TruongKc, khe: f32) -> (usize, usize, usize) {
    let (mut bad, mut vong, mut xuyen) = (0, 0, 0);
    for t in tam {
        let v = t.map(|i| v0[i as usize]);
        let l = canh_dai(&v);
        let k = v.map(|p| da.kc(p));
        if !(l >= CANH_BO_QUA) || k.iter().any(|x| !x.0.is_finite()) || k[0].0.min(k[1].0).min(k[2].0) - l >= khe {
            continue;
        }
        let kk = k.map(|x| x.0);
        let s = day(&v, kk, da, khe + NANG_TRAN, buoc);
        let thieu = khe - s.iter().map(|x| x.0).fold(khe, f32::min);
        if !(thieu > THIEU_BO) {
            continue;
        }
        let hong = thieu > l * l / (6.0 * BK_CONG) || k.iter().any(|x| !x.1.is_finite() || x.1 == Vec3::ZERO);
        let hq = if hong { 0.0 } else if mode == Mode::V2 {
            s.iter().filter(|x| x.0 < khe + NANG_TRAN).flat_map(|x| k.iter().map(move |y| y.1.dot(x.1))).fold(f32::MAX, f32::min)
        } else {
            let a = thieu.min(NANG_TRAN);
            let moi = [0, 1, 2].map(|j| v[j] + k[j].1 * a);
            let km = moi.map(|p| da.kc(p).0);
            let sm = day(&moi, km, da, khe, buoc);
            (thieu - (khe - sm.iter().map(|x| x.0).fold(khe, f32::min))) / a
        };
        if !(hq >= HIEU_QUA) {
            xuyen += 1;
            continue;
        }
        vong += 1;
        if t.iter().any(|&i| ket.tong[i as usize] >= NANG_TRAN - 1e-6) {
            continue;
        }
        let v1 = t.map(|i| ket.dinh[i as usize]);
        let k1 = v1.map(|p| da.kc(p).0);
        let s1 = day(&v1, k1, da, khe, buoc);
        if khe - s1.iter().map(|x| x.0).fold(khe, f32::min) > 1e-4 {
            bad += 1;
        }
    }
    (bad, vong, xuyen)
}

/// (hq, đỉnh xấu nhất, khoảng cách từ mẫu xấu nhất tới đỉnh đó, kc mẫu xấu nhất) của V2 trên mẫu có kc < `nguong`.
pub fn hq_chi_tiet(v: &[Vec3; 3], da: &dyn TruongKc, nguong: f32) -> (f32, usize, f32, f32) {
    let k = v.map(|p| da.kc(p));
    let mut r = (f32::MAX, 0, 0.0, 0.0);
    for (p, _) in mau(v, chia(v)) {
        let (d, g) = da.kc(p);
        if d < nguong {
            for i in 0..3 {
                let c = k[i].1.dot(g);
                if c < r.0 {
                    r = (c, i, p.distance(v[i]), d);
                }
            }
        }
    }
    r
}
