//! Lưới cứng trong miệng của vùng hàm (MAT-5.7): phân răng trên / răng dưới / lưỡi, mép răng cửa, góc há theo khe.
//! Luật: nhãn đỉnh = xương răng nghe nhiều hơn (`ORG-teeth.B` → dưới, `ORG-teeth.T` → trên, hoà/không có → chưa rõ);
//! thành phần liên thông theo cạnh tam giác `LoaiBe::Rang` CHỈ nối hai đỉnh cùng nhãn (đỉnh chưa rõ nối với mọi
//! đỉnh) — lưới nguồn có tam giác nối lợi trên với lợi dưới ở túi miệng, nên không cắt thì hai hàm dính làm một.
//! Thành phần có Σ (teeth.B − teeth.T) > 0 là hàm dưới; bằng 0 thì so tâm với độ cao trung bình mọi đỉnh răng.
//! Độ phức tạp O(số đỉnh + số tam giác).

use crate::ham_kieu::{MepRang, RangHam, ThamSoHam, GOC_TOI_DA};
use crate::kieu::{VaoVung, Vec3};
use xuong_mat::kieu::Quat;
use xuong_kieu::kieu::LoaiBe;

/// Tam giác (chỉ số hợp lệ) của các nhóm lưới loại `loai`.
pub(crate) fn tam_loai(vao: &VaoVung, loai: LoaiBe) -> Vec<[u32; 3]> {
    let nv = vao.luoi;
    let n = nv.dinh.len();
    nv.nhom
        .iter()
        .filter(|g| g.loai == loai)
        .flat_map(|g| g.tam.clone())
        .filter_map(|k| nv.tam.get(k as usize).copied())
        .filter(|t| t.iter().all(|&v| (v as usize) < n))
        .collect()
}

fn goc_uf(cha: &mut [u32], mut a: u32) -> u32 {
    while cha[a as usize] != a {
        cha[a as usize] = cha[cha[a as usize] as usize];
        a = cha[a as usize];
    }
    a
}

/// Trọng số nhóm `ten` của từng đỉnh (thiếu nhóm → 0).
pub fn trong_so_nhom(vao: &VaoVung, ten: &str, n: usize) -> Vec<f32> {
    let mut w = vec![0.0f32; n];
    if let Some((d, t)) = vao.nhom.nhom(ten) {
        for (&i, &k) in d.iter().zip(t) {
            if let Some(x) = w.get_mut(i as usize) {
                *x += k;
            }
        }
    }
    w
}

/// Phân lưới cứng trong miệng thành răng dưới / răng trên / lưỡi.
pub fn phan_rang(vao: &VaoVung) -> RangHam {
    let n = vao.luoi.dinh.len();
    let rang = tam_loai(vao, LoaiBe::Rang);
    let (wb, wt) = (trong_so_nhom(vao, "ORG-teeth.B", n), trong_so_nhom(vao, "ORG-teeth.T", n));
    let nhan = |v: u32| (wb[v as usize] - wt[v as usize]).total_cmp(&0.0) as i8;
    let mut cha: Vec<u32> = (0..n as u32).collect();
    let mut la_rang = vec![false; n];
    for t in &rang {
        t.iter().for_each(|&v| la_rang[v as usize] = true);
        for k in 0..3 {
            let (u, v) = (t[k], t[(k + 1) % 3]);
            let (nu, nv) = (nhan(u), nhan(v));
            if nu == nv || nu == 0 || nv == 0 {
                let (a, b) = (goc_uf(&mut cha, u), goc_uf(&mut cha, v));
                cha[b.max(a) as usize] = b.min(a);
            }
        }
    }
    let dinh = &vao.luoi.dinh;
    let so = la_rang.iter().filter(|&&x| x).count().max(1) as f32;
    let y_tb = (0..n).filter(|&i| la_rang[i]).map(|i| dinh[i].y).sum::<f32>() / so;
    // Tổng theo gốc thành phần: (Σ teeth.B − Σ teeth.T, Σ y, số đỉnh).
    let mut tong = std::collections::BTreeMap::<u32, (f32, f32, f32)>::new();
    for i in (0..n).filter(|&i| la_rang[i]) {
        let o = tong.entry(goc_uf(&mut cha, i as u32)).or_default();
        *o = (o.0 + wb[i] - wt[i], o.1 + dinh[i].y, o.2 + 1.0);
    }
    let mut ra = RangHam::default();
    for i in (0..n).filter(|&i| la_rang[i]) {
        let (lech, sy, k) = tong[&goc_uf(&mut cha, i as u32)];
        let duoi = if lech != 0.0 { lech > 0.0 } else { sy / k < y_tb };
        if duoi { ra.duoi.push(i as u32) } else { ra.tren.push(i as u32) }
    }
    let mut luoi: Vec<u32> = tam_loai(vao, LoaiBe::Luoi).into_iter().flatten().filter(|&v| !la_rang[v as usize]).collect();
    luoi.sort_unstable();
    luoi.dedup();
    ra.luoi = luoi;
    ra
}

