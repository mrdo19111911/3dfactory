//! Hình sửa TIẾP XÚC hai môi (MAT-5.6 × 5.7) bằng chính lõi `go_cai` (chế độ gỡ) chạy trên DÁNG ĐÃ BIẾN DẠNG
//! (nghỉ + d) thay vì lưới nghỉ: cặp cạnh–tam giác môi trên × dưới cắt nhau ở dáng đó được đẩy tách (khe đích như
//! gỡ cài lưới nghỉ), lan điều hoà trong vùng môi. Dùng cho:
//! - núm hàm ngang/trước (jawLeft/Right/Forward): môi dưới đi theo hàm trượt ngang dưới môi trên đang khít — chạy ở
//!   các mốc `MOC_HAM`, ghép thành đa thức bậc 1..4 của w (nội suy ĐÚNG ở mốc, trơn C∞ giữa mốc, = 0 ở w = 0):
//!   hình sửa bậc n kích bằng núm lặp n lần (`tron::kich_hoat` là tích);
//! - tổ hợp môi trong danh sách chấm (Funnel × Pucker, Roll × Funnel): một hình ở w = 1, kích = tích hai núm.
//! Luật chung, mọi độ dài tỉ lệ rộng miệng; không chỉ số đỉnh, không tên nhân vật.

use crate::go_cai::{go_cai, VaoGoCai};
use crate::go_cai_khep::nhan_hop;
use crate::go_cai_moi::tham_so_theo_rong;
use crate::kieu::{NutArkit, Vec3};
use crate::moi_guong::lat;
use crate::moi_kieu::HinhMoi;

/// Mốc w của núm hàm.
pub const MOC_HAM: [f32; 4] = [0.25, 0.5, 0.75, 1.0];
/// Dời tối đa của một hình sửa tiếp xúc (phần rộng miệng); vượt → bỏ hình (trường 0).
const DICH_W: f32 = 0.05;

/// Delta tách hai môi trên dáng `dinh + d` (0 nếu không có cặp cắt hay lõi báo lỗi). `doi_xung` = đối xứng hoá qua
/// gương (chỉ cho dáng tự đối xứng).
pub fn tach_tren_dang(h: &HinhMoi, dinh: &[Vec3], tam_da: &[[u32; 3]], d: &[Vec3], doi_xung: bool) -> Vec<Vec3> {
    tach_dem(h, dinh, tam_da, d, doi_xung).0
}

/// Như `tach_tren_dang`, kèm số cặp cắt còn lại (`usize::MAX` khi lõi báo lỗi — delta 0).
fn tach_dem(h: &HinhMoi, dinh: &[Vec3], tam_da: &[[u32; 3]], d: &[Vec3], doi_xung: bool) -> (Vec<Vec3>, usize) {
    let n = dinh.len();
    let p: Vec<Vec3> = dinh.iter().zip(d).map(|(a, b)| *a + *b).collect();
    let nhan = nhan_hop(h, n);
    let guong: &[Option<u32>] = if doi_xung { &h.guong } else { &[] };
    let vao = VaoGoCai { dinh: &p, tam: tam_da, nhan: &nhan, len: h.truc[1], guong, chan: &[] };
    let ts = crate::go_cai::ThamSoGoCai { dich_toi_da: DICH_W * h.rong, ..tham_so_theo_rong(h.rong) };
    // Lật tam giác tính như còn cặp (không sạch).
    go_cai(&vao, &ts).map(|g| (g.delta, g.so_cap_sau + g.lat)).unwrap_or_else(|_| (vec![Vec3::ZERO; n], usize::MAX))
}

/// Ảnh gương của trường `d` qua cặp đỉnh gương (đỉnh không có gương: 0).
fn guong_truong(d: &[Vec3], guong: &[Option<u32>]) -> Vec<Vec3> {
    (0..d.len()).map(|i| guong.get(i).copied().flatten().and_then(|j| d.get(j as usize)).map_or(Vec3::ZERO, |v| lat(*v))).collect()
}

/// Giải hệ vuông nhỏ `a x = b` (khử Gauss, chọn trụ); None khi suy biến.
fn giai(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for c in 0..n {
        let t = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[t][c].abs() < 1e-12 {
            return None;
        }
        a.swap(c, t);
        b.swap(c, t);
        for r in c + 1..n {
            let f = a[r][c] / a[c][c];
            for k in c..n {
                a[r][k] -= f * a[c][k];
            }
            b[r] -= f * b[c];
        }
    }
    let mut x = vec![0.0; n];
    for c in (0..n).rev() {
        x[c] = (b[c] - (c + 1..n).map(|k| a[c][k] * x[k]).sum::<f64>()) / a[c][c];
    }
    Some(x)
}

/// Đa thức qua mốc: với delta `dm[k]` ở mốc `moc[k]` (k = 1..K), trả K hình P_n (n = 1..K) sao cho Σ P_n·wⁿ = dm[k]
/// đúng tại mọi mốc. None khi mốc suy biến.
pub fn da_thuc_qua_moc(moc: &[f32], dm: &[Vec<Vec3>]) -> Option<Vec<Vec<Vec3>>> {
    let k = moc.len();
    let n = dm.first()?.len();
    // Hệ số: P_n = Σ_k g[n][k] · dm[k], g = (V⁻¹), V[k][n] = moc[k]^(n+1).
    let mut g = vec![vec![0.0f64; k]; k];
    for cot in 0..k {
        let v: Vec<Vec<f64>> = moc.iter().map(|&m| (1..=k).map(|p| (m as f64).powi(p as i32)).collect()).collect();
        let e: Vec<f64> = (0..k).map(|i| if i == cot { 1.0 } else { 0.0 }).collect();
        let x = giai(v, e)?;
        (0..k).for_each(|r| g[r][cot] = x[r]);
    }
    Some((0..k).map(|r| (0..n).map(|i| (0..k).map(|c| dm[c][i] * g[r][c] as f32).sum()).collect()).collect())
}

