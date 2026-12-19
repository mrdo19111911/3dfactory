//! Lưới của một lượt: pháp tuyến mặt, e, phân loại cạnh (biên / cứng / mềm), vòng tam giác quanh đỉnh hàn,
//! chọn tam giác cần chia và đóng tập cạnh đánh dấu.
use crate::dat::{chuan, dat_mot, tich};
use crate::han::{dung_canh, hop_le, Canh, KHONG};
use crate::kieu::ThamSo;
use glam::Vec3;

/// Hai lần diện tích nhỏ hơn mức này → suy biến (như `lech`).
const SUY_BIEN: f32 = 1e-12;

/// Vị từ GIEO của lượt 1 (dùng chung cho `danh_dau` và `SoDoTach::vuot`): không bị giữ nguyên, e vượt ngưỡng,
/// có cạnh ≥ `canh_min`, có cạnh đổi hình (`doi` chỉ được gọi khi ba điều kiện trước đều qua).
#[inline]
pub(crate) fn gieo(e: f32, e_nguong: f32, canh_dai: impl FnOnce() -> f32, canh_min: f32, giu: bool, doi: impl FnOnce() -> bool) -> bool {
    !giu && e > e_nguong && canh_dai() >= canh_min && doi()
}

pub(crate) struct Luot<'a> {
    pub tam: &'a [[u32; 3]],
    pub pos: &'a [Vec3],
    pub han: &'a [u32],
    pub c: Canh,
    /// Tích (hai lần diện tích × pháp tuyến) và pháp tuyến đơn vị (0 = suy biến) của mỗi tam giác.
    x: Vec<Vec3>,
    v: Vec<Vec3>,
    /// Vòng tam giác quanh đỉnh hàn (CSR, theo thứ tự tam giác).
    sao_dau: Vec<u32>,
    sao: Vec<u32>,
    /// n_c của mỗi nhóm cạnh; 0 = cạnh biên / cứng (trung điểm thẳng).
    pub nc: Vec<Vec3>,
    pub cos: f32,
}

impl<'a> Luot<'a> {
    pub fn dung(tam: &'a [[u32; 3]], pos: &'a [Vec3], han: &'a [u32], ts: &ThamSo) -> Self {
        let c = dung_canh(tam, han);
        let x: Vec<Vec3> = tam.iter().map(|m| tich(pos, m)).collect();
        let v: Vec<Vec3> = x
            .iter()
            .map(|n| {
                let d = n.length();
                if d.is_finite() && d > SUY_BIEN { *n / d } else { Vec3::ZERO }
            })
            .collect();
        let mut sao_dau = vec![0u32; han.len() + 1];
        let hop: Vec<Option<[u32; 3]>> = tam.iter().map(|m| hop_le(m, han)).collect();
        for w in hop.iter().flatten() {
            w.iter().for_each(|&a| sao_dau[a as usize + 1] += 1);
        }
        for i in 0..han.len() {
            sao_dau[i + 1] += sao_dau[i];
        }
        let mut cho = sao_dau.clone();
        let mut sao = vec![0u32; sao_dau[han.len()] as usize];
        for (t, w) in hop.iter().enumerate() {
            for &a in w.iter().flatten() {
                sao[cho[a as usize] as usize] = t as u32;
                cho[a as usize] += 1;
            }
        }
        let cos = ts.goc_cung_do.to_radians().cos();
        let nc = (0..c.so_nhom())
            .map(|g| {
                let mu = c.muc(g);
                let (t1, t2) = (mu[0] as usize / 3, mu[mu.len() - 1] as usize / 3);
                let (a, b) = (v[t1], v[t2]);
                let mem = mu.len() == 2 && t1 != t2 && a != Vec3::ZERO && b != Vec3::ZERO && a.dot(b) >= cos;
                if mem { chuan(a + b, Vec3::ZERO) } else { Vec3::ZERO }
            })
            .collect();
        Luot { tam, pos, han, c, x, v, sao_dau, sao, nc, cos }
    }

    /// Hai đỉnh đại diện (nhỏ, lớn) của nhóm cạnh g.
    pub fn dau_cuoi(&self, g: usize) -> (u32, u32) {
        let e = self.c.muc(g)[0] as usize;
        let m = self.tam[e / 3];
        let (a, b) = (self.han[m[e % 3] as usize], self.han[m[(e % 3 + 1) % 3] as usize]);
        (a.min(b), a.max(b))
    }

