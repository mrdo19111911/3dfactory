//! Cắt một đoạn trên ray tại một thời điểm (thành các đoạn liền nhau; ghép lại = gốc).
//!
//! Đoạn lặp 1 lần → hai đoạn [vao, x] và [x, ra] (x = giây nguồn tại điểm cắt). Đoạn lặp n lần, cắt trong lần
//! k → tối đa bốn đoạn: k lần đủ, [vao, x], [x, ra], n − k − 1 lần đủ (lần nào rỗng thì bỏ). Trộn vào giữ ở
//! đoạn đầu, trộn ra giữ ở đoạn cuối; đường dốc trộn vắt qua điểm cắt KHÔNG đổi: đoạn nào còn nằm trong vùng dốc mang dấu âm (phần nối tiếp, xem
//! `ray::doc_vao`/`doc_ra`) nên dốc vẫn tính từ mốc gốc; `ghep` trả lại đúng tham số gốc.

use super::ray::{doc_ra, doc_vao, giay_nguon, ket_thuc};
use crate::kieu::{DoanClip, DongThoiGian};

/// Sai số thời gian (giây) coi như trùng.
const TRUNG: f64 = 1e-9;

fn gan(a: f64, b: f64) -> bool {
    (a - b).abs() <= TRUNG * (1.0 + a.abs().max(b.abs()))
}

/// Tách đoạn `ds[i]` tại giây `t` (đã biết bat_dau < t < kết thúc).
fn tach(ds: &[DoanClip], i: usize, t: f64) -> Vec<DoanClip> {
    let d = &ds[i];
    let l = d.ra - d.vao;
    let s = (t - d.bat_dau) * d.toc_do;
    let k = ((s / l).floor() as u32).min(d.so_lap - 1);
    let x = giay_nguon(d, t);
    let mut ra = Vec::new();
    let mut moc = d.bat_dau;
    let mut them = |vao: f64, ra_: f64, lap: u32, ra_vec: &mut Vec<DoanClip>| {
        if lap == 0 || ra_ <= vao {
            return;
        }
        let doan = DoanClip { vao, ra: ra_, bat_dau: moc, so_lap: lap, tron_vao: 0.0, tron_ra: 0.0, ..d.clone() };
        moc = ket_thuc(&doan);
        ra_vec.push(doan);
    };
    them(d.vao, d.ra, k, &mut ra);
    them(d.vao, x, 1, &mut ra);
    let tai_t = ra.len();
    them(x, d.ra, 1, &mut ra);
    them(d.vao, d.ra, d.so_lap - k - 1, &mut ra);
    // Điểm cắt đúng `t` (tránh trôi số học).
    if let Some(b) = ra.get_mut(tai_t) {
        b.bat_dau = t;
    }
    // Dốc trộn: đoạn đầu/cuối giữ dấu của đoạn gốc; đoạn khác còn nằm trong dốc → phần nối tiếp (âm).
    let vao = doc_vao(ds, i);
    let dau_ra = doc_ra(ds, i);
    let n = ra.len();
    for (j, p) in ra.iter_mut().enumerate() {
        p.tron_vao = match vao {
            Some((b, l)) if p.bat_dau < b + l - TRUNG => if j == 0 && d.tron_vao > 0.0 { l } else { -l },
            _ => 0.0,
        };
        p.tron_ra = match dau_ra {
            Some((e, l)) if ket_thuc(p) > e - l + TRUNG => if j + 1 == n && d.tron_ra > 0.0 { l } else { -l },
            _ => 0.0,
        };
    }
    ra
}

impl DongThoiGian {
    /// Cắt đoạn đang phủ `giay` trên ray `ray` thành các đoạn liền nhau (xem doc đầu file). Không có đoạn nào
    /// phủ (hoặc `giay` trùng đầu/cuối đoạn) / ray ngoài / giây không hữu hạn → không đổi.
    pub fn cat(&mut self, ray: usize, giay: f64) {
        let Some(r) = self.ray.get_mut(ray) else { return };
        if !giay.is_finite() {
            return;
        }
        let Some(i) = r.doan.iter().position(|d| d.bat_dau + TRUNG < giay && giay < ket_thuc(d) - TRUNG) else {
            return;
        };
        let moi = tach(&r.doan, i, giay);
        r.doan.splice(i..=i, moi);
    }

    /// Ghép đoạn `i` với đoạn `i + 1` của ray nếu chúng liền nhau (thời gian và nguồn) và cùng nguồn/tốc độ;
    /// trả có ghép được không. Hai kiểu ghép: nối đoạn nguồn ([a, x] + [x, b], lặp 1 lần) hoặc cộng số lần lặp
    /// (cùng [vao, ra]); nối được cả lần lặp dở ([vao, x] + [x, ra] của cùng vòng).
    pub fn ghep(&mut self, ray: usize, i: usize) -> bool {
        let Some(r) = self.ray.get_mut(ray) else { return false };
        let (Some(a), Some(b)) = (r.doan.get(i), r.doan.get(i + 1)) else { return false };
        if a.nguon != b.nguon || a.toc_do != b.toc_do || !gan(ket_thuc(a), b.bat_dau) {
            return false;
        }
        let gop = if a.so_lap == 1 && b.so_lap == 1 && gan(a.ra, b.vao) {
            DoanClip { ra: b.ra, ..a.clone() }
        } else if gan(a.vao, b.vao) && gan(a.ra, b.ra) {
            DoanClip { so_lap: a.so_lap + b.so_lap, ..a.clone() }
        } else {
            return false;
        };
        let gop = DoanClip { tron_ra: b.tron_ra, ..gop };
        r.doan.splice(i..=i + 1, [gop]);
        true
    }
}
