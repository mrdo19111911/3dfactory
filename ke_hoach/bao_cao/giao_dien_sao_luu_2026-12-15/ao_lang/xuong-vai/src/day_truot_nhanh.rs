//! `chay_goc_nhanh`: `DayTruot::chay_goc` với bước co cạnh (a) bỏ phép thử chắc chắn rỗng — cùng số vòng + dung sai thì KẾT QUẢ TRÙNG BIT. Phép thử
//! cạnh (a, b, cụm ca, cb) chỉ phụ thuộc gốc (cố định trong lượt chạy) và tịnh tiến t[ca], t[cb]: cạnh chỉ thử lại khi
//! một cụm của nó đổi t (co cạnh hoặc chiếu cụm) — bitset ứng viên theo thứ tự cạnh, kề cụm → cạnh. ĐO 2026-12-16: trượt chạy đủ 48 vòng ở squat/đi bộ
//! (2–7 ms/khung), mỗi vòng thử lại mọi cạnh.
use super::*;

/// Ứng viên cạnh (bitset theo thứ tự cạnh) + kề cụm → cạnh (CSR, dựng một lần cho `DayTruot`).
#[derive(Clone, Debug, Default)]
pub(super) struct UngVien {
    bit: Vec<u64>,
    dau: Vec<u32>,
    ke: Vec<u32>,
}

impl UngVien {
    fn moi(so_cum: usize, canh: &[(u32, u32, u32, u32, f32)]) -> UngVien {
        let mut dau = vec![0u32; so_cum + 1];
        canh.iter().for_each(|c| (dau[c.2 as usize + 1] += 1, dau[c.3 as usize + 1] += 1).1);
        (0..so_cum).for_each(|c| dau[c + 1] += dau[c]);
        let mut ke = vec![0u32; dau[so_cum] as usize];
        let mut vt: Vec<u32> = dau[..so_cum].to_vec();
        for (k, c) in canh.iter().enumerate() {
            for cc in [c.2 as usize, c.3 as usize] {
                (ke[vt[cc] as usize] = k as u32, vt[cc] += 1);
            }
        }
        UngVien { bit: Vec::new(), dau, ke }
    }
    /// Mọi cạnh (`so`) là ứng viên.
    fn danh_het(&mut self, so: usize) {
        dat(&mut self.bit, so.div_ceil(64), !0);
        if let Some(c) = self.bit.last_mut().filter(|_| so % 64 != 0) {
            *c = (1u64 << (so % 64)) - 1;
        }
    }
    fn danh(&mut self, c: usize) {
        for &k in &self.ke[self.dau[c] as usize..self.dau[c + 1] as usize] {
            self.bit[k as usize / 64] |= 1u64 << (k % 64);
        }
    }
}

