//! Neo tầm xa NHIỀU GHIM (gói sửa VAI-3.5; Kim, Chentanez, Müller 2012 neo mỗi hạt vào các điểm ghim).
//!
//! Vấn đề: một neo (tới ghim gần nhất) chỉ chặn vải rời XA ghim đó; khi vòng ghim (cạp váy) lắc ngang/xoay,
//! đỉnh vải ở ngay dưới ghim gần như không đổi khoảng cách tới nó (sai bậc hai) → lực kéo ngang chỉ truyền qua
//! ràng buộc kéo, Gauss–Seidel một vòng/bước con không kịp → cạnh sát cạp giãn 5–12 % lúc đi (lưới 5k).
//! Thêm neo tới các ghim nằm LỆCH sang hai bên thì dịch ngang của cạp làm khoảng cách tới ghim phía trước
//! tăng bậc một → neo kéo đỉnh theo ngay trong bước con.
//!
//! Chọn ghim cho đỉnh i: tính khoảng cách trắc địa lúc nghỉ từ TỪNG ghim cứng ở biên vùng ghim (ghim có
//! láng giềng tự do; ghim nằm sâu trong vùng ghim bị che) bằng `trac_dia_mat` (nguồn ảo, đúng trên mặt
//! khai triển được; quá `TOI_DA_NGUON` ghim biên thì lấy đều); ứng viên = ghim có d ≤ `TAU` × d_min; lấy tối đa `so` ghim: gần nhất trước, rồi lần lượt
//! ghim XA NHẤT (trắc địa giữa hai ghim) so với các ghim đã chọn (lấy mẫu điểm xa nhất) → các hướng trải rộng.
//! Bán kính neo = d trắc địa (không chặt hơn thật trên mặt khai triển được). Thứ tự xác định: ghim theo chỉ
//! số, hoà → chỉ số nhỏ; danh sách theo (đỉnh, thứ tự chọn).

use crate::kieu::{Ghim, RangBuocKeo, RangBuocUon};
use crate::neo_xa::NeoXa;
use crate::trac_dia_mat::trac_dia_mat;

/// Ứng viên: ghim có khoảng cách ≤ TAU × khoảng cách tới ghim gần nhất. Đo (váy 5k đỉnh đi 10 s, 12 bước con):
/// TAU 1,3 → giãn 5,4 %; 1,15 → 2,1 %; 1,6 → 7,9 % (ghim xa: trắc địa lệch nhiều hơn so với dây cung, neo lỏng).
pub const TAU: f64 = 1.15;
/// Số neo mặc định mỗi đỉnh tự do (3 → giãn lúc đi 4,6–6,5 %; 5 → 2,1–3,7 %; mỗi neo ~1 µs/1000 đỉnh/bước con).
pub const SO_NEO: usize = 5;
/// Tối đa số ghim nguồn (mỗi ghim một lượt trắc địa O(n log n)); nhiều hơn → lấy đều theo bước chỉ số.
pub const TOI_DA_NGUON: usize = 256;

/// Chỉ số (trong `g`) của các ghim CỨNG ở biên vùng ghim: đỉnh ghim có ít nhất một láng giềng (qua `k`) không
/// bị ghim cứng. Mỗi đỉnh lấy ghim đầu tiên trỏ tới nó.
fn ghim_bien(so_dinh: usize, k: &[RangBuocKeo], g: &[Ghim]) -> Vec<usize> {
    let mut chu = vec![usize::MAX; so_dinh];
    for (j, r) in g.iter().enumerate().filter(|(_, r)| r.mem == 0.0) {
        if (r.dinh as usize) < so_dinh && chu[r.dinh as usize] == usize::MAX {
            chu[r.dinh as usize] = j;
        }
    }
    let mut bien = vec![false; so_dinh];
    for r in k.iter().filter(|r| (r.a as usize) < so_dinh && (r.b as usize) < so_dinh) {
        let (a, b) = (r.a as usize, r.b as usize);
        if chu[a] != usize::MAX && chu[b] == usize::MAX {
            bien[a] = true;
        }
        if chu[b] != usize::MAX && chu[a] == usize::MAX {
            bien[b] = true;
        }
    }
    let mut ds: Vec<usize> = (0..so_dinh).filter(|&i| bien[i]).map(|i| chu[i]).collect();
    ds.sort_unstable();
    ds
}

/// Dựng neo nhiều ghim (xem đầu file). `so` = số neo tối đa mỗi đỉnh (≥ 1). Đỉnh ghim cứng / không nối tới
/// ghim nào: không có neo.
pub fn dung_neo_nhieu(so_dinh: usize, k: &[RangBuocKeo], u: &[RangBuocUon], g: &[Ghim], so: usize) -> Vec<NeoXa> {
    let mut bien = ghim_bien(so_dinh, k, g);
    if bien.len() > TOI_DA_NGUON {
        let n = bien.len();
        bien = (0..TOI_DA_NGUON).map(|t| bien[t * n / TOI_DA_NGUON]).collect();
    }
    // kc[p][i] = trắc địa từ ghim bien[p] tới đỉnh i.
    let kc: Vec<Vec<f64>> = bien.iter().map(|&j| trac_dia_mat(so_dinh, k, u, std::slice::from_ref(&g[j])).0).collect();
    let mut co_ghim = vec![false; so_dinh];
    g.iter().filter(|r| r.mem == 0.0 && (r.dinh as usize) < so_dinh).for_each(|r| co_ghim[r.dinh as usize] = true);
    let mut ra = Vec::new();
    let mut ung: Vec<usize> = Vec::new();
    for i in (0..so_dinh).filter(|&i| !co_ghim[i]) {
        let Some(m0) = (0..bien.len()).map(|p| kc[p][i]).filter(|d| d.is_finite()).min_by(|a, b| a.total_cmp(b)) else { continue };
        ung.clear();
        ung.extend((0..bien.len()).filter(|&p| kc[p][i] <= m0 * TAU));
        let gan = *ung.iter().min_by(|&&p, &&q| kc[p][i].total_cmp(&kc[q][i]).then(p.cmp(&q))).expect("có ứng viên");
        let mut chon = vec![gan];
        while chon.len() < so.max(1) && chon.len() < ung.len() {
            // Khoảng cách tới tập đã chọn = min trắc địa giữa hai đỉnh ghim.
            let xa = |p: usize| chon.iter().map(|&q| kc[q][g[bien[p]].dinh as usize]).fold(f64::INFINITY, f64::min);
            let tot = ung.iter().copied().filter(|p| !chon.contains(p)).max_by(|&p, &q| xa(p).total_cmp(&xa(q)).then(q.cmp(&p)));
            match tot {
                Some(p) if xa(p) > 0.0 => chon.push(p),
                _ => break,
            }
        }
        ra.extend(chon.iter().map(|&p| NeoXa { dinh: i as u32, ghim: bien[p] as u32, d: kc[p][i] as f32 }));
    }
    ra
}
