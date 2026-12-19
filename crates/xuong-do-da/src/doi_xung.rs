//! Lệch trái/phải ở tư thế đối xứng: đỉnh soi gương qua mặt x = 0 (hệ glTF) so với đỉnh đối xứng của nó.
//! Chuyển từ Python `_sinh_da_do_chi_so.lech_trai_phai` + `_sinh_da_do_dung.doi_xung` (cKDTree láng giềng gần nhất
//! của ảnh gương, KHÔNG có dung sai — ở đây `dung_sai` = ∞ cho cùng kết quả). Láng giềng gần nhất bằng cây k-d
//! chính xác (không xấp xỉ, tất định); hoà khoảng cách thì lấy chỉ số nhỏ nhất — trùng vét cạn từng bit. Bản trước
//! dùng lưới ô nở vòng O(k³) nên đỉnh không có ảnh gương gần (khối lệch một bên) làm treo > 10 phút (DA-3.12).

use xuong_kieu::kieu::*;

/// Đoạn ≤ LA đỉnh là lá (quét thẳng).
const LA: usize = 8;

/// Cây k-d ngầm trên mảng chỉ số: đoạn `[lo, hi)` có nút giữa `lo + (hi − lo)/2`, trục chia `truc[nút]`.
/// Đỉnh không hữu hạn (NaN/∞) nằm riêng ở `le`, quét thẳng mỗi lần tìm (giữ đúng ngữ nghĩa vét cạn).
struct CayKd {
    id: Vec<u32>,
    truc: Vec<u8>,
    le: Vec<u32>,
}

/// Xếp `id` thành cây: trung vị theo trục rộng nhất (hoà → chỉ số nhỏ hơn đứng trước), đệ quy hai nửa.
fn chia(dinh: &[DVec3], id: &mut [u32], truc: &mut [u8]) {
    if id.len() <= LA {
        return;
    }
    let (mut lo, mut hi) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
    for &i in id.iter() {
        (lo, hi) = (lo.min(dinh[i as usize]), hi.max(dinh[i as usize]));
    }
    let r = hi - lo;
    let a = if r.x >= r.y && r.x >= r.z { 0 } else if r.y >= r.z { 1 } else { 2 };
    let giua = id.len() / 2;
    id.select_nth_unstable_by(giua, |&i, &j| dinh[i as usize][a].total_cmp(&dinh[j as usize][a]).then(i.cmp(&j)));
    truc[giua] = a as u8;
    let (l, p) = id.split_at_mut(giua);
    let (tl, tp) = truc.split_at_mut(giua);
    chia(dinh, l, tl);
    chia(dinh, &mut p[1..], &mut tp[1..]);
}

/// Xét đỉnh `j` cho điểm `q`: gần hơn, hoặc hoà mà chỉ số nhỏ hơn → thay.
fn xet(dinh: &[DVec3], q: DVec3, j: u32, tot: &mut (f64, u32)) {
    let d = (dinh[j as usize] - q).length_squared();
    if d < tot.0 || (d == tot.0 && j < tot.1) {
        *tot = (d, j);
    }
}

impl CayKd {
    fn dung(dinh: &[DVec3]) -> CayKd {
        let (mut id, le): (Vec<u32>, Vec<u32>) = (0..dinh.len() as u32).partition(|&i| dinh[i as usize].is_finite());
        let mut truc = vec![0u8; id.len()];
        chia(dinh, &mut id, &mut truc);
        CayKd { id, truc, le }
    }

    /// Tìm trong đoạn `[lo, hi)`. Cắt nhánh xa chỉ khi khoảng cách tới mặt chia BÌNH PHƯƠNG > tốt nhất (ngặt), nên
    /// mọi đỉnh hoà vẫn được xét; làm tròn đơn điệu nên phép cắt không bỏ sót đỉnh nào vét cạn sẽ chọn.
    fn tim(&self, dinh: &[DVec3], q: DVec3, lo: usize, hi: usize, tot: &mut (f64, u32)) {
        if hi - lo <= LA {
            for &j in &self.id[lo..hi] {
                xet(dinh, q, j, tot);
            }
            return;
        }
        let giua = lo + (hi - lo) / 2;
        let j = self.id[giua];
        xet(dinh, q, j, tot);
        let a = self.truc[giua] as usize;
        let dd = q[a] - dinh[j as usize][a];
        let ((g0, g1), (x0, x1)) = if dd < 0.0 { ((lo, giua), (giua + 1, hi)) } else { ((giua + 1, hi), (lo, giua)) };
        self.tim(dinh, q, g0, g1, tot);
        if !(dd * dd > tot.0) {
            self.tim(dinh, q, x0, x1, tot);
        }
    }

    /// Đỉnh gần `q` nhất trong khoảng `dung_sai` (hoà → chỉ số nhỏ nhất).
    fn gan_nhat(&self, dinh: &[DVec3], q: DVec3, dung_sai: f64) -> Option<u32> {
        let mut tot = (f64::INFINITY, u32::MAX);
        self.tim(dinh, q, 0, self.id.len(), &mut tot);
        for &j in &self.le {
            xet(dinh, q, j, &mut tot);
        }
        (tot.1 != u32::MAX && tot.0.sqrt() <= dung_sai).then_some(tot.1)
    }
}

/// Bản f64 của [`bang_doi`]; `dung_sai` = ∞ → như cKDTree của Python (luôn có cặp).
pub fn bang_doi_f64(dinh_nghi: &[DVec3], dung_sai: f64) -> Vec<Option<u32>> {
    let l = CayKd::dung(dinh_nghi);
    dinh_nghi.iter().map(|p| l.gan_nhat(dinh_nghi, DVec3::new(-p.x, p.y, p.z), dung_sai)).collect()
}

/// Bảng đỉnh đối xứng: `doi[i]` = đỉnh gần ảnh gương (−x, y, z) của đỉnh `i` nhất LÚC NGHỈ, nếu cách ≤ `dung_sai` (m).
pub fn bang_doi(dinh_nghi: &[Vec3], dung_sai: f32) -> Vec<Option<u32>> {
    let d: Vec<DVec3> = dinh_nghi.iter().map(|p| p.as_dvec3()).collect();
    bang_doi_f64(&d, dung_sai as f64)
}

/// Bản f64 của [`lech_trai_phai`] (m).
pub fn lech_trai_phai_f64(dinh_moi: &[DVec3], doi: &[Option<u32>], chon: &[u32]) -> f64 {
    let mut m = 0.0f64;
    for &i in chon {
        if let Some(j) = doi[i as usize] {
            let (p, g) = (dinh_moi[i as usize], dinh_moi[j as usize]);
            m = m.max(DVec3::new(-g.x - p.x, g.y - p.y, g.z - p.z).length());
        }
    }
    m
}

/// max |gương(dinh_moi[doi[i]]) − dinh_moi[i]| (m) trên các đỉnh `chon` có đỉnh đối xứng (không có → 0).
pub fn lech_trai_phai(dinh_moi: &[Vec3], doi: &[Option<u32>], chon: &[u32]) -> f32 {
    let d: Vec<DVec3> = dinh_moi.iter().map(|p| p.as_dvec3()).collect();
    lech_trai_phai_f64(&d, doi, chon) as f32
}
