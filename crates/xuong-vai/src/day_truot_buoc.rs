//! `impl DayTruot` thứ hai (tách từ `day_truot.rs`): đặt khung, khởi mặt, các bước lặp. Dời nguyên văn.
use super::*;

impl DayTruot {
    /// Gốc + tịnh tiến mỗi cụm: cụm một đỉnh / đứng yên giữ đúng `dep`; cụm nhiều đỉnh lấy hình `goc` dời theo độ
    /// dời dài nhất của thành viên (như khối cứng).
    pub(super) fn dat_khung(&mut self, dep: &[Vec3], goc: &[Vec3]) {
        let (n, nc) = (dep.len(), self.tv_dau.len() - 1);
        (self.goc.clear(), self.goc.extend_from_slice(dep), self.ds_dong.clear());
        (dat(&mut self.t, nc, Vec3::ZERO), dat(&mut self.sua, nc, Vec3::ZERO), dat(&mut self.w, nc, 0.0));
        (dat(&mut self.doi, nc, false), dat(&mut self.dong, nc, false), dat(&mut self.so_mat, n, 0));
        (dat(&mut self.mat, n, [(Vec3::ZERO, Vec3::Y); 2]), dat(&mut self.ngoai, n, None));
        (dat(&mut self.xq, n, Vec3::ZERO), dat(&mut self.dq, n, f32::NAN));
        for c in 0..nc {
            let r = self.thanh_vien(c);
            if r.clone().map(|j| self.tv[j] as usize).any(|i| !dep[i].is_finite() || !goc[i].is_finite()) { continue; }
            self.w[c] = 1.0 / r.len() as f32;
            if r.len() > 1 {
                self.t[c] = r.clone().map(|j| self.tv[j] as usize).map(|i| dep[i] - goc[i]).fold(Vec3::ZERO, dai_hon);
                r.map(|j| self.tv[j] as usize).for_each(|i| self.goc[i] = goc[i]);
                self.doi[c] = true;
            }
        }
        let (he, m) = ((1.0 + self.ts.gioi) * (1.0 + self.ts.gioi), self.canh_trong.len());
        for _ in 0..VONG_TRONG {
            let mut vuot = false;
            for k in (0..m).chain((0..m).rev()) {
                let (a, b, lim2) = (self.canh_trong[k].0 as usize, self.canh_trong[k].1 as usize, self.canh_trong[k].2.powi(2) * he);
                let d = self.goc[a] - self.goc[b];
                if self.w[self.cum[a] as usize] > 0.0 && d.length_squared() > lim2 * (1.0 + DUNG_SAI_CANH) {
                    let s = d * (0.5 * (1.0 - lim2.sqrt() / d.length()));
                    (self.goc[a], self.goc[b], vuot) = (self.goc[a] - s, self.goc[b] + s, true);
                }
            }
            if !vuot { break; }
        }
    }

    /// Kc ban đầu đỉnh tự do: mặt 0 nếu gần; "ngoài" = nó / `vao` / `truoc` (cái đầu kc ≥ 0); mọi cụm chiếu vòng đầu.
    pub(super) fn khoi_mat(&mut self, vao: &[Vec3], san: (&[Vec3], &[(f32, Vec3)]), truoc: &[Vec3], kc: &dyn TruongKc, so: &mut SoTruot) {
        (0..self.t.len()).for_each(|c| self.danh_dong(c));
        for i in 0..self.cum.len() {
            if self.w[self.cum[i] as usize] == 0.0 { continue; }
            let x = self.x(i);
            let co_san = san.1.len() == vao.len() && x == san.0[i] && x == vao[i];
            let (d, n) = if co_san { san.1[i] } else { so.truy_van += 1; kc.kc(x) };
            (self.xq[i], self.dq[i]) = (x, d);
            if !(d.is_finite() && n.is_finite()) { continue; }
            if d >= 0.0 {
                self.ngoai[i] = Some(x);
                if d < self.ts.khe + BIEN_GAN {
                    (self.mat[i][0], self.so_mat[i]) = ((x - n * d, n), 1);
                }
            } else {
                let ung = [Some(vao[i]), truoc.get(i).copied().filter(|_| truoc.len() == vao.len())];
                self.ngoai[i] = ung.into_iter().flatten().filter(|c| c.is_finite()).find(|&c| (so.truy_van += 1, kc.kc(c).0 >= 0.0).1);
                self.mat_tu_ngoai(i, x, kc, so);
            }
        }
    }

