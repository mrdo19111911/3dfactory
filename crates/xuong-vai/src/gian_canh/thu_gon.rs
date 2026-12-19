use super::*;

impl Gop {
    /// Hình học của mọi tam giác còn lại quanh a, b sau khi gộp (a, b → s tại `dich`; r bị bỏ): không lật/gập,
    /// cạnh mới ≤ l_max (hoặc không dài hơn cũ), chất lượng ≥ q_min.
    pub(super) fn hinh_hop_le(&self, (a, b): (u32, u32), (s, r): (u32, u32), dich: Vec3, chung: &[u32], l_max: f32, q_min: f32) -> bool {
        let (ua, ub) = (a as usize, b as usize);
        for &t in self.vt[ua].iter().chain(&self.vt[ub]) {
            if chung.contains(&t) {
                continue;
            }
            let cu = self.tam[t as usize].map(|i| self.p[i as usize]);
            let moi = self.tam[t as usize].map(|i| if i == a || i == b { dich } else { self.p[i as usize] });
            let (nc, nm) = ((cu[1] - cu[0]).cross(cu[2] - cu[0]), (moi[1] - moi[0]).cross(moi[2] - moi[0]));
            let lon = (0..3).map(|k| (moi[(k + 1) % 3] - moi[k]).length()).fold(0.0f32, f32::max);
            let lon_cu = (0..3).map(|k| (cu[(k + 1) % 3] - cu[k]).length()).fold(0.0f32, f32::max);
            let nmu = nm.normalize_or_zero();
            // Gập so với mặt gốc: tam giác đang thuận chiều pháp tuyến gốc mà sau gộp ngược chiều.
            let goc_n = self.tam[t as usize].iter().fold(Vec3::ZERO, |a, &i| a + self.n0[if i == r { s } else { i } as usize]);
            let gap = nmu.dot(goc_n) <= 0.0 && (self.nghiem || nc.dot(goc_n) > 0.0);
            let lat = gap || (nc.length_squared() > 0.0 && nmu.dot(nc.normalize()) <= COS_LAT);
            if lat || (lon > l_max && lon > lon_cu) || chat_luong_q(moi[0], moi[1], moi[2]) < q_min {
                return false;
            }
        }
        true
    }

    /// Áp dụng gộp r vào s tại `dich`: bỏ các tam giác `chung` (đỉnh đối `doi`), chuyển tam giác của r sang s.
    pub(super) fn ap_gop(&mut self, (s, r): (u32, u32), dich: Vec3, chung: &[u32], doi: &[u32]) {
        for (&t, &c) in chung.iter().zip(doi) {
            self.song_tam[t as usize] = false;
            self.vt[c as usize].retain(|&x| x != t);
        }
        let mut vr = std::mem::take(&mut self.vt[r as usize]);
        vr.retain(|t| !chung.contains(t));
        for &t in &vr {
            self.tam[t as usize].iter_mut().filter(|x| **x == r).for_each(|x| *x = s);
        }
        let vs = &mut self.vt[s as usize];
        vs.retain(|t| !chung.contains(t));
        vs.extend(vr);
        vs.sort_unstable();
        vs.dedup();
        self.p[s as usize] = dich;
        self.bien[s as usize] |= self.bien[r as usize];
        self.goc[s as usize] |= self.goc[r as usize];
        self.so_song -= 1;
        self.day_canh(s, false);
    }

    pub(super) fn thu_gon(self) -> (Vec<Vec3>, Vec<[u32; 3]>, Vec<bool>) {
        let mut moi = vec![u32::MAX; self.p.len()];
        let (mut p, mut goc) = (Vec::new(), Vec::new());
        for (i, v) in self.vt.iter().enumerate() {
            if !v.is_empty() {
                moi[i] = p.len() as u32;
                p.push(self.p[i]);
                goc.push(self.goc[i]);
            }
        }
        let tam = self.tam.iter().zip(&self.song_tam).filter(|x| *x.1).map(|x| x.0.map(|i| moi[i as usize])).collect();
        (p, tam, goc)
    }
}
