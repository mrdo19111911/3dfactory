//! Mô hình chuyển động NGẪU NHIÊN TỔNG QUÁT cho luật cắt k (không dùng tư thế chuẩn nào), chỉ đọc khung nghỉ.
//! Mỗi "nguồn" g = một xương CHÍNH hoặc XOẮN; trong mẫu s mỗi nguồn xoay với xác suất `ti_le_hoat` (cả thân một
//! tư thế chung cho mọi đỉnh), ghép theo cây: M_b = G_gốc ⋯ G_b:
//! - g chính: quanh đầu g, trục đều trên mặt cầu, góc đều trong [`goc`/2, `goc`]; g xoắn: quanh trục dọc của g;
//! - xương phụ (sửa/mặt/mềm) có xương "dẫn" = g (g là xương chính anh em, cùng cha, đầu trùng đầu nó
//!   ≤ `TRUNG_DAU`·dài cha — tức nó là xương sửa ở khớp của g): xoay một phần f phép xoay của g quanh đầu nó,
//!   f = f_họ ± `lech_f` (f_họ đều trong [0, 1], chung cho cả họ trong một mẫu), rồi dời dọc trục nó đều trong
//!   ±`doi`·dài (múi sửa khớp dời theo bán kính chi = dài của nó).
//! Số ngẫu nhiên lấy từ hàm băm (hạt, mẫu, xương, kênh) → tất định, không phụ thuộc thứ tự đỉnh hay số luồng.
//!
//! Kèm `uoc_dinh`: ước vị trí đỉnh chỉ từ hàng trọng số (luật không có toạ độ đỉnh): điểm cực tiểu
//! Σ w_j · khoảng_cách²(p, đoạn xương j) (lặp điểm gần nhất).

use crate::song_song::chia_chay;
use glam::{DQuat, DVec3};
use xuong_kieu::khung::LopXuong;
use xuong_kieu::kieu::BoKhung;

/// Ngưỡng "đầu trùng" của xương phụ với xương dẫn, theo tỉ lệ độ dài xương cha.
const TRUNG_DAU: f64 = 0.05;

