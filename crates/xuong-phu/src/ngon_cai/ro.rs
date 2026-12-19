//! Luật "trọng số ngoài chuỗi rò lên ngón" (DA đợt 13, ngón cái): da nằm ở phần XA của đốt 1 một chuỗi ngón (dọc trục
//! đốt 1, lúc nghỉ) không được còn dính xương ngoài chuỗi (bàn, xương phụ của cẳng…) — phần đó chuyển sang các xương
//! của CHÍNH chuỗi theo tỉ lệ sẵn có ở đỉnh. Lý do (đo `xuong-do-da/tests/ngon_cai_cd.rs`): da quanh khớp thứ hai của
//! chuỗi (ngón cái: MCP, t ≈ 1 dọc đốt 1) còn 0,13–0,21 trọng số bàn ⇒ khi khớp gốc quay lớn (dạng CMC −38,8°) da ấy
//! bị bàn kéo lại ≈ 0,2·|p − Rp| ≈ 8 mm ⇒ lồi 7,3 mm, V ô đốt 2 1,37 ngay cả khi chỉ khớp gốc quay (khớp sau nghỉ).
//!
//! Luật (cấu trúc, không tên): chuỗi = `ngon::chuoi_ngon` của mỗi bàn; xương của chuỗi = cây con của đốt 1 (kể cả xương
//! phụ); "ngoài" = xương không thuộc chuỗi ngón nào. Ở đỉnh có trọng số chuỗi > 0 và ngoài > 0: phần chuyển
//! f = dốc(t; `doc`) · dốc(phần chuỗi; `chia`), t = (p − đầu đốt 1)·trục / dài đốt 1; trọng số chuỗi khác GIỮ NGUYÊN ⇒
//! da kẽ chung hai chuỗi không bị kéo. Không thêm cột vào hàng nào (số xương/đỉnh không tăng); hàng không đổi chép
//! nguyên bit. Tuỳ chọn `goc_lech` > 0: chỉ chuỗi có đốt 1 lệch hướng ≥ `goc_lech` rad với đốt 1 chuỗi kề gần nhất
//! (khớp gốc nhiều bậc tự do, đứng tách khỏi hàng ngón — ngón cái).

use xuong_kieu::kieu::{BoKhung, Da, NhanVat};

use crate::kieu::LoiPhu;
use crate::ngon::chuoi_ngon;

/// Cấu hình luật rò. `doc[1] <= 0` → TẮT (mặc định).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CauHinhRo {
    /// Dốc theo t dọc đốt 1: 0 ở t ≤ doc[0], đủ ở t ≥ doc[1] (smoothstep).
    pub doc: [f64; 2],
    /// Dốc theo phần chuỗi ở đỉnh (w chuỗi / tổng): 0 ở ≤ chia[0], đủ ở ≥ chia[1].
    pub chia: [f64; 2],
    /// Chỉ chuỗi có góc đốt 1 tới đốt 1 kề gần nhất ≥ `goc_lech` (rad); 0 = mọi chuỗi.
    pub goc_lech: f64,
    /// > 1: làm gắt tỉ lệ (chuỗi : ngoài) thay cho chuyển một chiều (`chia` bỏ qua); ≤ 1 = không.
    pub gat: f64,
}

impl CauHinhRo {
    pub fn tat(&self) -> bool {
        self.doc[1].partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
    }
}

/// smoothstep của x trên [a, b]; b ≤ a → bậc thang tại a.
pub fn doc(x: f64, [a, b]: [f64; 2]) -> f64 {
    if b <= a {
        return if x >= a { 1.0 } else { 0.0 };
    }
    let s = ((x - a) / (b - a)).clamp(0.0, 1.0);
    s * s * (3.0 - 2.0 * s)
}

/// Mã chuỗi của mỗi xương (cây con của đốt 1 mỗi chuỗi ngón), None = ngoài mọi chuỗi; kèm (bàn, đốt 1) mỗi chuỗi.
pub fn ma_chuoi(kh: &BoKhung) -> (Vec<Option<usize>>, Vec<(usize, usize)>) {
    let n = kh.so_xuong();
    let mut goc = Vec::new();
    let mut chu = vec![None; n];
    for b in 0..n {
        for c in chuoi_ngon(kh, b) {
            chu[c[0]] = Some(goc.len());
            goc.push((b, c[0]));
        }
    }
    loop {
        let mut doi = false;
        for j in 0..n {
            if chu[j].is_none() {
                if let Some(c) = kh.xuong[j].cha.and_then(|c| chu[c]) {
                    chu[j] = Some(c);
                    doi = true;
                }
            }
        }
        if !doi {
            return (chu, goc);
        }
    }
}

/// Góc (rad) giữa trục đốt 1 chuỗi `i` và đốt 1 của chuỗi cùng bàn có đầu gần nhất; không có chuỗi kề → 0.
pub fn goc_ke(kh: &BoKhung, goc: &[(usize, usize)], i: usize) -> f64 {
    let (b, d) = goc[i];
    let p = kh.dau(d);
    let ke = goc.iter().filter(|&&(b2, d2)| b2 == b && d2 != d)
        .min_by(|x, y| kh.dau(x.1).distance(p).total_cmp(&kh.dau(y.1).distance(p)));
    ke.map_or(0.0, |&(_, k)| {
        kh.xuong[d].nghi.y_axis.truncate().angle_between(kh.xuong[k].nghi.y_axis.truncate()) as f64
    })
}