    /// Tam giác quanh đỉnh hàn a dùng để đặt đỉnh trên cạnh mềm g: n_f · n_c > cos(goc_cung_do).
    pub fn loc(&self, a: u32, g: usize) -> impl Iterator<Item = u32> + '_ {
        let nc = self.nc[g];
        let s = &self.sao[self.sao_dau[a as usize] as usize..self.sao_dau[a as usize + 1] as usize];
        s.iter().copied().filter(move |&f| self.v[f as usize].dot(nc) > self.cos)
    }

    /// Chia cạnh g thì hình có đổi: điểm giữa lệch khỏi trung điểm thẳng hơn 1e-3 × độ dài cạnh.
    fn doi_hinh(&self, g: usize) -> bool {
        if self.nc[g] == Vec3::ZERO {
            return false;
        }
        let (a, b) = self.dau_cuoi(g);
        let n = |a: u32| chuan(self.loc(a, g).fold(Vec3::ZERO, |s, f| s + self.x[f as usize]), Vec3::ZERO);
        let (pa, pb) = (self.pos[a as usize], self.pos[b as usize]);
        dat_mot(pa, pb, n(a), n(b)).distance((pa + pb) * 0.5) > 1e-3 * pa.distance(pb)
    }

    /// Cạnh dài nhất của tam giác (NaN bị bỏ qua như `any(>=)`).
    pub fn canh_dai(&self, m: &[u32; 3]) -> f32 {
        let p = m.map(|i| self.pos[i as usize]);
        (0..3).fold(f32::NEG_INFINITY, |a, k| a.max(p[k].distance(p[(k + 1) % 3])))
    }

    /// Số đo từng tam giác cho `SoDoTach`: (e, cạnh dài nhất, giữ nguyên, có cạnh đổi hình). `doi_hinh` chỉ đo khi e > 0.
    pub fn do_tam(&self) -> (Vec<f32>, Vec<f32>, Vec<bool>, Vec<bool>) {
        let c = &self.c;
        let e = self.tinh_e();
        let mut nho: Vec<u8> = vec![0; c.so_nhom()]; // 0 chưa đo, 1 không, 2 có
        let (mut dai, mut giu, mut doi) = (Vec::new(), Vec::new(), Vec::new());
        for (t, m) in self.tam.iter().enumerate() {
            let gs = [c.cua[t * 3], c.cua[t * 3 + 1], c.cua[t * 3 + 2]];
            dai.push(if gs[0] == KHONG { f32::NEG_INFINITY } else { self.canh_dai(m) });
            giu.push(gs[0] == KHONG);
            let mut co = false;
            if gs[0] != KHONG && e[t] > 0.0 {
                for g in gs.map(|g| g as usize) {
                    if nho[g] == 0 {
                        nho[g] = 1 + self.doi_hinh(g) as u8;
                    }
                    co |= nho[g] == 2;
                }
            }
            doi.push(co);
        }
        (e, dai, giu, doi)
    }

    /// e mỗi tam giác như `lech::Tinh` (trung bình |v_t − v_i|² trên tam giác chung cạnh đã hàn); NaN = không xác định.
    /// Khác `Tinh` ở thứ tự cộng (theo nhóm cạnh) và cặp chung 2 cạnh bị đếm 2 lần.
    fn tinh_e(&self) -> Vec<f32> {
        let (v, c) = (&self.v, &self.c);
        let mut tong = vec![0f32; v.len()];
        let mut dem = vec![0u32; v.len()];
        for g in 0..c.so_nhom() {
            let mu = c.muc(g);
            for i in 0..mu.len() {
                let ti = mu[i] as usize / 3;
                for &ej in &mu[i + 1..] {
                    let tj = ej as usize / 3;
                    let (a, b) = (v[ti], v[tj]);
                    if ti == tj || a == Vec3::ZERO || b == Vec3::ZERO {
                        continue;
                    }
                    let d = (a - b).length_squared();
                    tong[ti] += d;
                    tong[tj] += d;
                    dem[ti] += 1;
                    dem[tj] += 1;
                }
            }
        }
        (0..v.len()).map(|t| if v[t] == Vec3::ZERO || dem[t] == 0 { f32::NAN } else { tong[t] / dem[t] as f32 }).collect()
    }

    /// Đánh dấu cạnh của tam giác được chọn rồi đóng: tam giác có đúng 2 cạnh dấu thì dấu nốt cạnh thứ ba;
    /// thêm (chặn góc thoái hoá): tam giác xanh có ≥ 1 cạnh dấu thì dấu cả ba.
    pub fn danh_dau(&self, xanh: &[bool], ts: &ThamSo) -> Vec<bool> {
        let c = &self.c;
        let e = self.tinh_e();
        let e_nguong = 2.0 - 2.0 * ts.goc_do.to_radians().cos();
        let canh_min = 2.0 * ts.canh_nho_nhat;
        let mut dau = vec![false; c.so_nhom()];
        let mut hang: Vec<u32> = Vec::new();
        let ba = |t: usize| [c.cua[t * 3], c.cua[t * 3 + 1], c.cua[t * 3 + 2]];
        for (t, m) in self.tam.iter().enumerate() {
            let gs = ba(t);
            if gs[0] == KHONG {
                continue;
            }
            if !gieo(e[t], e_nguong, || self.canh_dai(m), canh_min, false, || gs.iter().any(|&g| self.doi_hinh(g as usize))) {
                continue;
            }
            for g in gs.map(|g| g as usize) {
                if !dau[g] {
                    dau[g] = true;
                    hang.extend(c.muc(g).iter().map(|&x| x / 3));
                }
            }
        }
        while let Some(t) = hang.pop() {
            let t = t as usize;
            let gs = ba(t);
            let so = if gs[0] == KHONG { 0 } else { gs.iter().filter(|&&g| dau[g as usize]).count() };
            if !(so == 2 || (so == 1 && xanh[t])) {
                continue;
            }
            for g in gs.map(|g| g as usize) {
                if !dau[g] {
                    dau[g] = true;
                    hang.extend(c.muc(g).iter().map(|&x| x / 3));
                }
            }
        }
        dau
    }
}
