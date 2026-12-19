//! Kc LIÊN TỤC theo lưới áo cho vừa dáng (VAI-2.3): mỗi đỉnh áo chọn một tam giác thân để đo (kc có dấu, hướng
//! thoát), sao cho hai đỉnh kề chọn hai vùng thân kề nhau.
//!
//! Vì sao: áo gốc (đã co giãn theo chiều cao) nằm SÂU trong thân đích hàng chục mm. Đẩy theo mặt thân GẦN NHẤT làm
//! hai đỉnh kề thoát ra hai phía khác nhau (hai đùi, thân ↔ cánh tay) → cạnh giãn ×10–×100, tam giác bắc cầu qua da.
//! Luật chung (ý `bam_mat_chon`, bản cho đỉnh nằm trong thân):
//! 1. Đỉnh NGOÀI thân (kc ≥ 0) xử lý trước, gần thân trước (sắp (kc, chỉ số)): tam giác gần nhất riêng, hoặc tam
//!    giác ĐI BỘ (tham lam trên lưới thân) từ tam giác của đỉnh kề đã chọn nếu không xa hơn quá dung sai.
//! 2. Đỉnh TRONG thân lan từ biên vào sâu (hàng đợi ưu tiên (độ sâu, chỉ số), chỉ đỉnh có láng giềng đã chọn):
//!    KẾ THỪA phía thoát — tam giác đi bộ từ tam giác của láng giềng, trừ khi xa hơn kc riêng quá `TRAN_KE`.
//!    Vùng không chạm biên: hạt giống là đỉnh nông nhất, dùng tam giác riêng.
//! 3. Đỉnh trùng vị trí (đường may, < `GOP_TRUNG`) coi như kề nhau khi lan.
//! Kc với tam giác đã chọn: q = điểm gần nhất, dấu theo pháp tuyến tam giác, hướng thoát = ±(p − q)/|p − q|. Đỉnh giữ
//! tam giác gần nhất riêng dùng thẳng kết quả trường kc (`TruongKc`). Thứ tự cố định, không HashMap → lặp lại bit.

use crate::bam_mat_than::ThanBam;
use crate::kieu::{TruongKc, Vec3};
use crate::vua_dang_tron::KeDinh;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use xuong_va_cham::kc_luoi::diem_gan_tam_giac;

/// Bán kính tìm tam giác gần nhất riêng (m).
pub const BAN_KINH: f32 = 0.2;
/// Đỉnh ngoài thân: nhận tam giác đi bộ nếu kc ≤ kc riêng·(1 + DUNG_SAI_TI) + DUNG_SAI_KC (như `ThamSoBamMat`).
pub const DUNG_SAI_TI: f32 = 0.5;
pub const DUNG_SAI_KC: f32 = 0.003;
/// Đỉnh trong thân: nhận tam giác đi bộ nếu kc ≤ kc riêng + TRAN_KE (m).
pub const TRAN_KE: f32 = 0.06;
/// Đỉnh cách nhau dưới mức này (m) coi là trùng.
pub const GOP_TRUNG: f32 = 1e-4;

/// Cặp đỉnh trùng vị trí (i < j), sắp tăng: quét theo x đã sắp (không băm).
pub fn cap_trung(dinh: &[Vec3]) -> Vec<(u32, u32)> {
    let mut thu: Vec<u32> = (0..dinh.len() as u32).filter(|&i| dinh[i as usize].is_finite()).collect();
    thu.sort_by(|&a, &b| dinh[a as usize].x.total_cmp(&dinh[b as usize].x).then(a.cmp(&b)));
    let mut cap = Vec::new();
    for k in 0..thu.len() {
        let p = dinh[thu[k] as usize];
        for &j in &thu[k + 1..] {
            let q = dinh[j as usize];
            if q.x - p.x >= GOP_TRUNG {
                break;
            }
            if p.distance(q) < GOP_TRUNG {
                cap.push((thu[k].min(j), thu[k].max(j)));
            }
        }
    }
    cap.sort_unstable();
    cap
}

/// Kề dùng để lan: cạnh tam giác + cặp đỉnh trùng.
pub fn ke_lan(so_dinh: usize, tam: &[[u32; 3]], trung: &[(u32, u32)]) -> KeDinh {
    let mut t: Vec<[u32; 3]> = tam.to_vec();
    t.extend(trung.iter().map(|&(a, b)| [a, b, b]));
    KeDinh::moi(so_dinh, &t)
}

/// (kc có dấu, hướng thoát đơn vị) của p đối với tam giác t.
pub fn kc_tam(tb: &ThanBam, p: Vec3, t: u32) -> (f32, Vec3) {
    let [a, b, c] = tb.tam[t as usize].map(|i| tb.dinh[i as usize]);
    let q = diem_gan_tam_giac(p, a, b, c).0;
    let n = tb.mat[t as usize].n;
    let v = p - q;
    let l = v.length();
    let ngoai = v.dot(n) >= 0.0;
    let huong = if l > 1e-9 { v / l } else { n };
    if ngoai { (l, huong) } else { (-l, if l > 1e-9 { -huong } else { n }) }
}

