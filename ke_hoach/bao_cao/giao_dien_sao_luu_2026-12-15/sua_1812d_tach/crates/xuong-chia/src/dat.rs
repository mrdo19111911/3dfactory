//! Đặt đỉnh mới: trung điểm Hermite trên cạnh mềm (pháp tuyến đầu cạnh từ danh sách tam giác đóng băng),
//! trung điểm thẳng trên cạnh biên / cứng. Dùng chung cho `lap_bang` và `dat_dinh` để hai bên ra cùng từng bit.
use crate::han::KHONG;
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
    /// Đặt các đỉnh mới của lượt `k` vào `pos` (đã đủ dài); `x[x0..]` = bộ nhớ tạm (tích của `tam_dong` rồi pháp
    /// tuyến đặt đỉnh của từng danh sách, lượt đó). Mỗi đỉnh mới tính từ hai cha THẬT của nó (không qua đỉnh đại
    /// diện: hai tấm chỉ chạm nhau lúc lập bảng thì ở tư thế khác vẫn tách đúng); hai đầu xếp theo id đã hàn, danh
    /// sách dùng chung trên cạnh đã hàn, nên hai bên đường may thật (cha trùng từng bit) trùng từng bit.
    pub(crate) fn dat_luot(&self, k: usize, pos: &mut [Vec3], x: &mut Vec<Vec3>, x0: usize) {
        let n = self.so_dinh_goc as usize;
        let truoc = if k == 0 { [n as u32, 0, 0] } else { self.luot[k - 1] };
        let ([v0, t0, l0], [v1, t1, l1]) = (truoc.map(|i| i as usize), self.luot[k].map(|i| i as usize));
        x.truncate(x0);
        x.extend(self.tam_dong[t0..t1].iter().map(|m| tich(pos, m)));
        for j in l0..l1 {
            let ds = &self.ds[self.ds_dau[j] as usize..self.ds_dau[j + 1] as usize];
            let s = ds.iter().fold(Vec3::ZERO, |s, &f| s + x[x0 + f as usize - t0]);
            x.push(chuan(s, Vec3::ZERO));
        }
        let y = &x[x0 + t1 - t0..];
        let phap = |j: u32| if j == KHONG { Vec3::ZERO } else { y[j as usize - l0] };
        for v in v0..v1 {
            let [a, b] = self.cha[v - n].map(|c| c as usize);
            let (a, b) = if self.han[a] < self.han[b] { (a, b) } else { (b, a) };
            pos[v] = dat_mot(pos[a], pos[b], phap(self.ds_cua[2 * (v - n)]), phap(self.ds_cua[2 * (v - n) + 1]));
        }
    }

    /// Vị trí + pháp tuyến tô bóng cho mọi đỉnh (gốc chép nguyên từng bit, rồi đỉnh mới theo thứ tự `cha`).
    /// `phap` = pháp tuyến tô bóng của lưới gốc. Gọi lại mỗi khi vị trí gốc đổi; không cấp phát `ra_*` nếu đủ chỗ.
    /// Bộ nhớ tạm (pháp tuyến đặt đỉnh của một lượt) mượn phần đuôi của `ra_phap`.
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
        for k in 0..self.luot.len() {
            self.dat_luot(k, ra_vi_tri, ra_phap, n);
        }
        ra_phap.truncate(n);
        for &[a, b] in &self.cha {
            let (pa, pb) = (ra_phap[a as usize], ra_phap[b as usize]);
            ra_phap.push(chuan(pa + pb, pa));
        }
    }
}
