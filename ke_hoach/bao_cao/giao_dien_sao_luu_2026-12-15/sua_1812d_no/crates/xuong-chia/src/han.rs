//! Hàn đỉnh theo vị trí và gom cạnh đã hàn (không HashMap: sắp xếp + đếm theo đỉnh nhỏ).
use glam::Vec3;

/// Đỉnh đại diện của mỗi đỉnh: chỉ số nhỏ nhất trong nhóm cùng vị trí lượng tử 1e-5 m (như `BangKe`).
/// Đỉnh không hữu hạn chỉ hàn với chính nó.
pub(crate) fn han_dinh(vi_tri: &[Vec3]) -> Vec<u32> {
    let mut han: Vec<u32> = (0..vi_tri.len() as u32).collect();
    let mut k: Vec<([i32; 3], u32)> = vi_tri
        .iter()
        .enumerate()
        .filter(|(_, p)| p.is_finite())
        .map(|(i, p)| ([(p.x * 1e5).round() as i32, (p.y * 1e5).round() as i32, (p.z * 1e5).round() as i32], i as u32))
        .collect();
    k.sort_unstable();
    for nhom in k.chunk_by(|x, y| x.0 == y.0) {
        let r = nhom[0].1;
        for &(_, i) in nhom {
            han[i as usize] = r;
        }
    }
    han
}

/// Tam giác dùng được: chỉ số trong phạm vi và ba đỉnh đã hàn khác nhau.
pub(crate) fn hop_le(m: &[u32; 3], han: &[u32]) -> Option<[u32; 3]> {
    let w = [*han.get(m[0] as usize)?, *han.get(m[1] as usize)?, *han.get(m[2] as usize)?];
    (w[0] != w[1] && w[1] != w[2] && w[0] != w[2]).then_some(w)
}

pub(crate) const KHONG: u32 = u32::MAX;

/// Cạnh đã hàn. "Mục" e = 3t + k là cạnh (tam[t][k], tam[t][k+1]). `o` = các mục xếp theo nhóm (cạnh đã hàn,
/// thứ tự (đỉnh nhỏ, đỉnh lớn, e)); nhóm g gồm `o[nhom[g]..nhom[g+1]]`; `cua[e]` = nhóm của mục (KHONG nếu tam giác hỏng).
pub(crate) struct Canh {
    pub o: Vec<u32>,
    pub nhom: Vec<u32>,
    pub cua: Vec<u32>,
}

impl Canh {
    pub fn muc(&self, g: usize) -> &[u32] {
        &self.o[self.nhom[g] as usize..self.nhom[g + 1] as usize]
    }

    pub fn so_nhom(&self) -> usize {
        self.nhom.len() - 1
    }
}

pub(crate) fn dung_canh(tam: &[[u32; 3]], han: &[u32]) -> Canh {
    let so_muc = tam.len() * 3;
    let mut lon = vec![KHONG; so_muc];
    let mut dem = vec![0u32; han.len() + 1];
    for (t, m) in tam.iter().enumerate() {
        let Some(w) = hop_le(m, han) else { continue };
        for k in 0..3 {
            let (a, b) = (w[k], w[(k + 1) % 3]);
            lon[t * 3 + k] = a.max(b);
            dem[a.min(b) as usize + 1] += 1;
        }
    }
    for i in 0..han.len() {
        dem[i + 1] += dem[i];
    }
    // Xếp ổn định theo đỉnh nhỏ (đếm), rồi trong mỗi xô theo (đỉnh lớn, mục).
    let mut o = vec![0u32; dem[han.len()] as usize];
    let mut cho = dem.clone();
    for (t, m) in tam.iter().enumerate() {
        let Some(w) = hop_le(m, han) else { continue };
        for k in 0..3 {
            let nho = w[k].min(w[(k + 1) % 3]) as usize;
            o[cho[nho] as usize] = (t * 3 + k) as u32;
            cho[nho] += 1;
        }
    }
    let mut nhom = Vec::with_capacity(o.len() / 2 + 2);
    let mut cua = vec![KHONG; so_muc];
    for x in 0..han.len() {
        let xo = &mut o[dem[x] as usize..dem[x + 1] as usize];
        if xo.len() > 1 {
            xo.sort_unstable_by_key(|&e| ((lon[e as usize] as u64) << 32) | e as u64);
        }
        let dau = dem[x] as usize;
        for i in 0..xo.len() {
            if i == 0 || lon[xo[i] as usize] != lon[xo[i - 1] as usize] {
                nhom.push((dau + i) as u32);
            }
            cua[xo[i] as usize] = (nhom.len() - 1) as u32;
        }
    }
    nhom.push(o.len() as u32);
    Canh { o, nhom, cua }
}
