//! "THOÁT TRƯỢT" lưới hiển thị vải rộng (vòng 2, `_thu/vai/vong_2/thiet_ke.md` §1) — thay `DayDep::gioi_han` khi
//! `day_dep::TRUOT` bật; xuất phát từ lưới sau thoát + khối cứng.
//! - CỤM: hợp-tìm trên cạnh l0 < `l_ngan` và đỉnh trùng bit → hạt cứng (x_i = gốc_i + t_cụm, w = 1/|cụm|), hình lấy
//!   từ lưới dựng đã co cạnh nội cụm ≤ giới hạn; cụm có đỉnh không hữu hạn đứng yên. Vỏ cứng (`khoi`) KHÔNG cố định
//!   (đo vòng 2: cố định thì giữ nguyên giãn lúc dựng, do_chien 6,3 % > 4,5 % của `gioi_han`).
//! - MẶT TIẾP XÚC (≤ 2/đỉnh): n·(x − s) ≥ khe; đỉnh có kc < khe + `BIEN_GAN` nhận mặt từ kc.
//! - Lặp ≤ `vong`: (a) co cạnh MỘT PHÍA vượt l0·(1 + gioi) theo w, xuôi rồi ngược; (b) cụm vừa dời: chiếu thành
//!   viên lên mặt của nó, tịnh tiến cụm theo véc-tơ sửa dài nhất; (c) mỗi `cap_nhat` vòng truy vấn lại kc đỉnh
//!   đã dời > `DOI_HOI`: n'·n₀ ≥ `cos_thay` thay mặt 0, ≥ 0 đặt mặt 1 (nếp lõm), < 0 BỎ (khoá phía); đỉnh
//!   không mặt mà kc < 0 → chia đôi về vị trí "ngoài" gần nhất đã biết, đặt mặt ở điểm biên; (d) dừng khi hết.
//! - CUỐI: đỉnh còn kc < 0 thật chia đôi về "ngoài" (không có: `day_dep::thoat`), cụm tịnh tiến theo sửa dài nhất.
//!   Tất định: thứ tự chỉ số cố định, một luồng, vòng lặp có trần; bộ nhớ theo khung dùng lại.
use crate::kieu::Vec3;
use xuong_va_cham::kieu::TruongKc;

/// Nhận mặt khi kc < khe + `BIEN_GAN` (m); dời tối thiểu để truy vấn lại (m, mọi đỉnh: không dựa Lipschitz, xem cuối).
const BIEN_GAN: f32 = 1e-3; const DOI_HOI: f32 = 5e-4;
/// Chia đôi đoạn đỉnh – "ngoài"; lượt chiếu luân phiên lên ≤ 2 mặt; dung sai sửa (m) và dung sai tỉ lệ cạnh.
const CHIA_DOI: u32 = 12; const LUOT_CHIEU: usize = 3; const DUNG_SAI: f32 = 1e-6; const DUNG_SAI_CANH: f32 = 1e-5;
/// Số lượt co cạnh nội cụm (cạnh < `l_ngan`) khi đặt hình cụm.
const VONG_TRONG: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoTruot { pub vong: u32, pub cap_nhat: u32, pub gioi: f32, pub khe: f32, pub l_ngan: f32, pub cos_thay: f32 }

