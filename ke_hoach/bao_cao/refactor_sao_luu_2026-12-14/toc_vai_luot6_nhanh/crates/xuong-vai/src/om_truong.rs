//! TRƯỜNG KHOẢNG CÁCH RẺ TỪ DA THÂN THẬT mỗi khung, cho lớp đẩy mảnh Ôm (`om_nhanh`).
//!
//! Vì sao không dùng `VatNang`: ĐO 2026-12-16 (`tests/do_ao_nhanh_6.rs`, đỉnh Ôm |kc thật| < 3 cm) viên nang lệch
//! so `KcHop` p1 −47 mm / p99 +13 mm (do_chien), −37 / +10 mm (bo_cong_so): ở háng/đùi khi squat viên nang cứng giữ
//! thể tích còn da LBS thì xẹp → đẩy theo viên nang làm xuyên TĂNG (do_chien 11,9 → 40,8 mm).
//!
//! Cách này: LBS đỉnh thân (cùng ma trận da) + pháp tuyến đỉnh từ lưới thân khung, xếp vào lưới băm ô đều `O_DA`
//! (CSR, O(N)). kc(p) = (p − v)·n_v, v = đỉnh thân GẦN NHẤT trong cầu `R_TIM` (ô của p trước, rồi 26 ô kề có cắt
//! tỉa theo khoảng cách tới ô). Không có đỉnh nào trong `R_TIM` → `KC_XA`.
//! Giới hạn (đo): điểm bị phần thân khác NUỐT sâu ở nếp gấp thân tự xuyên (áo trên bụng nằm trong đùi khi squat:
//! đỉnh gần nhất là bụng → báo "ngoài") không thấy. Đã thử thêm luật "đỉnh chứa" (s_v < 0, lệch ngang ≤ 6 mm):
//! trường báo sâu giả tới −20 mm (p1) ở chỗ mỏng/gập → xuyên do_chien 7,0 → 9,3 mm, ms ×3 → BỎ.

use crate::kieu::{Da, ThanMac, TruongKc, Vec3};
use xuong_kieu::kieu::Mat4;
use xuong_kieu::lbs::{lbs_dinh, phap_tuyen};
use xuong_va_cham::kieu::KC_XA;

/// Cạnh ô lưới băm (m). ĐO: 1 cm → mảng ô ~540 k phần tử dựng lại mỗi khung, chậm hơn.
pub const O_DA: f32 = 0.02;
/// Bán kính tìm đỉnh thân gần nhất (m); ≤ `O_DA` nên chỉ cần 27 ô kề.
pub const R_TIM: f32 = 0.02;

/// Trường kc của thân theo da, dựng lại mỗi khung. `Send + Clone`.
#[derive(Clone, Debug, Default)]
pub struct TruongDa {
    goc: Vec<Vec3>,
    tam: Vec<[u32; 3]>,
    da: Da,
    dinh: Vec<Vec3>,
    pt: Vec<Vec3>,
    lo: Vec3,
    n: [i32; 3],
    dau: Vec<u32>,
    ds: Vec<u32>,
    o_dinh: Vec<u32>,
}

impl TruongDa {
    /// Chép thân nghỉ (đỉnh, tam giác, da). Đứng ở dáng nghỉ cho tới `cap_nhat`.
    pub fn moi(than: &ThanMac) -> TruongDa {
        let mut t = TruongDa { goc: than.dinh.to_vec(), tam: than.tam.to_vec(), da: than.da.clone(), ..Default::default() };
        t.dinh = t.goc.clone();
        t.dung();
        t
    }

    /// Như `moi` nhưng CHỈ giữ đỉnh thân trong ô kề (cạnh `r`) của ô có đỉnh `vung` (đỉnh áo nghỉ) — mọi đỉnh thân
    /// cách áo ≤ r đều giữ — và tam giác có đủ 3 đỉnh giữ. `vung` rỗng → cả thân.
    pub fn moi_gan(than: &ThanMac, vung: &[Vec3], r: f32) -> TruongDa {
        if vung.is_empty() {
            return TruongDa::moi(than);
        }
        let o = |p: Vec3| { let q = (p / r).floor(); (q.x as i32, q.y as i32, q.z as i32) };
        let co: std::collections::HashSet<(i32, i32, i32)> = vung.iter().filter(|p| p.is_finite()).map(|&p| o(p)).collect();
        let gan = |p: Vec3| {
            let (x, y, z) = o(p);
            (-1..=1).any(|a| (-1..=1).any(|b| (-1..=1).any(|c| co.contains(&(x + a, y + b, z + c)))))
        };
        let mut moi_so = vec![u32::MAX; than.dinh.len()];
        let mut da = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
        let mut goc = Vec::new();
        for (i, &p) in than.dinh.iter().enumerate() {
            if p.is_finite() && gan(p) {
                moi_so[i] = goc.len() as u32;
                goc.push(p);
                let (xs, ws) = than.da.hang(i);
                da.xuong.extend_from_slice(xs);
                da.trong_so.extend_from_slice(ws);
                da.con_tro.push(da.xuong.len() as u32);
            }
        }
        let tam = than.tam.iter().map(|t| t.map(|k| moi_so[k as usize])).filter(|t| t.iter().all(|&k| k != u32::MAX)).collect();
        let mut t = TruongDa { dinh: goc.clone(), goc, tam, da, ..Default::default() };
        t.dung();
        t
    }

