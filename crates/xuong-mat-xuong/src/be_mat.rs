//! Bề mặt da để đặt đường: đỉnh + tam giác + kề đỉnh + bảng đỉnh → tam giác; chiếu điểm xuống tam giác gần nhất
//! quanh một tam giác gợi ý. Điểm trên da lưu dạng `DiemTam` (tam giác + toạ độ trọng tâm) nên ra `KhopDinh` 3
//! đỉnh đi theo dáng và luôn nằm đúng trên mặt tam giác dù lưới đổi hình.

use crate::kieu::{Ke, KhopDinh, LoiMat, Vec3};

/// Một điểm trên da: tam giác `tam` và trọng tâm `bary` (tổng 1, cùng thứ tự đỉnh của tam giác).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiemTam {
    pub tam: u32,
    pub bary: [f32; 3],
}

/// Lưới da đã chuẩn bị cho việc đặt đường (mượn đỉnh + tam giác, tự giữ kề và bảng đỉnh → tam giác).
pub struct BeMat<'a> {
    pub dinh: &'a [Vec3],
    pub tam: &'a [[u32; 3]],
    pub ke: Ke,
    con_tro: Vec<u32>,
    ds_tam: Vec<u32>,
}

impl<'a> BeMat<'a> {
    /// Dựng; không có tam giác → `LoiMat::ThieuDuLieu`; chỉ số đỉnh ngoài `dinh` → `LoiMat::KichThuoc`.
    pub fn moi(dinh: &'a [Vec3], tam: &'a [[u32; 3]]) -> Result<Self, LoiMat> {
        let n = dinh.len();
        if tam.is_empty() {
            return Err(LoiMat::ThieuDuLieu("bề mặt da không có tam giác".into()));
        }
        if let Some(&d) = tam.iter().flatten().find(|&&d| d as usize >= n) {
            return Err(LoiMat::KichThuoc { vat: format!("tam giác (đỉnh {d})"), can: d as usize + 1, co: n });
        }
        let mut dem = vec![0u32; n + 1];
        for &d in tam.iter().flatten() {
            dem[d as usize + 1] += 1;
        }
        for i in 0..n {
            dem[i + 1] += dem[i];
        }
        let (mut dien, mut ds_tam) = (dem.clone(), vec![0u32; tam.len() * 3]);
        for (t, tg) in tam.iter().enumerate() {
            for &d in tg {
                ds_tam[dien[d as usize] as usize] = t as u32;
                dien[d as usize] += 1;
            }
        }
        Ok(BeMat { dinh, tam, ke: Ke::tu_tam(tam, n), con_tro: dem, ds_tam })
    }

    /// Các tam giác chứa đỉnh `v` (rỗng nếu `v` ngoài lưới).
    pub fn tam_quanh(&self, v: u32) -> &[u32] {
        match (self.con_tro.get(v as usize), self.con_tro.get(v as usize + 1)) {
            (Some(&a), Some(&b)) => &self.ds_tam[a as usize..b as usize],
            _ => &[],
        }
    }

    /// Điểm tại tỉ lệ `t` trên cạnh (a, b) (0 → a, 1 → b); None nếu không tam giác nào chứa cạnh.
    pub fn tren_canh(&self, a: u32, b: u32, t: f32) -> Option<DiemTam> {
        self.tam_quanh(a).iter().find_map(|&k| {
            let tg = self.tam[k as usize];
            let (ia, ib) = (tg.iter().position(|&x| x == a)?, tg.iter().position(|&x| x == b)?);
            let mut bary = [0.0; 3];
            bary[ia] = 1.0 - t;
            bary[ib] += t;
            Some(DiemTam { tam: k, bary })
        })
    }

    /// Đúng tại đỉnh `v`; None nếu đỉnh không thuộc tam giác nào.
    pub fn tai_dinh(&self, v: u32) -> Option<DiemTam> {
        let &k = self.tam_quanh(v).first()?;
        let mut bary = [0.0; 3];
        bary[self.tam[k as usize].iter().position(|&x| x == v)?] = 1.0;
        Some(DiemTam { tam: k, bary })
    }

    /// Mặt nạ tam giác "hành lang" quanh chuỗi đỉnh: tam giác chứa một đỉnh cách chuỗi ≤ `vong` vòng kề.
    /// Giữ đường làm mượt bám đúng dải da của đường thô, không "đào hầm" qua khe hẹp (khe môi, khe mí).
    pub fn hanh_lang(&self, chuoi: &[u32], vong: usize) -> Vec<bool> {
        let mut co = vec![false; self.dinh.len()];
        let mut bien: Vec<u32> = chuoi.iter().copied().filter(|&v| (v as usize) < co.len()).collect();
        bien.iter().for_each(|&v| co[v as usize] = true);
        for _ in 0..vong {
            let mut moi = Vec::new();
            for &v in &bien {
                for &k in self.ke.hang(v as usize) {
                    if !co[k as usize] {
                        co[k as usize] = true;
                        moi.push(k);
                    }
                }
            }
            bien = moi;
        }
        self.tam.iter().map(|t| t.iter().any(|&v| co[v as usize])).collect()
    }