/// Áp luật rò lên da của `nv`; trả (nhân vật mới, số đỉnh đổi mỗi chuỗi). Tắt → bản sao, không đổi.
pub fn don_ro(nv: &NhanVat, ch: &CauHinhRo) -> Result<(NhanVat, Vec<usize>), LoiPhu> {
    let (kh, da) = (&nv.khung, nv.da.as_ref().ok_or(LoiPhu::ThieuDa)?);
    let (chu, goc) = ma_chuoi(kh);
    let mut dem = vec![0; goc.len()];
    if ch.tat() || goc.is_empty() {
        return Ok((nv.clone(), dem));
    }
    let mut moi: Vec<Option<Vec<(u32, f64)>>> = vec![None; nv.dinh.len().min(da.so_dinh())];
    for (i, &(_, d)) in goc.iter().enumerate() {
        if ch.goc_lech > 0.0 && goc_ke(kh, &goc, i) < ch.goc_lech {
            continue;
        }
        let (p0, y) = (kh.dau(d).as_dvec3(), kh.xuong[d].nghi.y_axis.truncate().as_dvec3().normalize());
        let dai = kh.xuong[d].dai as f64;
        for (v, hang) in moi.iter_mut().enumerate() {
            let t = (nv.dinh[v].as_dvec3() - p0).dot(y) / dai;
            let ft = doc(t, ch.doc);
            if ft <= 0.0 {
                continue;
            }
            let cu = hang.is_some();
            let mut h = hang.take().unwrap_or_else(|| {
                let (xs, ws) = da.hang(v);
                xs.iter().zip(ws).map(|(&x, &w)| (x, w as f64)).collect()
            });
            let doi = chuyen(&mut h, &chu, i, ft, ch.chia, ch.gat);
            dem[i] += doi as usize;
            if doi || cu {
                *hang = Some(h);
            }
        }
    }
    let da_moi = dung_da(da, &moi);
    Ok((NhanVat { da: Some(da_moi), ..nv.clone() }, dem))
}

/// Chia lại phần (chuỗi `i` : ngoài) của một hàng (trong mỗi phần giữ tỉ lệ sẵn có); trả có đổi không.
/// `gat` ≤ 1: chuyển phần ngoài sang chuỗi theo dốc `chia`; `gat` > 1: làm GẮT tỉ lệ s ← sᵞ/(sᵞ + (1 − s)ᵞ) (đỉnh
/// nghiêng về chuỗi theo chuỗi hơn, đỉnh nghiêng về ngoài theo ngoài hơn).
fn chuyen(h: &mut [(u32, f64)], chu: &[Option<usize>], i: usize, ft: f64, chia: [f64; 2], gat: f64) -> bool {
    let la = |x: u32, c: Option<usize>| chu.get(x as usize).copied().flatten() == c;
    let w_chuoi: f64 = h.iter().filter(|e| la(e.0, Some(i))).map(|e| e.1).sum();
    let w_ngoai: f64 = h.iter().filter(|e| la(e.0, None)).map(|e| e.1).sum();
    let tong: f64 = h.iter().map(|e| e.1).sum();
    if w_chuoi <= 0.0 || w_ngoai <= 0.0 || tong <= 0.0 {
        return false;
    }
    let cap = w_chuoi + w_ngoai;
    let s = w_chuoi / cap;
    let s_moi = if gat > 1.0 {
        let (a, b) = (s.powf(gat), (1.0 - s).powf(gat));
        s + ft * (a / (a + b) - s)
    } else {
        s + ft * doc(w_chuoi / tong, chia) * (1.0 - s)
    };
    if (s_moi - s).abs() <= 1e-12 {
        return false;
    }
    let (kc, kn) = (s_moi / s, (1.0 - s_moi) / (1.0 - s));
    for e in h.iter_mut() {
        if la(e.0, None) {
            e.1 *= kn;
        } else if la(e.0, Some(i)) {
            e.1 *= kc;
        }
    }
    true
}

/// Da mới: hàng `None` chép nguyên bit từ `da`; hàng đổi ghi f32 xếp giảm dần (ổn định), bỏ ô ≤ 1e-9.
fn dung_da(da: &Da, moi: &[Option<Vec<(u32, f64)>>]) -> Da {
    let mut ra = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    for v in 0..da.so_dinh() {
        match moi.get(v).and_then(|h| h.as_ref()) {
            Some(h) => {
                let mut h = h.clone();
                h.sort_by(|a, b| b.1.total_cmp(&a.1));
                for &(x, w) in h.iter().filter(|e| e.1 > 1e-9) {
                    ra.xuong.push(x);
                    ra.trong_so.push(w as f32);
                }
            }
            None => {
                let (xs, ws) = da.hang(v);
                ra.xuong.extend_from_slice(xs);
                ra.trong_so.extend_from_slice(ws);
            }
        }
        ra.con_tro.push(ra.xuong.len() as u32);
    }
    ra
}