/// Tam giác đi bộ tốt nhất (kc², tam giác) từ các láng giềng đã chọn của đỉnh i. Láng giềng "xa" (chưa tính tam
/// giác, `luoi`) được tính tam giác gần nhất riêng lúc cần.
fn di_tu_ke(tb: &ThanBam, dinh: &[Vec3], i: usize, ke: &KeDinh, chon: &mut [Option<u32>], luoi: &mut [bool]) -> Option<(f32, u32)> {
    let mut tot: Option<(f32, u32)> = None;
    for &j in ke.cua(i) {
        let j = j as usize;
        if luoi[j] {
            luoi[j] = false;
            chon[j] = rieng(tb, dinh[j]);
        }
        if let Some(tj) = chon[j] {
            let x = tb.di_bo(dinh[i], tj, |_| true);
            if tot.is_none_or(|y| x < y) {
                tot = Some(x);
            }
        }
    }
    tot
}

fn rieng(tb: &ThanBam, p: Vec3) -> Option<u32> {
    tb.gan_nhat_loc(p, BAN_KINH, |_| true).map(|x| x.1)
}

/// Kc liên tục mỗi đỉnh (luật ở đầu tệp); None = đỉnh/kc không hữu hạn. Đỉnh ngoài thân có kc ≥ `nguong_xa` giữ
/// kc của trường (không chọn lại; chỉ là nguồn lan) — `f32::INFINITY` = chọn lại mọi đỉnh ngoài.
pub fn kc_lien_tuc(dinh: &[Vec3], ke: &KeDinh, tb: &ThanBam, kc: &dyn TruongKc, nguong_xa: f32) -> Vec<Option<(f32, Vec3)>> {
    chon_lien_tuc(dinh, ke, tb, kc, nguong_xa).0
}

/// Như `kc_lien_tuc`, trả thêm tam giác đã chọn mỗi đỉnh (chẩn đoán).
pub fn chon_lien_tuc(dinh: &[Vec3], ke: &KeDinh, tb: &ThanBam, kc: &dyn TruongKc, nguong_xa: f32)
    -> (Vec<Option<(f32, Vec3)>>, Vec<Option<u32>>) {
    let n = dinh.len();
    let mut ra: Vec<Option<(f32, Vec3)>> = vec![None; n];
    for i in 0..n {
        if dinh[i].is_finite() {
            let (d, v) = kc.kc(dinh[i]);
            if d.is_finite() && v.is_finite() {
                ra[i] = Some((d, v));
            }
        }
    }
    let mut chon: Vec<Option<u32>> = vec![None; n];
    let mut xong = vec![false; n];
    let mut luoi = vec![false; n];
    // 1. Đỉnh ngoài thân, gần trước; đỉnh xa: chỉ đánh dấu (tam giác tính lúc cần).
    let mut ngoai: Vec<u32> = (0..n as u32).filter(|&i| ra[i as usize].is_some_and(|x| x.0 >= 0.0)).collect();
    ngoai.sort_by(|&a, &b| ra[a as usize].unwrap().0.total_cmp(&ra[b as usize].unwrap().0).then(a.cmp(&b)));
    for &i in &ngoai {
        let i = i as usize;
        let dr = ra[i].unwrap().0;
        xong[i] = true;
        if dr >= nguong_xa {
            luoi[i] = true;
            continue;
        }
        match di_tu_ke(tb, dinh, i, ke, &mut chon, &mut luoi) {
            Some((d2, t)) if d2.sqrt() <= dr * (1.0 + DUNG_SAI_TI) + DUNG_SAI_KC => {
                chon[i] = Some(t);
                ra[i] = Some(kc_tam(tb, dinh[i], t));
            }
            _ => chon[i] = rieng(tb, dinh[i]),
        }
    }
    // 2. Đỉnh trong thân: lan từ biên vào sâu (độ sâu ban đầu; NaN = không thuộc tập trong).
    let sau: Vec<f32> = ra.iter().map(|x| x.filter(|y| y.0 < 0.0).map_or(f32::NAN, |y| -y.0)).collect();
    let mut trong: Vec<u32> = (0..n as u32).filter(|&i| !sau[i as usize].is_nan()).collect();
    trong.sort_by(|&a, &b| sau[a as usize].total_cmp(&sau[b as usize]).then(a.cmp(&b)));
    let mut hang: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();
    let day_ke = |i: usize, hang: &mut BinaryHeap<Reverse<(u32, u32)>>, xong: &[bool]| {
        for &j in ke.cua(i) {
            if !xong[j as usize] && !sau[j as usize].is_nan() {
                hang.push(Reverse((sau[j as usize].to_bits(), j)));
            }
        }
    };
    for &i in &ngoai {
        day_ke(i as usize, &mut hang, &xong);
    }
    let mut con = 0usize;
    loop {
        let i = match hang.pop() {
            Some(Reverse((_, i))) => i as usize,
            None => {
                while con < trong.len() && xong[trong[con] as usize] {
                    con += 1;
                }
                let Some(&i) = trong.get(con) else { break };
                i as usize
            }
        };
        if xong[i] {
            continue;
        }
        xong[i] = true;
        let dr = sau[i];
        match di_tu_ke(tb, dinh, i, ke, &mut chon, &mut luoi) {
            Some((d2, t)) if d2.sqrt() <= dr + TRAN_KE => {
                chon[i] = Some(t);
                ra[i] = Some(kc_tam(tb, dinh[i], t));
            }
            _ => chon[i] = rieng(tb, dinh[i]),
        }
        day_ke(i, &mut hang, &xong);
    }
    (ra, chon)
}
