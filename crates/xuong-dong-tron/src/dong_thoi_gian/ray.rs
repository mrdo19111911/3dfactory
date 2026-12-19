//! Thao tác ray: thêm ray, thêm đoạn, đặt tốc độ và số lần lặp; hình học thời gian của một đoạn.
//!
//! Đoạn [vao, ra] (giây trong clip nguồn), tốc độ v, lặp n lần, đặt từ `bat_dau`:
//! thời lượng trên dòng thời gian = (ra − vao)·n / v; tại giây t, s = (t − bat_dau)·v, lần lặp k = ⌊s / L⌋,
//! giây nguồn = vao + (s − k·L) (L = ra − vao); riêng cuối đoạn (k = n) lấy đúng `ra`.
//! Dốc trộn vào/ra: dấu của `tron_vao`/`tron_ra` — dương = dốc riêng của đoạn, âm = phần nối tiếp dốc của đoạn kề.

use crate::kieu::{DoanClip, DongThoiGian, Ray};

/// Đoạn hợp lệ: số hữu hạn, ra ≥ vao, tốc độ > 0, lặp ≥ 1.
pub fn hop_le(d: &DoanClip) -> bool {
    let so = [d.vao, d.ra, d.bat_dau, d.toc_do, d.tron_vao, d.tron_ra];
    so.iter().all(|x| x.is_finite()) && d.ra >= d.vao && d.toc_do > 0.0 && d.so_lap >= 1
}

/// Thời lượng của đoạn trên dòng thời gian (giây). Đoạn hỏng → 0.
pub fn dai_doan(d: &DoanClip) -> f64 {
    if hop_le(d) { (d.ra - d.vao) * d.so_lap as f64 / d.toc_do } else { 0.0 }
}

/// Giây kết thúc của đoạn trên dòng thời gian.
pub fn ket_thuc(d: &DoanClip) -> f64 {
    d.bat_dau + dai_doan(d)
}

/// Giây nguồn ứng với giây `t` trên dòng thời gian (t ngoài đoạn → kẹp vào đầu/cuối).
pub fn giay_nguon(d: &DoanClip, t: f64) -> f64 {
    let l = d.ra - d.vao;
    let s = ((t - d.bat_dau) * d.toc_do).max(0.0);
    if l <= 0.0 {
        return d.vao;
    }
    let tong = l * d.so_lap as f64;
    if s >= tong {
        return d.ra;
    }
    d.vao + (s - (s / l).floor() * l)
}

fn muot(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn lien(a: &DoanClip, b: &DoanClip) -> bool {
    (ket_thuc(a) - b.bat_dau).abs() <= 1e-9 * (1.0 + b.bat_dau.abs())
}

/// Dốc trộn vào hiệu lực của đoạn `i`: (mốc bắt đầu dốc, độ dài dốc). `tron_vao > 0` = dốc riêng bắt đầu ở
/// `bat_dau`; `tron_vao < 0` = đoạn là phần nối tiếp (do `cat`) của dốc bắt đầu ở đoạn liền trước (độ dài = −tron_vao),
/// mốc lấy ngược theo chuỗi đoạn liền nhau. Không có dốc → None.
pub fn doc_vao(ds: &[DoanClip], i: usize) -> Option<(f64, f64)> {
    let d = ds.get(i)?;
    if d.tron_vao > 0.0 {
        return Some((d.bat_dau, d.tron_vao));
    }
    let mut j = i;
    while d.tron_vao < 0.0 && j > 0 && lien(&ds[j - 1], &ds[j]) {
        j -= 1;
        if ds[j].tron_vao > 0.0 {
            return Some((ds[j].bat_dau, ds[j].tron_vao));
        }
        if ds[j].tron_vao == 0.0 {
            break;
        }
    }
    None
}

/// Dốc trộn ra hiệu lực của đoạn `i`: (mốc kết thúc dốc, độ dài dốc); `tron_ra < 0` = nối tiếp dốc kết thúc ở đoạn
/// liền sau (đối xứng với `doc_vao`).
pub fn doc_ra(ds: &[DoanClip], i: usize) -> Option<(f64, f64)> {
    let d = ds.get(i)?;
    if d.tron_ra > 0.0 {
        return Some((ket_thuc(d), d.tron_ra));
    }
    let mut j = i;
    while d.tron_ra < 0.0 && j + 1 < ds.len() && lien(&ds[j], &ds[j + 1]) {
        j += 1;
        if ds[j].tron_ra > 0.0 {
            return Some((ket_thuc(&ds[j]), ds[j].tron_ra));
        }
        if ds[j].tron_ra == 0.0 {
            break;
        }
    }
    None
}

/// Trọng số trộn vào/ra của đoạn `i` của dãy `ds` tại `t` (∈ [0, 1], mượt 3s² − 2s³; 1 ở giữa đoạn). Dốc tính từ
/// mốc gốc của dốc (xem `doc_vao`/`doc_ra`) nên cắt đoạn giữa vùng trộn không làm đổi trọng số.
pub fn trong_so(ds: &[DoanClip], i: usize, t: f64) -> f64 {
    let vao = doc_vao(ds, i).map_or(1.0, |(b, l)| muot((t - b) / l));
    let ra = doc_ra(ds, i).map_or(1.0, |(e, l)| muot((e - t) / l));
    vao.min(ra)
}

impl DongThoiGian {
    /// Thêm ray (mặt nạ rỗng = mọi xương 1), trả chỉ số.
    pub fn them_ray(&mut self, cong: bool) -> usize {
        self.ray.push(Ray { doan: Vec::new(), mat_na: Vec::new(), cong });
        self.ray.len() - 1
    }

    /// Thêm đoạn vào ray (giữ thứ tự theo `bat_dau`; cùng `bat_dau` → sau các đoạn đã có). Ray ngoài hoặc đoạn
    /// hỏng (`hop_le` sai) → bỏ qua.
    pub fn them_doan(&mut self, ray: usize, doan: DoanClip) {
        if !hop_le(&doan) {
            return;
        }
        if let Some(r) = self.ray.get_mut(ray) {
            let i = r.doan.partition_point(|d| d.bat_dau <= doan.bat_dau);
            r.doan.insert(i, doan);
        }
    }

    /// Đặt tốc độ đoạn `i` của ray (thời lượng đoạn = (ra − vao) · so_lap / toc_do). Tốc độ ≤ 0 / không hữu hạn,
    /// ray/đoạn ngoài → không đổi.
    pub fn dat_toc_do(&mut self, ray: usize, i: usize, toc_do: f64) {
        if !(toc_do.is_finite() && toc_do > 0.0) {
            return;
        }
        if let Some(d) = self.ray.get_mut(ray).and_then(|r| r.doan.get_mut(i)) {
            d.toc_do = toc_do;
        }
    }

    /// Đặt số lần lặp đoạn `i` của ray (0 → không đổi).
    pub fn dat_so_lap(&mut self, ray: usize, i: usize, so_lap: u32) {
        if so_lap == 0 {
            return;
        }
        if let Some(d) = self.ray.get_mut(ray).and_then(|r| r.doan.get_mut(i)) {
            d.so_lap = so_lap;
        }
    }
}