    /// Vị trí của điểm trên lưới đang giữ.
    pub fn vi_tri(&self, d: &DiemTam) -> Vec3 {
        let t = self.tam[d.tam as usize];
        (0..3).fold(Vec3::ZERO, |s, k| s + self.dinh[t[k] as usize] * d.bary[k])
    }

    /// Chiếu `p` xuống tam giác gần nhất trong các tam giác quanh 3 đỉnh của tam giác gợi ý `goi_y`, chỉ xét
    /// tam giác được phép theo mặt nạ `cho` (None = mọi tam giác; `goi_y` luôn được xét). `goi_y` ngoài phạm vi
    /// → xét mọi tam giác (chậm, không panic; `moi` bảo đảm có ≥ 1 tam giác).
    pub fn chieu(&self, p: Vec3, goi_y: u32, cho: Option<&[bool]>) -> DiemTam {
        let Some(tg) = self.tam.get(goi_y as usize) else {
            return self.gan_nhat_trong(p, 0..self.tam.len() as u32);
        };
        let duoc = |k: &u32| *k == goi_y || cho.map_or(true, |c| c.get(*k as usize).copied().unwrap_or(false));
        self.gan_nhat_trong(p, tg.iter().flat_map(|&v| self.tam_quanh(v).iter().copied().filter(duoc)))
    }

    /// Điểm gần `p` nhất trên các tam giác `ds` (rỗng → tam giác 0, trọng tâm giữa).
    fn gan_nhat_trong(&self, p: Vec3, ds: impl Iterator<Item = u32>) -> DiemTam {
        let mut tot = (f32::INFINITY, DiemTam { tam: 0, bary: [1.0 / 3.0; 3] });
        for k in ds {
            let t = self.tam[k as usize];
            let d = DiemTam { tam: k, bary: gan_nhat_tam(p, self.dinh[t[0] as usize], self.dinh[t[1] as usize], self.dinh[t[2] as usize]) };
            let kc = self.vi_tri(&d).distance_squared(p);
            if kc < tot.0 {
                tot = (kc, d);
            }
        }
        tot.1
    }

    /// Như `chieu` nhưng đi tiếp sang quạt tam giác mới tới khi tam giác gần nhất không đổi (≤ 64 bước): dùng khi
    /// `p` có thể xa tam giác gợi ý hơn một vòng tam giác.
    pub fn chieu_lan(&self, p: Vec3, goi_y: u32, cho: Option<&[bool]>) -> DiemTam {
        let mut d = self.chieu(p, goi_y, cho);
        for _ in 0..64 {
            let m = self.chieu(p, d.tam, cho);
            if m.tam == d.tam {
                return m;
            }
            d = m;
        }
        d
    }
}

impl DiemTam {
    /// Khớp 3 đỉnh (lệch 0): vị trí = Σ bary · đỉnh, đi theo dáng.
    pub fn khop(&self, tam: &[[u32; 3]]) -> KhopDinh {
        KhopDinh { chi_so: tam[self.tam as usize].to_vec(), trong_so: self.bary.to_vec(), lech: Vec3::ZERO }
    }
}

/// Trọng tâm của điểm gần `p` nhất trên tam giác (a, b, c) (Ericson, Real-Time Collision Detection §5.1.5).
/// Tam giác suy biến → đỉnh gần nhất.
pub fn gan_nhat_tam(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> [f32; 3] {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return [1.0, 0.0, 0.0];
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return [0.0, 1.0, 0.0];
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return [1.0 - v, v, 0.0];
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return [0.0, 0.0, 1.0];
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return [1.0 - w, 0.0, w];
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return [0.0, 1.0 - w, w];
    }
    let mau = va + vb + vc;
    let (v, w) = (vb / mau, vc / mau);
    if !(v.is_finite() && w.is_finite()) {
        let kc = [a, b, c].map(|q| q.distance_squared(p));
        let i = if kc[0] <= kc[1] && kc[0] <= kc[2] { 0 } else if kc[1] <= kc[2] { 1 } else { 2 };
        let mut r = [0.0; 3];
        r[i] = 1.0;
        return r;
    }
    [1.0 - v - w, v, w]
}

#[cfg(test)]
#[path = "be_mat_thu.rs"]
mod thu;