/// Một hình sửa: (tên, kích, delta).
pub type SuaTiep = (String, Vec<(NutArkit, f32)>, Vec<Vec3>);

/// Tổ hợp môi trong danh sách chấm MAT-5.6 cần hình tiếp xúc ở w = 1 (đều tự đối xứng).
const TO_HOP: [(NutArkit, NutArkit); 3] =
    [(NutArkit::MouthFunnel, NutArkit::MouthPucker), (NutArkit::MouthRollUpper, NutArkit::MouthFunnel), (NutArkit::MouthRollLower, NutArkit::MouthFunnel)];

/// Hình sửa tiếp xúc: `ham` = delta vùng hàm thật của (núm, mốc `MOC_HAM`) theo thứ tự; `dang(ws)` = delta vùng môi
/// (mọi hình đã dựng, trộn đúng như `tron`) ở trọng số `ws`. Tổ hợp: tách trên dáng w = 1 của hai núm. Hàm: tách ở
/// từng mốc rồi đa thức qua mốc (núm không có cặp cắt ở mốc nào → không thêm hình).
pub fn sua_tiep_xuc(h: &HinhMoi, dinh: &[Vec3], tam_da: &[[u32; 3]], ham: &[(NutArkit, Vec<Vec<Vec3>>)], dang: &dyn Fn(&[(NutArkit, f32)]) -> Vec<Vec3>) -> Vec<SuaTiep> {
    let mut ra = Vec::new();
    for (a, b) in TO_HOP {
        let ws = [(a, 1.0), (b, 1.0)];
        // Chỉ nhận khi lõi gỡ SẠCH, không lật (dáng tự gập — vd môi trên cuộn + phễu — lõi không giải được: bỏ).
        let (d, con) = tach_dem(h, dinh, tam_da, &dang(&ws), true);
        if con == 0 && d.iter().any(|v| *v != Vec3::ZERO) {
            ra.push((format!("moi.tiep.{}_{}", a.ten(), b.ten()), ws.to_vec(), d));
        }
    }
    let dang_ham: Vec<Vec<Vec<Vec3>>> = ham
        .iter()
        .map(|(nut, dm)| MOC_HAM.iter().zip(dm).map(|(&m, hm)| hm.iter().zip(&dang(&[(*nut, m)])).map(|(a, b)| *a + *b).collect()).collect())
        .collect();
    let mut tach: Vec<Vec<(Vec<Vec3>, usize)>> =
        ham.iter().zip(&dang_ham).map(|((nut, _), ds)| ds.iter().map(|d| tach_dem(h, dinh, tam_da, d, *nut == NutArkit::JawForward)).collect()).collect();
    // Cặp gương jawLeft/jawRight: ở mốc mà một bên không gỡ sạch còn bên kia sạch, khởi đầu bằng ảnh gương bên sạch
    // rồi gỡ tiếp phần còn lại (lưới đối xứng; tam giác hoá lệch có thể làm lõi kẹt ở một bên).
    let vi = |n: NutArkit| ham.iter().position(|x| x.0 == n);
    if let (Some(l), Some(r)) = (vi(NutArkit::JawLeft), vi(NutArkit::JawRight)) {
        for k in 0..MOC_HAM.len().min(tach[l].len()).min(tach[r].len()) {
            let (sl, sr) = (tach[l][k].1, tach[r][k].1);
            let (dau, nguon) = match (sl > 0 && sr == 0, sr > 0 && sl == 0) {
                (true, _) => (l, r),
                (_, true) => (r, l),
                _ => continue,
            };
            let g = guong_truong(&tach[nguon][k].0, &h.guong);
            let d: Vec<Vec3> = dang_ham[dau][k].iter().zip(&g).map(|(a, b)| *a + *b).collect();
            let (them, con) = tach_dem(h, dinh, tam_da, &d, false);
            tach[dau][k] = if con == usize::MAX { (g, 0) } else { (g.iter().zip(&them).map(|(a, b)| *a + *b).collect(), con) };
        }
    }
    for ((nut, _), t) in ham.iter().zip(tach) {
        let tach: Vec<Vec<Vec3>> = t.into_iter().map(|x| x.0).collect();
        if tach.iter().all(|d| d.iter().all(|v| *v == Vec3::ZERO)) {
            continue;
        }
        if let Some(p) = da_thuc_qua_moc(&MOC_HAM, &tach) {
            for (k, pn) in p.into_iter().enumerate() {
                ra.push((format!("moi.tiep.{}.bac{}", nut.ten(), k + 1), vec![(*nut, 1.0); k + 1], pn));
            }
        }
    }
    ra
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn da_thuc_dung_tai_moc() {
        let moc = MOC_HAM;
        let f = |w: f32| Vec3::new(w.sin(), w * w, 0.3 * w);
        let dm: Vec<Vec<Vec3>> = moc.iter().map(|&w| vec![f(w)]).collect();
        let p = da_thuc_qua_moc(&moc, &dm).unwrap();
        for &w in &moc {
            let v: Vec3 = p.iter().enumerate().map(|(n, q)| q[0] * w.powi(n as i32 + 1)).sum();
            assert!(v.distance(f(w)) < 1e-4, "{w}: {v} ≠ {}", f(w));
        }
        assert!(giai(vec![vec![1.0, 2.0], vec![2.0, 4.0]], vec![1.0, 2.0]).is_none());
    }
}
