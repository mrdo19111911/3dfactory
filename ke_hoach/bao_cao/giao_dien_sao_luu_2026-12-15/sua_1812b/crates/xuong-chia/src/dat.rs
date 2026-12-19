//! Đặt đỉnh mới: trung điểm Hermite trên cạnh mềm (pháp tuyến đầu cạnh từ danh sách tam giác đóng băng),
//! trung điểm thẳng trên cạnh biên / cứng. Dùng chung cho `lap_bang` và `dat_dinh` để hai bên ra cùng từng bit.
use crate::kieu::BangChia;
use glam::Vec3;

/// Chuẩn hoá; tổng bằng 0 hoặc không hữu hạn → `thay`.
pub(crate) fn chuan(s: Vec3, thay: Vec3) -> Vec3 {
    let l = s.length();
    if l.is_finite() && l > 1e-30 { s / l } else { thay }
}

/// Hai lần diện tích × pháp tuyến đơn vị của tam giác (0 nếu chỉ số ngoài phạm vi).
pub(crate) fn tich(pos: &[Vec3], m: &[u32; 3]) -> Vec3 {
    let p = |i: u32| pos.get(i as usize).copied();
    let (Some(a), Some(b), Some(c)) = (p(m[0]), p(m[1]), p(m[2])) else { return Vec3::ZERO };
    (b - a).cross(c - a)
}

/// Điểm giữa cạnh (a, b) với pháp tuyến đặt đỉnh na, nb (0 ⇒ thẳng). Bên gọi truyền (a, b) theo thứ tự cố định.
pub(crate) fn dat_mot(pa: Vec3, pb: Vec3, na: Vec3, nb: Vec3) -> Vec3 {
    let giua = (pa + pb) * 0.5;
    let m = giua - ((pb - pa).dot(na) * na + (pa - pb).dot(nb) * nb) / 8.0;
    if m.is_finite() { m } else { giua }
}

impl BangChia {
    /// Đặt các đỉnh mới của lượt `k` vào `pos` (đã đủ dài); `x` = bộ nhớ tạm cho tích của `tam_dong` lượt đó.
    pub(crate) fn dat_luot(&self, k: usize, pos: &mut [Vec3], x: &mut Vec<Vec3>) {
        let n = self.so_dinh_goc as usize;
        let (v0, t0) = if k == 0 { (n, 0) } else { (self.luot[k - 1][0] as usize, self.luot[k - 1][1] as usize) };
        let (v1, t1) = (self.luot[k][0] as usize, self.luot[k][1] as usize);
        x.clear();
        x.extend(self.tam_dong[t0..t1].iter().map(|m| tich(pos, m)));
        for v in v0..v1 {
            let r = self.han[v] as usize;
            if r != v {
                pos[v] = pos[r];
                continue;
            }
            let i = 2 * (v - n);
            let tong = |j: usize| {
                let ds = &self.ds[self.ds_dau[j] as usize..self.ds_dau[j + 1] as usize];
                chuan(ds.iter().fold(Vec3::ZERO, |s, &f| s + x[f as usize - t0]), Vec3::ZERO)
            };
            let c = self.cha[v - n].map(|c| self.han[c as usize]);
            let (a, b) = (c[0].min(c[1]) as usize, c[0].max(c[1]) as usize);
            pos[v] = dat_mot(pos[a], pos[b], tong(i), tong(i + 1));
        }
    }

    /// Vị trí + pháp tuyến tô bóng cho mọi đỉnh (gốc chép nguyên từng bit, rồi đỉnh mới theo thứ tự `cha`).
    /// `phap` = pháp tuyến tô bóng của lưới gốc. Gọi lại mỗi khi vị trí gốc đổi; không cấp phát `ra_*` nếu đủ chỗ.
    /// Có chia thì cấp phát MỘT mảng tạm (tích pháp tuyến của tam giác đóng băng, ≤ 12 byte × `tam_dong`) mỗi lần gọi.
    /// Đầu vào ngắn hơn `so_dinh_goc` thì phần thiếu coi là 0.
    pub fn dat_dinh(&self, vi_tri: &[Vec3], phap: &[Vec3], ra_vi_tri: &mut Vec<Vec3>, ra_phap: &mut Vec<Vec3>) {
        let n = self.so_dinh_goc as usize;
        let lay = |v: &[Vec3], ra: &mut Vec<Vec3>| {
            ra.clear();
            ra.extend_from_slice(&v[..v.len().min(n)]);
            ra.resize(n, Vec3::ZERO);
        };
        lay(vi_tri, ra_vi_tri);
        lay(phap, ra_phap);
        if self.cha.is_empty() {
            return;
        }
        ra_vi_tri.resize(self.so_dinh(), Vec3::ZERO);
        let mut x = Vec::with_capacity(self.tam_dong.len());
        for k in 0..self.luot.len() {
            self.dat_luot(k, ra_vi_tri, &mut x);
        }
        for &[a, b] in &self.cha {
            let (pa, pb) = (ra_phap[a as usize], ra_phap[b as usize]);
            ra_phap.push(chuan(pa + pb, pa));
        }
    }
}