impl DayTruot {
    /// Như `chay_goc`; `bot` = (số vòng, dung sai tỉ lệ cạnh) thay cho mức của `chay_goc` (None → trùng bit).
    pub fn chay_goc_nhanh(&mut self, dep: &mut [Vec3], goc: &[Vec3], kc_goc: &[(f32, Vec3)], truoc: &[Vec3], kc: &dyn TruongKc, bot: Option<(u32, f32)>) -> SoTruot {
        let mut so = SoTruot::default();
        if dep.len() != self.cum.len() || goc.len() != dep.len() { return so; }
        self.dat_khung(dep, goc);
        self.khoi_mat(dep, (goc, kc_goc), truoc, kc, &mut so);
        let mut uv = std::mem::take(&mut self.uv);
        if uv.dau.is_empty() {
            uv = UngVien::moi(self.t.len(), &self.canh);
        }
        uv.danh_het(self.canh.len());
        let mut t_cu: Vec<(u32, Vec3)> = Vec::new();
        let (vong, ds) = bot.unwrap_or((self.ts.vong, DUNG_SAI_CANH));
        for k in 0..vong {
            so.vong = k + 1;
            let vuot = self.co_canh_nhanh(&mut uv, ds);
            // Cụm sắp chiếu (`ds_dong`): t đổi → đánh dấu cạnh của chúng.
            t_cu.clear();
            t_cu.extend(self.ds_dong.iter().map(|&c| (c, self.t[c as usize])));
            let sua = self.chieu_cum();
            t_cu.iter().filter(|(c, t)| self.t[*c as usize].to_array().map(f32::to_bits) != t.to_array().map(f32::to_bits)).for_each(|&(c, _)| uv.danh(c as usize));
            let moi = (k + 1) % self.ts.cap_nhat.max(1) == 0 && self.cap_nhat(kc, &mut so);
            if !vuot && !sua && !moi { break; }
        }
        self.uv = uv;
        (0..2).for_each(|_| self.buoc_cuoi(kc, &mut so));
        let he = (1.0 + self.ts.gioi) * (1.0 + self.ts.gioi) * (1.0 + DUNG_SAI_CANH);
        let (w, x) = (&self.w, |i: u32| self.x(i as usize));
        so.canh_vuot_cuoi = self.canh.iter().filter(|c| w[c.2 as usize] + w[c.3 as usize] > 0.0 && x(c.0).distance_squared(x(c.1)) > c.4 * c.4 * he).count() as u32;
        for c in (0..self.t.len()).filter(|&c| self.doi[c]) {
            self.thanh_vien(c).map(|j| self.tv[j] as usize).for_each(|i| dep[i] = self.x(i));
        }
        so
    }

    /// Như `co_canh`, chỉ thử cạnh ứng viên (một cụm của nó đổi t từ lần thử trước); bitset xuôi rồi ngược, cạnh vừa
    /// được đánh dấu sau vị trí hiện tại trong cùng lượt vẫn được thử như bản gốc.
    fn co_canh_nhanh(&mut self, uv: &mut UngVien, ds: f32) -> bool {
        let mut vuot = false;
        let so_tu = uv.bit.len();
        for w in 0..so_tu {
            let mut tu = 0u32;
            while tu < 64 {
                let bits = uv.bit[w] & (!0u64 << tu);
                if bits == 0 { break; }
                let b = bits.trailing_zeros();
                vuot |= self.thu_canh(uv, w * 64 + b as usize, ds);
                tu = b + 1;
            }
        }
        for w in (0..so_tu).rev() {
            let mut den = 64u32;
            while den > 0 {
                let bits = uv.bit[w] & (!0u64 >> (64 - den));
                if bits == 0 { break; }
                let b = 63 - bits.leading_zeros();
                vuot |= self.thu_canh(uv, w * 64 + b as usize, ds);
                den = b;
            }
        }
        vuot
    }

    /// Thử (và chiếu) cạnh k như một bước của `co_canh`; xoá cờ, chiếu được → đánh dấu cạnh của hai cụm.
    fn thu_canh(&mut self, uv: &mut UngVien, k: usize, ds: f32) -> bool {
        uv.bit[k / 64] &= !(1u64 << (k % 64));
        let he = (1.0 + self.ts.gioi) * (1.0 + self.ts.gioi);
        let (a, b, ca, cb, l0) = self.canh[k];
        let (ca, cb) = (ca as usize, cb as usize);
        let (wa, wb, d) = (self.w[ca], self.w[cb], self.x(a as usize) - self.x(b as usize));
        let (l2, lim2) = (d.length_squared(), l0 * l0 * he);
        if !(l2 > lim2 * (1.0 + ds) && wa + wb > 0.0 && l2.is_finite()) {
            return false;
        }
        let l = l2.sqrt();
        let s = d * ((l - lim2.sqrt()) / (l * (wa + wb)));
        (self.t[ca], self.t[cb]) = (self.t[ca] - s * wa, self.t[cb] + s * wb);
        (self.doi[ca], self.doi[cb]) = (self.doi[ca] || wa > 0.0, self.doi[cb] || wb > 0.0);
        for c in [ca, cb] {
            if self.w[c] > 0.0 && !std::mem::replace(&mut self.dong[c], true) { self.ds_dong.push(c as u32); }
            uv.danh(c);
        }
        true
    }
}
