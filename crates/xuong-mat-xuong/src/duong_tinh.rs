//! Phụ trợ làm mượt đường: hành lang tam giác theo từng đoạn mốc (giữ điểm bám dải da của chính đoạn đó, không
//! "đào hầm" qua khe hẹp như khe môi sang môi bên kia) và chèn điểm vào dây cung lệch khỏi da (`tinh_chinh`).

use crate::be_mat::{BeMat, DiemTam};
use crate::duong_muot::{DuongMuot, R_CONG_MIN, SAI_DAY_CUNG};
use crate::duong_sach::TRUNG_TOI_DA;

/// Mặt nạ tam giác cho từng đoạn mốc: `doan[k]` dùng cho điểm giữa mốc k và k + 1 (vòng kín: đoạn cuối nối
/// mốc cuối về mốc đầu). Rỗng = không giới hạn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HanhLang {
    pub doan: Vec<Vec<bool>>,
}

impl HanhLang {
    /// Hành lang `vong` vòng kề quanh các đỉnh tam giác của điểm trong từng đoạn (đường phải dày: bước ≤ cạnh).
    pub fn tu_diem(be: &BeMat, d: &DuongMuot, kin: bool, vong: usize) -> HanhLang {
        let (n, g) = (d.diem.len(), &d.ghim);
        if n == 0 || g.is_empty() {
            return HanhLang::default();
        }
        let so_doan = if kin { g.len() } else { g.len().saturating_sub(1).max(1) };
        let doan = (0..so_doan)
            .map(|k| {
                let (a, b) = (g[k], if k + 1 < g.len() { g[k + 1] } else if kin { g[0] + n } else { n - 1 });
                let dinh: Vec<u32> = (a..=b.max(a)).flat_map(|i| be.tam[d.diem[i % n].tam as usize]).collect();
                be.hanh_lang(&dinh, vong)
            })
            .collect();
        HanhLang { doan }
    }

    /// Mặt nạ cho điểm `i` của đường có mốc `ghim`.
    pub fn cho(&self, ghim: &[usize], kin: bool, i: usize) -> Option<&[bool]> {
        self.doan.get(doan_cua(ghim, kin, i)).map(|v| &v[..])
    }

    /// Mặt nạ của đoạn `k`.
    pub fn cua_doan(&self, k: usize) -> Option<&[bool]> {
        self.doan.get(k).map(|v| &v[..])
    }
}

/// Đoạn mốc chứa điểm `i`: k lớn nhất có ghim[k] ≤ i (đường hở: tối đa đoạn cuối; vòng kín: i trước mốc đầu
/// thuộc đoạn khép cuối).
pub fn doan_cua(ghim: &[usize], kin: bool, i: usize) -> usize {
    let k = ghim.partition_point(|&g| g <= i);
    match (k, kin) {
        (0, true) => ghim.len().saturating_sub(1),
        (0, false) => 0,
        (k, true) => k - 1,
        (k, false) => (k - 1).min(ghim.len().saturating_sub(2)),
    }
}

/// Chèn điểm giữa (chiếu xuống da) vào mọi dây cung dài hơn `buoc` hoặc có trung điểm cách da hơn `sai`
/// (chỗ da gập gấp như bờ mí); lặp ≤ `so_luot` lượt (nếp lõm 90° chỉ co ~0,7 mỗi lượt). Giữ đúng điểm ghim.
pub fn tinh_chinh(be: &BeMat, d: &mut DuongMuot, kin: bool, buoc: f32, sai: f32, hl: &HanhLang, so_luot: usize) {
    for _ in 0..so_luot {
        let n = d.diem.len();
        let so_cung = if kin && n > 2 { n } else { n.saturating_sub(1) };
        let (mut moi, mut chen) = (Vec::with_capacity(n * 2), vec![0usize; n + 1]);
        for i in 0..n {
            moi.push(d.diem[i]);
            chen[i + 1] = chen[i];
            if i < so_cung {
                let (a, b) = (be.vi_tri(&d.diem[i]), be.vi_tri(&d.diem[(i + 1) % n]));
                let g = (a + b) * 0.5;
                let c = be.chieu_lan(g, d.diem[i].tam, hl.cho(&d.ghim, kin, i));
                let lech = be.vi_tri(&c).distance(g) > sai;
                if a.distance(b) > buoc || lech {
                    let x = if lech { qua_canh(be, &d.diem[i], &d.diem[(i + 1) % n]).unwrap_or(c) } else { c };
                    // Điểm chèn trùng một đầu dây (dây bắc qua khe, không kéo về da được) → không chèn; để `va_khe`
                    // vá. Không có luật này, 40 lượt chèn cùng một điểm (lỗi 37 điểm trùng ở khoé miệng).
                    let px = be.vi_tri(&x);
                    if px.distance(a).min(px.distance(b)) >= TRUNG_TOI_DA {
                        moi.push(x);
                        chen[i + 1] += 1;
                    }
                }
            }
        }
        if chen[n] == 0 {
            return;
        }
        // Điểm cũ i nằm ở i + số điểm chèn trước nó.
        d.ghim.iter_mut().for_each(|g| *g += chen[*g]);
        d.diem = moi;
    }
}