    /// MỘT khung: `mt` = ma trận da. O(N đỉnh + T tam giác thân).
    pub fn cap_nhat(&mut self, mt: &[Mat4]) {
        lbs_dinh(&self.goc, &self.da, mt, &mut self.dinh);
        self.dung();
    }

    fn dung(&mut self) {
        phap_tuyen(&self.dinh, &self.tam, &mut self.pt);
        let (lo, hi) = self.dinh.iter().filter(|p| p.is_finite()).fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |a, p| (a.0.min(*p), a.1.max(*p)));
        self.dau.clear();
        self.ds.clear();
        if !(lo.is_finite() && hi.is_finite()) {
            self.n = [0; 3];
            return;
        }
        self.lo = lo;
        let n = ((hi - lo) / O_DA).floor() + Vec3::ONE;
        self.n = [n.x as i32, n.y as i32, n.z as i32];
        let so_o = self.n.iter().map(|&k| k as usize).product::<usize>();
        self.dau.resize(so_o + 1, 0);
        let mut o = std::mem::take(&mut self.o_dinh);
        o.clear();
        o.extend(self.dinh.iter().map(|&p| self.o(p).map_or(u32::MAX, |c| c as u32)));
        o.iter().filter(|&&c| c != u32::MAX).for_each(|&c| self.dau[c as usize] += 1);
        (1..=so_o).for_each(|c| self.dau[c] += self.dau[c - 1]); // dau[c] = cuối ô c
        self.ds.resize(self.dau[so_o - 1] as usize, 0);
        for (i, &c) in o.iter().enumerate().rev() {
            if c != u32::MAX {
                self.dau[c as usize] -= 1;
                self.ds[self.dau[c as usize] as usize] = i as u32; // → dau[c] = đầu ô c, ds tăng dần
            }
        }
        self.dau[so_o] = self.ds.len() as u32;
        self.o_dinh = o;
    }

    #[inline]
    fn o_i(&self, p: Vec3) -> [i32; 3] {
        let q = ((p - self.lo) / O_DA).floor();
        [q.x as i32, q.y as i32, q.z as i32]
    }

    #[inline]
    fn o(&self, p: Vec3) -> Option<usize> {
        let i = self.o_i(p);
        (0..3).all(|k| i[k] >= 0 && i[k] < self.n[k]).then(|| ((i[2] * self.n[1] + i[1]) * self.n[0] + i[0]) as usize)
    }

    /// Số đỉnh thân.
    pub fn so_dinh(&self) -> usize {
        self.dinh.len()
    }
}

impl TruongDa {
    /// Đỉnh gần nhất trong các ô |ô − c|∞ ∈ [k0, k1], cắt tỉa ô xa hơn `tot`.
    fn quet(&self, p: Vec3, c: [i32; 3], k0: i32, k1: i32, tot: &mut (f32, u32)) {
        let q = (p - self.lo) / O_DA;
        let kc_o = |i: i32, x: f32| ((i as f32 - x).max(0.0)).max(x - (i + 1) as f32) * O_DA;
        for z in (c[2] - k1).max(0)..=(c[2] + k1).min(self.n[2] - 1) {
            let dz = kc_o(z, q.z);
            for y in (c[1] - k1).max(0)..=(c[1] + k1).min(self.n[1] - 1) {
                let dy = kc_o(y, q.y);
                for x in (c[0] - k1).max(0)..=(c[0] + k1).min(self.n[0] - 1) {
                    if (x - c[0]).abs().max((y - c[1]).abs()).max((z - c[2]).abs()) < k0 {
                        continue;
                    }
                    let dx = kc_o(x, q.x);
                    if dx * dx + dy * dy + dz * dz >= tot.0 {
                        continue;
                    }
                    let o = ((z * self.n[1] + y) * self.n[0] + x) as usize;
                    for &i in &self.ds[self.dau[o] as usize..self.dau[o + 1] as usize] {
                        let d2 = (p - self.dinh[i as usize]).length_squared();
                        if d2 < tot.0 {
                            *tot = (d2, i);
                        }
                    }
                }
            }
        }
    }
}

impl TruongKc for TruongDa {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        if self.n[0] == 0 || !p.is_finite() {
            return (KC_XA, Vec3::Y);
        }
        let c = self.o_i(p);
        let mut tot = (R_TIM * R_TIM, u32::MAX);
        self.quet(p, c, 0, 0, &mut tot); // ô của p trước → cắt tỉa 26 ô kề hiệu quả hơn
        self.quet(p, c, 1, (R_TIM / O_DA).ceil() as i32, &mut tot);
        if tot.1 == u32::MAX {
            return (KC_XA, Vec3::Y);
        }
        let (v, n) = (self.dinh[tot.1 as usize], self.pt[tot.1 as usize]);
        ((p - v).dot(n), n)
    }
}