impl Default for ThamSoTruot {
    fn default() -> Self { ThamSoTruot { vong: 48, cap_nhat: 8, gioi: 0.045, khe: 0.002, l_ngan: 0.002, cos_thay: 0.5 } }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoTruot { pub vong: u32, pub truy_van: u32, pub canh_vuot_cuoi: u32, pub dinh_sua_cuoi: u32, pub chon_gioi_han: bool }

/// Mặt tiếp xúc: (điểm trên mặt s, pháp tuyến n).
type Mat = (Vec3, Vec3);

#[derive(Clone, Debug, Default)]
pub struct DayTruot {
    ts: ThamSoTruot,
    /// Mã cụm mỗi đỉnh; thành viên cụm dạng CSR (chỉ số tăng).
    cum: Vec<u32>, tv_dau: Vec<u32>, tv: Vec<u32>,
    /// Cạnh giữa hai cụm khác nhau: (a, b, cụm a, cụm b, l0), sắp (a, b) tăng.
    canh: Vec<(u32, u32, u32, u32, f32)>,
    /// Cạnh nội cụm (a, b, l0 > 0) — chỉ để co hình cụm lúc đặt khung.
    canh_trong: Vec<(u32, u32, f32)>,
    // Theo khung: gốc mỗi đỉnh; tịnh tiến/w/đã đổi/vừa dời/sửa cuối mỗi cụm.
    goc: Vec<Vec3>, t: Vec<Vec3>, w: Vec<f32>, doi: Vec<bool>, dong: Vec<bool>, ds_dong: Vec<u32>, sua: Vec<Vec3>,
    // Mỗi đỉnh: mặt, số mặt, vị trí "ngoài" đã biết, vị trí + kc lần truy vấn gần nhất.
    mat: Vec<[Mat; 2]>, so_mat: Vec<u8>, ngoai: Vec<Option<Vec3>>, xq: Vec<Vec3>, dq: Vec<f32>,
}

fn re(c: &mut [u32], mut x: u32) -> u32 {
    while c[x as usize] != x { (c[x as usize], x) = (c[c[x as usize] as usize], c[c[x as usize] as usize]); }
    x
}

fn hop(c: &mut [u32], a: u32, b: u32) {
    let (ra, rb) = (re(c, a), re(c, b));
    c[ra.max(rb) as usize] = ra.min(rb);
}
fn dat<T: Clone>(v: &mut Vec<T>, n: usize, x: T) { (v.clear(), v.resize(n, x)); }
fn dai_hon(a: Vec3, b: Vec3) -> Vec3 { if b.length_squared() > a.length_squared() { b } else { a } }

/// Chiếu `x` lên các nửa không gian `mat` (luân phiên); trả véc-tơ sửa.
fn chieu(mat: &[Mat], khe: f32, x: Vec3) -> Vec3 {
    let mut y = x;
    for _ in 0..LUOT_CHIEU {
        let y0 = y;
        for &(s, n) in mat {
            let v = khe - n.dot(y - s);
            y += if v > DUNG_SAI { n * v } else { Vec3::ZERO };
        }
        if y == y0 { break; }
    }
    y - x
}

impl DayTruot {
    pub fn moi(goc_nghi: &[Vec3], tam: &[[u32; 3]], _khoi: &[Vec<u32>], ts: ThamSoTruot) -> DayTruot {
        let n = goc_nghi.len();
        let l0 = |a: u32, b: u32| goc_nghi[a as usize].distance(goc_nghi[b as usize]);
        let mut e: Vec<(u32, u32)> = tam.iter().flat_map(|t| (0..3).map(move |k| (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3])))).collect();
        (e.sort_unstable(), e.dedup());
        e.retain(|&(a, b)| a != b && (b as usize) < n);
        let mut cha: Vec<u32> = (0..n as u32).collect();
        e.iter().filter(|&&(a, b)| l0(a, b) < ts.l_ngan).for_each(|&(a, b)| hop(&mut cha, a, b));
        let khoa = |i: u32| goc_nghi[i as usize].to_array().map(f32::to_bits);
        let mut id: Vec<u32> = (0..n as u32).collect();
        id.sort_by_key(|&i| (khoa(i), i));
        id.windows(2).filter(|w| khoa(w[0]) == khoa(w[1])).for_each(|w| hop(&mut cha, w[0], w[1]));
        // Mã cụm theo thứ tự đỉnh nhỏ nhất (tất định), rồi CSR thành viên.
        let (mut ma, mut cum, mut so) = (vec![u32::MAX; n], vec![0u32; n], 0usize);
        for i in 0..n {
            let r = re(&mut cha, i as u32) as usize;
            (ma[r], so) = if ma[r] == u32::MAX { (so as u32, so + 1) } else { (ma[r], so) };
            cum[i] = ma[r];
        }
        let mut tv_dau = vec![0u32; so + 1];
        cum.iter().for_each(|&c| tv_dau[c as usize + 1] += 1);
        (0..so).for_each(|c| tv_dau[c + 1] += tv_dau[c]);
        let mut tv: Vec<u32> = (0..n as u32).collect();
        tv.sort_by_key(|&i| (cum[i as usize], i));
        let canh = e.iter().map(|&(a, b)| (a, b, cum[a as usize], cum[b as usize], l0(a, b))).filter(|c| c.2 != c.3 && c.4 > 0.0).collect();
        let canh_trong = e.iter().filter(|&&(a, b)| cum[a as usize] == cum[b as usize] && l0(a, b) > 0.0).map(|&(a, b)| (a, b, l0(a, b))).collect();
        DayTruot { ts, cum, tv_dau, tv, canh, canh_trong, ..Default::default() }
    }

    /// Vị trí hiện tại của đỉnh `i`; dải thành viên của cụm `c` trong `tv`.
    fn x(&self, i: usize) -> Vec3 { self.goc[i] + self.t[self.cum[i] as usize] }
    fn thanh_vien(&self, c: usize) -> std::ops::Range<usize> { self.tv_dau[c] as usize..self.tv_dau[c + 1] as usize }

    /// `truoc` = lưới hiển thị khung trước (vết "ngoài"); sửa `dep` tại chỗ (hình cụm lấy từ chính `dep`).
    pub fn chay(&mut self, dep: &mut [Vec3], truoc: &[Vec3], kc: &dyn TruongKc) -> SoTruot {
        let goc = dep.to_vec();
        self.chay_goc(dep, &goc, &[], truoc, kc)
    }

    /// Như `chay`, hình cụm cứng lấy từ lưới dựng từ proxy `goc` (chưa đẩy); `kc_goc` (rỗng hoặc mỗi đỉnh) = kc tại
    /// `goc` đã tính sẵn, dùng lại cho đỉnh chưa bị dời (bỏ một lượt truy vấn ở tư thế yên).
    pub fn chay_goc(&mut self, dep: &mut [Vec3], goc: &[Vec3], kc_goc: &[(f32, Vec3)], truoc: &[Vec3], kc: &dyn TruongKc) -> SoTruot {
        let mut so = SoTruot::default();
        if dep.len() != self.cum.len() || goc.len() != dep.len() { return so; }
        self.dat_khung(dep, goc);
        self.khoi_mat(dep, (goc, kc_goc), truoc, kc, &mut so);
        for k in 0..self.ts.vong {
            so.vong = k + 1;
            let (vuot, sua) = (self.co_canh(), self.chieu_cum());
            let moi = (k + 1) % self.ts.cap_nhat.max(1) == 0 && self.cap_nhat(kc, &mut so);
            if !vuot && !sua && !moi { break; }
        }
        (0..2).for_each(|_| self.buoc_cuoi(kc, &mut so));
        let he = (1.0 + self.ts.gioi) * (1.0 + self.ts.gioi) * (1.0 + DUNG_SAI_CANH);
        let (w, x) = (&self.w, |i: u32| self.x(i as usize));
        so.canh_vuot_cuoi = self.canh.iter().filter(|c| w[c.2 as usize] + w[c.3 as usize] > 0.0 && x(c.0).distance_squared(x(c.1)) > c.4 * c.4 * he).count() as u32;
        for c in (0..self.t.len()).filter(|&c| self.doi[c]) {
            self.thanh_vien(c).map(|j| self.tv[j] as usize).for_each(|i| dep[i] = self.x(i));
        }
        so
    }

    /// Gốc + tịnh tiến mỗi cụm: cụm một đỉnh / đứng yên giữ đúng `dep`; cụm nhiều đỉnh lấy hình `goc` dời theo độ
    /// dời dài nhất của thành viên (như khối cứng).
    fn dat_khung(&mut self, dep: &[Vec3], goc: &[Vec3]) {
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
    fn khoi_mat(&mut self, vao: &[Vec3], san: (&[Vec3], &[(f32, Vec3)]), truoc: &[Vec3], kc: &dyn TruongKc, so: &mut SoTruot) {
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
    fn co_canh(&mut self) -> bool {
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
    fn chieu_cum(&mut self) -> bool {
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

    /// (c) Truy vấn lại kc đỉnh tự do đã dời > `DOI_HOI` và cập nhật mặt (đầu tệp); trả có mặt đổi.
    fn cap_nhat(&mut self, kc: &dyn TruongKc, so: &mut SoTruot) -> bool {
        let (khe, mut co) = (self.ts.khe, false);
        for i in 0..self.cum.len() {
            let (c, x) = (self.cum[i] as usize, self.x(i));
            if self.w[c] == 0.0 || !(x.distance(self.xq[i]) > DOI_HOI) {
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
    /// sửa dài nhất. Kc đã truy vấn tại đúng vị trí dùng lại. KHÔNG bỏ qua theo Lipschitz: kc của thân tự chồng đổi
    /// dấu đột ngột (đo vòng 2: đỉnh kc +24 mm dời 35 mm thành −34 mm).
    fn buoc_cuoi(&mut self, kc: &dyn TruongKc, so: &mut SoTruot) {
        for i in 0..self.cum.len() {
            let (c, x) = (self.cum[i] as usize, self.x(i));
            if self.w[c] == 0.0 || (x == self.xq[i] && self.dq[i] >= 0.0) {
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