/// Trung điểm dây a–b cách da bao nhiêu (chiếu quanh tam giác của a, trong mặt nạ `cho`).
pub fn lech_day(be: &BeMat, a: &DiemTam, b: &DiemTam, cho: Option<&[bool]>) -> f32 {
    let g = (be.vi_tri(a) + be.vi_tri(b)) * 0.5;
    be.vi_tri(&be.chieu_lan(g, a.tam, cho)).distance(g)
}

/// Dời điểm `cu` → `moi` có giữ dây tới láng giềng `lg` bám da: tam giác mới kề gần tam giác láng giềng (đỉnh
/// cách 1 cạnh — nếp gập thật vẫn qua được), hoặc lệch mới ≤ max(L²/(8·R_CONG_MIN), SAI_DAY_CUNG),
/// hoặc không tăng so với dây cũ. Hai mép khe môi (cách ≥ 2 cạnh) bị chặn.
pub fn giu_bam(be: &BeMat, lg: &DiemTam, cu: &DiemTam, moi: &DiemTam, cho: Option<&[bool]>) -> bool {
    if moi.tam == cu.tam || tam_gan(be, moi.tam, lg.tam) {
        return true;
    }
    let (lm, dai) = (lech_day(be, lg, moi, cho), be.vi_tri(lg).distance(be.vi_tri(moi)));
    lm <= (dai * dai / (8.0 * R_CONG_MIN)).max(SAI_DAY_CUNG) || lm <= lech_day(be, lg, cu, cho)
}

/// Hai tam giác có đỉnh trùng nhau hoặc nối nhau bằng một cạnh (thử 2 cạnh: khe môi gần khoé lại lọt).
fn tam_gan(be: &BeMat, a: u32, b: u32) -> bool {
    let (ta, tb) = (be.tam[a as usize], be.tam[b as usize]);
    ta.iter().any(|&u| tb.iter().any(|&w| u == w || be.ke.hang(u as usize).contains(&w)))
}

/// Hai điểm ở hai tam giác kề nhau qua nếp gập: điểm nối đúng trên da. Chung cạnh (u, v) → điểm x trên cạnh làm
/// |a − x| + |x − b| nhỏ nhất (hàm lồi theo tham số cạnh, tìm tam phân); hai dây a–x, x–b khi đó nằm trong tam
/// giác. Không chung cạnh → None (chèn điểm chiếu, lượt sau hai điểm sẽ kề hơn).
pub fn qua_canh(be: &BeMat, a: &DiemTam, b: &DiemTam) -> Option<DiemTam> {
    let (ta, tb) = (be.tam[a.tam as usize], be.tam[b.tam as usize]);
    let chung: Vec<u32> = ta.iter().copied().filter(|v| tb.contains(v)).collect();
    match chung[..] {
        [u, v] => {
            let (pa, pb, pu, pv) = (be.vi_tri(a), be.vi_tri(b), be.dinh[u as usize], be.dinh[v as usize]);
            let f = |t: f32| pu.lerp(pv, t).distance(pa) + pu.lerp(pv, t).distance(pb);
            let (mut lo, mut hi) = (0.0f32, 1.0f32);
            for _ in 0..60 {
                let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                if f(m1) <= f(m2) {
                    hi = m2;
                } else {
                    lo = m1;
                }
            }
            be.tren_canh(u, v, 0.5 * (lo + hi))
        }
        _ => None,
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn doan_cua_diem() {
        let g = [0, 5, 9];
        assert_eq!([0, 4, 5, 8, 9].map(|i| doan_cua(&g, false, i)), [0, 0, 1, 1, 1]);
        assert_eq!([0, 4, 5, 9, 12].map(|i| doan_cua(&g, true, i)), [0, 0, 1, 2, 2]);
        assert_eq!(doan_cua(&[2, 6], true, 1), 1);
    }
}