    /// Đỉnh `i` ở `x` trong thân, có "ngoài": chia đôi về đó, đặt mặt 0 ở điểm biên (n hướng về "ngoài"), trả điểm biên.
    fn mat_tu_ngoai(&mut self, i: usize, x: Vec3, kc: &dyn TruongKc, so: &mut SoTruot) -> Option<Vec3> {
        let o = self.ngoai[i]?;
        let (mut a, mut b) = (x, o);
        for _ in 0..CHIA_DOI {
            let m = (a + b) * 0.5;
            if kc.kc(m).0 < 0.0 { a = m } else { b = m }
        }
        let (d, mut n) = kc.kc(b);
        so.truy_van += CHIA_DOI + 1;
        if !(d.is_finite() && n.is_finite()) || n.dot(o - b) < 0.0 {
            n = (o - b).normalize_or_zero();
        }
        if n != Vec3::ZERO { (self.mat[i][0], self.so_mat[i]) = ((b - n * d.clamp(0.0, 1.0), n), 1); }
        Some(b)
    }

    fn danh_dong(&mut self, c: usize) {
        if self.w[c] > 0.0 && !std::mem::replace(&mut self.dong[c], true) { self.ds_dong.push(c as u32); }
    }

    /// (a) Co cạnh vượt một phía theo w, xuôi rồi ngược; trả có cạnh vượt.
    pub(super) fn co_canh(&mut self) -> bool {
        let (he, m, mut vuot) = ((1.0 + self.ts.gioi) * (1.0 + self.ts.gioi), self.canh.len(), false);
        for k in (0..m).chain((0..m).rev()) {
            let (a, b, ca, cb, l0) = self.canh[k];
            let (ca, cb) = (ca as usize, cb as usize);
            let (wa, wb, d) = (self.w[ca], self.w[cb], self.x(a as usize) - self.x(b as usize));
            let (l2, lim2) = (d.length_squared(), l0 * l0 * he);
            if l2 > lim2 * (1.0 + DUNG_SAI_CANH) && wa + wb > 0.0 && l2.is_finite() {
                let l = l2.sqrt();
                let s = d * ((l - lim2.sqrt()) / (l * (wa + wb)));
                (self.t[ca], self.t[cb], vuot) = (self.t[ca] - s * wa, self.t[cb] + s * wb, true);
                (self.doi[ca], self.doi[cb]) = (self.doi[ca] || wa > 0.0, self.doi[cb] || wb > 0.0);
                (self.danh_dong(ca), self.danh_dong(cb));
            }
        }
        vuot
    }

    /// (b) Mỗi cụm vừa dời: tịnh tiến theo véc-tơ chiếu dài nhất của thành viên; trả có sửa.
    pub(super) fn chieu_cum(&mut self) -> bool {
        let mut co = false;
        for k in 0..self.ds_dong.len() {
            let c = self.ds_dong[k] as usize;
            self.dong[c] = false;
            let s = self.thanh_vien(c).map(|j| self.tv[j] as usize).filter(|&i| self.so_mat[i] > 0)
                .map(|i| chieu(&self.mat[i][..self.so_mat[i] as usize], self.ts.khe, self.x(i))).fold(Vec3::ZERO, dai_hon);
            if s != Vec3::ZERO { (self.t[c], self.doi[c], co) = (self.t[c] + s, true, true); }
        }
        self.ds_dong.clear();
        co
    }