/// Điểm cực của dải mặt trước khối `ds`: dải = z ≥ z_max − `dai_sau`·chiều sâu và |x − x_giữa| ≤ `dai_ngang`·nửa
/// bề ngang; trả đỉnh có y nhỏ nhất (`thap`) hoặc lớn nhất. None khi khối rỗng / dải rỗng.
fn mep_khoi(dinh: &[Vec3], ds: &[u32], ts: &ThamSoHam, thap: bool) -> Option<Vec3> {
    let p: Vec<Vec3> = ds.iter().map(|&i| dinh[i as usize]).collect();
    let (lo, hi) = p.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), q| (a.min(*q), b.max(*q)));
    let (xg, nua) = (0.5 * (lo.x + hi.x), 0.5 * (hi.x - lo.x));
    let dai = p.iter().filter(|q| q.z >= hi.z - ts.dai_sau * (hi.z - lo.z) && (q.x - xg).abs() <= ts.dai_ngang * nua);
    if thap { dai.min_by(|a, b| a.y.total_cmp(&b.y)).copied() } else { dai.max_by(|a, b| a.y.total_cmp(&b.y)).copied() }
}

/// Mép răng cửa trên / dưới ở lưới `dinh`. None khi thiếu một hàm.
pub fn mep_rang(dinh: &[Vec3], r: &RangHam, ts: &ThamSoHam) -> Option<MepRang> {
    Some(MepRang { tren: mep_khoi(dinh, &r.tren, ts, true)?, duoi: mep_khoi(dinh, &r.duoi, ts, false)? })
}

/// Khe đứng răng cửa khi hàm quay góc `g` quanh trục x qua `ban_le`.
pub fn khe_o_goc(m: &MepRang, ban_le: Vec3, g: f32) -> f32 {
    m.tren.y - (ban_le + Quat::from_rotation_x(g) * (m.duoi - ban_le)).y
}

/// Góc há (rad) cho khe đứng = `khe` (chia đôi 40 bước trên [0, `GOC_TOI_DA`]; khe tăng đơn điệu theo góc khi mép
/// dưới nằm trước–dưới bản lề). Không đạt được khe trong giới hạn → `GOC_TOI_DA`.
pub fn goc_theo_khe(m: &MepRang, ban_le: Vec3, khe: f32) -> f32 {
    if khe_o_goc(m, ban_le, GOC_TOI_DA) <= khe {
        return GOC_TOI_DA;
    }
    let (mut a, mut b) = (0.0f32, GOC_TOI_DA);
    for _ in 0..40 {
        let g = 0.5 * (a + b);
        if khe_o_goc(m, ban_le, g) < khe { a = g } else { b = g }
    }
    0.5 * (a + b)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn goc_theo_khe_dung_khe() {
        let m = MepRang { tren: Vec3::new(0.0, 1.565, 0.065), duoi: Vec3::new(0.0, 1.567, 0.063) };
        let bl = Vec3::new(0.0, 1.61, -0.02);
        let g = goc_theo_khe(&m, bl, 0.026);
        assert!((khe_o_goc(&m, bl, g) - 0.026).abs() < 1e-6 && g > 0.0 && g < GOC_TOI_DA, "{g}");
        assert_eq!(goc_theo_khe(&m, bl, 1.0), GOC_TOI_DA, "khe quá lớn → kẹp 25°");
    }

    #[test]
    fn phan_rang_dau_gia() {
        let g = crate::ham_gia::dau_gia_ham();
        let vao = g.vao(xuong_mat::kieu::Muc::Phim);
        let r = phan_rang(&vao);
        assert!(!r.duoi.is_empty() && !r.tren.is_empty() && !r.luoi.is_empty());
        let m = mep_rang(&vao.luoi.dinh, &r, &ThamSoHam::default()).unwrap();
        assert!(m.duoi.y > m.tren.y, "răng cắn phủ: mép dưới cao hơn mép trên ở nghỉ");
        assert!(r.duoi.iter().all(|&i| vao.luoi.dinh[i as usize].y < crate::ham_gia::Y_KHOP));
    }
}