/// Số giả ngẫu nhiên trong [0, 1) từ băm splitmix64 của (hạt, a, b, kênh).
fn ngau(hat: u64, a: usize, b: usize, kenh: u64) -> f64 {
    let mut z = hat ^ (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ kenh.wrapping_mul(0x1656_67B1_9E37_79F9);
    for _ in 0..2 {
        z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
    }
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// Khung rút gọn + tham số mô hình.
pub(crate) struct MoHinh {
    cha: Vec<Option<usize>>,
    dau: Vec<DVec3>,
    duoi: Vec<DVec3>,
    truc: Vec<DVec3>,
    dai: Vec<f64>,
    lop: Vec<LopXuong>,
    dan: Vec<Option<usize>>,
    ch: super::CauHinh,
    /// Bảng tính sẵn theo (mẫu s, xương g) ở chỉ số s·n + g: phép xoay của g nếu g đang xoay (cùng giá trị `hoat` +
    /// `xoay`, chỉ tính một lần thay vì mỗi hàng/điểm dò); `phu[s·n + b]` = (phép xoay một phần f, độ dời dọc trục)
    /// của xương phụ b nếu xương dẫn đang xoay.
    quay: Vec<Option<DQuat>>,
    phu: Vec<Option<(DQuat, DVec3)>>,
}

impl MoHinh {
    pub(crate) fn moi(khung: &BoKhung, ch: &super::CauHinh) -> MoHinh {
        let n = khung.so_xuong();
        let dau: Vec<DVec3> = (0..n).map(|i| khung.dau(i).as_dvec3()).collect();
        let dan = (0..n)
            .map(|h| {
                let x = &khung.xuong[h];
                if x.lop == LopXuong::Chinh || x.lop == LopXuong::Xoan {
                    return None;
                }
                let c = x.cha?;
                let tran = TRUNG_DAU * (khung.xuong[c].dai as f64).max(1e-6);
                (0..n)
                    .filter(|&d| d != h && khung.xuong[d].cha == Some(c) && khung.xuong[d].lop == LopXuong::Chinh)
                    .map(|d| (dau[d].distance(dau[h]), d))
                    .filter(|&(kc, _)| kc <= tran)
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .map(|(_, d)| d)
            })
            .collect();
        let mut mh = MoHinh {
            quay: Vec::new(),
            phu: Vec::new(),
            cha: khung.xuong.iter().map(|x| x.cha).collect(),
            duoi: (0..n).map(|i| khung.duoi(i).as_dvec3()).collect(),
            truc: khung.xuong.iter().map(|x| x.nghi.y_axis.truncate().as_dvec3().normalize_or_zero()).collect(),
            dai: khung.xuong.iter().map(|x| x.dai as f64).collect(),
            lop: khung.xuong.iter().map(|x| x.lop).collect(),
            dau,
            dan,
            ch: *ch,
        };
        mh.dung_bang();
        mh
    }

    /// Dựng `quay`/`phu` cho mọi mẫu (đa luồng theo mẫu; mỗi mẫu độc lập → kết quả không đổi theo số luồng).
    fn dung_bang(&mut self) {
        let (n, ns) = (self.cha.len(), self.ch.so_mau);
        let mut bang: Vec<(Vec<Option<DQuat>>, Vec<Option<(DQuat, DVec3)>>)> = vec![(Vec::new(), Vec::new()); ns];
        let luong = if n * ns >= 4096 { std::thread::available_parallelism().map_or(1, |k| k.get()).min(16) } else { 1 };
        let me = &*self;
        chia_chay(&mut bang, luong, |dau, khoi| {
            for (o, r) in khoi.iter_mut().enumerate() {
                let s = dau + o;
                r.0 = (0..n).map(|g| me.hoat(g, s).then(|| me.xoay(g, s))).collect();
                r.1 = (0..n)
                    .map(|b| {
                        let d = me.dan[b].filter(|&d| me.hoat(d, s))?;
                        let h = me.ch.hat;
                        let f = (ngau(h, s, d, 5) + me.ch.lech_f * (2.0 * ngau(h, s, b, 6) - 1.0)).clamp(0.0, 1.0);
                        let dich = me.ch.doi * me.dai[b] * (2.0 * ngau(h, s, b, 7) - 1.0);
                        Some((DQuat::IDENTITY.slerp(me.xoay(d, s), f), me.truc[b] * dich))
                    })
                    .collect();
            }
        });
        self.quay = bang.iter().flat_map(|b| b.0.iter().copied()).collect();
        self.phu = bang.iter().flat_map(|b| b.1.iter().copied()).collect();
    }

    /// Nguồn (xương chính/xoắn) `g` có xoay trong mẫu `s` không (xác suất `ti_le_hoat`).
    fn hoat(&self, g: usize, s: usize) -> bool {
        matches!(self.lop[g], LopXuong::Chinh | LopXuong::Xoan) && ngau(self.ch.hat, s, g, 8) < self.ch.ti_le_hoat
    }

    /// Phép xoay thế giới (hệ nghỉ) của nguồn `g` ở mẫu `s`.
    fn xoay(&self, g: usize, s: usize) -> DQuat {
        let h = self.ch.hat;
        let goc = self.ch.goc * (0.5 + 0.5 * ngau(h, s, g, 1));
        if self.lop[g] == LopXuong::Xoan {
            let dau = if ngau(h, s, g, 2) < 0.5 { -1.0 } else { 1.0 };
            return DQuat::from_axis_angle(self.truc[g], dau * goc);
        }
        let z = 2.0 * ngau(h, s, g, 3) - 1.0;
        let t = std::f64::consts::TAU * ngau(h, s, g, 4);
        let r = (1.0 - z * z).max(0.0).sqrt();
        DQuat::from_axis_angle(DVec3::new(r * t.cos(), r * t.sin(), z), goc)
    }

    /// Vị trí điểm nghỉ `p` theo xương `b` ở mẫu `s`: M_b = G_gốc ⋯ G_b (mỗi G = xoay nguồn quanh đầu nghỉ của
    /// nó, hệ nghỉ) → áp từ xương sâu nhất lên gốc. Xương phụ có xương dẫn d đang xoay: trước hết xoay một phần
    /// f phép xoay của d quanh đầu nó + dời dọc trục, rồi tới chuỗi cha.
    fn diem(&self, s: usize, b: usize, mut p: DVec3) -> DVec3 {
        let n = self.cha.len();
        if b >= n {
            return p;
        }
        let (quay, phu) = (&self.quay[s * n..(s + 1) * n], &self.phu[s * n..(s + 1) * n]);
        let mut x = Some(b);
        if let Some((qf, dich)) = phu[b] {
            p = self.dau[b] + qf * (p - self.dau[b] + dich);
            x = self.cha[b];
        }
        while let Some(g) = x {
            if let Some(q) = quay[g] {
                p = self.dau[g] + q * (p - self.dau[g]);
            }
            x = self.cha[g].filter(|&c| c < g);
        }
        p
    }

    /// Ma trận Q_s (m × m) cho từng mẫu, PHẲNG nối tiếp (mẫu s ở [s·m², (s+1)·m²), hàng-chính):
    /// Q_ij = Σ_dò tr·(P_i − c)·(P_j − c), c = Σ w_j P_j. `do_` = (điểm, trọng số).
    pub(crate) fn q_mau(&self, xs: &[u32], ws: &[f64], do_: &[(DVec3, f64)]) -> Vec<f64> {
        let m = xs.len();
        let mut v = vec![DVec3::ZERO; m];
        let mut ra = vec![0.0f64; self.ch.so_mau * m * m];
        for (s, q) in ra.chunks_exact_mut((m * m).max(1)).enumerate().take(self.ch.so_mau) {
            for &(p, tr) in do_ {
                for (j, &b) in xs.iter().enumerate() {
                    v[j] = self.diem(s, b as usize, p);
                }
                let c: DVec3 = v.iter().zip(ws).map(|(a, &w)| *a * w).sum();
                for i in 0..m {
                    let vi = v[i] - c;
                    for j in i..m {
                        q[i * m + j] += tr * vi.dot(v[j] - c);
                    }
                }
            }
            for i in 0..m {
                for j in 0..i {
                    q[i * m + j] = q[j * m + i];
                }
            }
        }
        ra
    }

    /// Ước vị trí đỉnh từ hàng (xem đầu file). Xương ngoài khung bị bỏ qua; không còn xương nào → gốc toạ độ.
    pub(crate) fn uoc_dinh(&self, xs: &[u32], ws: &[f64]) -> DVec3 {
        let n = self.cha.len();
        let doan: Vec<(DVec3, DVec3, f64)> =
            xs.iter().zip(ws).filter(|(&x, _)| (x as usize) < n).map(|(&x, &w)| (self.dau[x as usize], self.duoi[x as usize], w)).collect();
        let tong: f64 = doan.iter().map(|d| d.2).sum();
        if tong <= 0.0 {
            return DVec3::ZERO;
        }
        let mut p = doan.iter().map(|(a, b, w)| (*a + *b) * 0.5 * *w).sum::<DVec3>() / tong;
        for _ in 0..16 {
            p = doan.iter().map(|(a, b, w)| gan_nhat(*a, *b, p) * *w).sum::<DVec3>() / tong;
        }
        p
    }

    /// Cỡ khung: cạnh dài nhất hộp bao mọi đầu/đuôi xương (m); rỗng → 1.
    pub(crate) fn co(&self) -> f64 {
        let (mut lo, mut hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
        for p in self.dau.iter().chain(&self.duoi) {
            lo = lo.min(*p);
            hi = hi.max(*p);
        }
        if self.dau.is_empty() { 1.0 } else { (hi - lo).max_element().max(1e-6) }
    }
}

/// Điểm gần `p` nhất trên đoạn [a, b].
fn gan_nhat(a: DVec3, b: DVec3, p: DVec3) -> DVec3 {
    let ab = b - a;
    let l2 = ab.length_squared();
    if l2 <= 0.0 {
        return a;
    }
    a + ab * ((p - a).dot(ab) / l2).clamp(0.0, 1.0)
}