    /// Cận dưới của kc tại `x` từ lần truy vấn gần nhất của đỉnh `i` (âm nếu trường không có `TruongKc::lip`).
    fn can_duoi(&self, i: usize, x: Vec3, kc: &dyn TruongKc) -> f32 {
        self.dq[i].min(kc.lip()) - x.distance(self.xq[i]) - 1e-5
    }

    /// (c) Truy vấn lại kc đỉnh tự do đã dời > `DOI_HOI` và cập nhật mặt (đầu tệp); trả có mặt đổi.
    pub(super) fn cap_nhat(&mut self, kc: &dyn TruongKc, so: &mut SoTruot) -> bool {
        let (khe, mut co) = (self.ts.khe, false);
        for i in 0..self.cum.len() {
            let (c, x) = (self.cum[i] as usize, self.x(i));
            if self.w[c] == 0.0 || !(x.distance(self.xq[i]) > DOI_HOI) {
                continue;
            }
            // Không mặt, cận dưới Lipschitz đã đủ xa: kc thật chỉ làm đúng hai việc dưới → khỏi truy vấn.
            let can = self.can_duoi(i, x, kc);
            if self.so_mat[i] == 0 && can >= khe + BIEN_GAN {
                (self.xq[i], self.dq[i], self.ngoai[i]) = (x, can, Some(x));
                continue;
            }
            let (d, n) = kc.kc(x);
            (self.xq[i], self.dq[i], so.truy_van) = (x, d, so.truy_van + 1);
            if !(d.is_finite() && n.is_finite()) { continue; }
            if d >= 0.0 { self.ngoai[i] = Some(x); }
            let (m, cu) = ((x - n * d, n), (self.so_mat[i], self.mat[i]));
            let cs = n.dot(self.mat[i][0].1);
            match self.so_mat[i] {
                0 if d >= 0.0 && d < khe + BIEN_GAN => (self.mat[i][0], self.so_mat[i]) = (m, 1),
                0 if d < 0.0 => _ = self.mat_tu_ngoai(i, x, kc, so),
                0 => {}
                _ if cs >= self.ts.cos_thay => self.mat[i][0] = m,
                _ if cs >= 0.0 => (self.mat[i][1], self.so_mat[i]) = (m, 2),
                _ => {}
            }
            if (self.so_mat[i], self.mat[i]) != cu {
                (self.danh_dong(c), co = true);
            }
        }
        co
    }

    /// Bước cuối: đỉnh tự do còn kc < 0 thật → chia đôi về "ngoài" (không có: `day_dep::thoat`); cụm tịnh tiến theo
    /// sửa dài nhất. Kc đã truy vấn tại đúng vị trí dùng lại. Chỉ bỏ qua theo Lipschitz khi trường có `lip`: kc của thân
    /// tự chồng (`KcHop`) đổi dấu đột ngột (đo vòng 2: đỉnh kc +24 mm dời 35 mm thành −34 mm).
    pub(super) fn buoc_cuoi(&mut self, kc: &dyn TruongKc, so: &mut SoTruot) {
        for i in 0..self.cum.len() {
            let (c, x) = (self.cum[i] as usize, self.x(i));
            if self.w[c] == 0.0 || (x == self.xq[i] && self.dq[i] >= 0.0) || self.can_duoi(i, x, kc) >= 0.0 {
                continue;
            }
            let d = if x == self.xq[i] { self.dq[i] } else { so.truy_van += 1; kc.kc(x).0 };
            if d < 0.0 {
                so.dinh_sua_cuoi += 1;
                let q = self.mat_tu_ngoai(i, x, kc, so).unwrap_or_else(|| crate::day_dep::thoat(kc, x));
                self.sua[c] = dai_hon(self.sua[c], q - x);
            }
        }
        for c in 0..self.t.len() {
            if self.sua[c] != Vec3::ZERO { (self.t[c], self.doi[c], self.sua[c]) = (self.t[c] + self.sua[c], true, Vec3::ZERO); }
        }
    }
}
