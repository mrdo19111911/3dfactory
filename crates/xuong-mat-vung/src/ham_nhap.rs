//! Lưỡi mềm và hạ tách khớp của vùng hàm (MAT-5.7; người dùng duyệt "Có, áp A + B" 2026-12-12; mặc định BẬT,
//! đặt `luoi_goc` = 1 và `ha_tach` = 0 thì về vùng hàm cũ 2 xương). Luật chung:
//! - A "lưỡi mềm về gốc khi há": trọng số há của đỉnh lưỡi = r + (1 − r)·em(t / `luoi_mem`), t = khoảng từ gốc lưỡi
//!   (z nhỏ nhất của khối lưỡi) về đầu lưỡi (z lớn nhất) chia chiều dài. Lưỡi nghe `ham` (há + trượt)
//!   trọng số w và xương phụ `ham.luoi.goc` (chỉ trượt) trọng số 1 − w ⇒ khi há gốc lưỡi ở lại (không bị
//!   quét vào vách họng); khi trượt hai xương như nhau nên lưỡi đi CỨNG theo hàm.
//! - B "hạ tách khớp cắn": jawForward/Left/Right cộng dời −y = `ha_tach`·em(s / `ha_tach_den`), s = max trọng số ba núm
//!   trượt — hàm dưới hạ qua độ cắn phủ trước khi trượt (dẫn hướng răng cửa/răng nanh). Lưu trong bảng lái bằng dòng
//!   đánh dấu ở xương ảo `MOC_TACH` (ngoài tầm xương nên `lai_theo_bang` bỏ qua); cộng cho mọi xương theo hàm.

use crate::ham_kieu::{HinhHam, ThamSoHam, XUONG_HAM};
use crate::kieu::{BangLai, NutArkit, RaVung, TrongNut, Trs, Vec3, XuongMat};

/// Xương ảo mang dòng đánh dấu B (≥ số xương thật nên trộn thường bỏ qua).
pub const MOC_TACH: u16 = 900;
/// Xương phụ của lưỡi: chỉ trượt (không há).
pub const XUONG_LUOI_GOC: usize = 2;
const NUT_TRUOT: [NutArkit; 3] = [NutArkit::JawForward, NutArkit::JawLeft, NutArkit::JawRight];

fn em(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A: làm mềm trọng số lưỡi `luoi` (đang = 1) theo chiều trước–sau. Không làm gì khi `luoi_goc` ≥ 1.
pub fn mem_luoi(dinh: &[Vec3], luoi: &[u32], ts: &ThamSoHam, w: &mut [f32]) {
    if ts.luoi_goc >= 1.0 || luoi.is_empty() {
        return;
    }
    let (lo, hi) = luoi.iter().fold((f32::MAX, f32::MIN), |(a, b), &i| (a.min(dinh[i as usize].z), b.max(dinh[i as usize].z)));
    let dai = (hi - lo).max(1e-9);
    for &i in luoi {
        let t = (dinh[i as usize].z - lo) / dai;
        w[i as usize] = ts.luoi_goc + (1.0 - ts.luoi_goc) * em(t / ts.luoi_mem.max(1e-6));
    }
}

/// Bán kính (m) của luật "da sát răng trên theo răng trên".
pub const R_DA_RANG: f32 = 0.005;

/// Da trong miệng sát răng TRÊN (gần răng trên hơn răng dưới, cách < `R_DA_RANG`) theo hàm ít đi: w ×= em(d / R)
/// (2026-12-12, người dùng: sửa cặp da–răng trên khi jawLeft bằng trọng số da) — da lót má cạnh răng nanh/răng hàm
/// trên trọng số ~0,45 bị kéo nửa đường hàm trượt ngang vào mặt ngoài răng trên. Lấy trung bình gương sau đó.
/// KHÔNG đổi trọng số xương (một xương `ham` lái cả há lẫn trượt: jawOpen giãn 5,38× > 5×, khe mouthClose 0,571 mm);
/// chỉ dùng phần giảm cho hình sửa TRƯỢT ngang `ham_da_cham`.
pub fn da_gan_rang_tren(nen: &crate::vung_chung::NenVung, rang: &crate::ham_kieu::RangHam, w: &mut [f32]) {
    if rang.tren.is_empty() {
        return;
    }
    let o = |p: Vec3| ((p.x / R_DA_RANG).floor() as i32, (p.y / R_DA_RANG).floor() as i32, (p.z / R_DA_RANG).floor() as i32);
    let mut bam: std::collections::HashMap<(i32, i32, i32), Vec<(u32, bool)>> = std::collections::HashMap::new();
    for (ds, tren) in [(&rang.tren, true), (&rang.duoi, false)] {
        ds.iter().for_each(|&i| bam.entry(o(nen.dinh[i as usize])).or_default().push((i, tren)));
    }
    let goc = w.to_vec();
    for i in (0..w.len()).filter(|&i| nen.la_da[i] && goc[i] > 0.0) {
        let p = nen.dinh[i];
        let (x, y, z) = o(p);
        let (mut dt, mut dd) = (f32::MAX, f32::MAX);
        for k in (x - 1..=x + 1).flat_map(|a| (y - 1..=y + 1).flat_map(move |b| (z - 1..=z + 1).map(move |c| (a, b, c)))) {
            for &(j, tren) in bam.get(&k).map_or(&[][..], |v| v.as_slice()) {
                let d = nen.dinh[j as usize].distance(p);
                if tren { dt = dt.min(d) } else { dd = dd.min(d) }
            }
        }
        if dt < R_DA_RANG && dt < dd {
            w[i] = goc[i] * em(dt / R_DA_RANG);
        }
    }
    let moi = w.to_vec();
    for (i, c) in nen.cap.iter().enumerate() {
        if let Some(j) = *c {
            if nen.la_da[i] && nen.la_da[j as usize] && (moi[i] != goc[i] || moi[j as usize] != goc[j as usize]) {
                w[i] = 0.5 * (moi[i] + moi[j as usize]);
            }
        }
    }
}

/// A: thêm xương phụ `ham.luoi.goc` (chép đầu/đuôi của `ham`). Trả cờ "đỉnh lưỡi" (rỗng khi A tắt).
pub fn them_xuong_luoi(xuong: &mut Vec<XuongMat>, h: &HinhHam, ts: &ThamSoHam) -> Vec<bool> {
    if ts.luoi_goc >= 1.0 || h.rang.luoi.is_empty() || xuong.len() != XUONG_LUOI_GOC {
        return Vec::new();
    }
    let mut x = xuong[XUONG_HAM].clone();
    x.ten = "ham.luoi.goc".into();
    xuong.push(x);
    let mut la = vec![false; h.w.len()];
    h.rang.luoi.iter().for_each(|&i| la[i as usize] = true);
    la
}

/// Dòng bảng lái thêm: A (khi có `ham.luoi.goc`) — chép dòng núm trượt của `ham`; B — dòng đánh dấu
/// t = (0, −ha_tach, ha_tach_den) mỗi núm trượt.
pub fn them_dong(bang: &mut BangLai, ts: &ThamSoHam, so_xuong: usize) {
    if so_xuong > XUONG_LUOI_GOC {
        let truot: Vec<_> = bang.dong.iter().filter(|d| d.1 == XUONG_HAM as u16 && NUT_TRUOT.contains(&d.0)).map(|d| (d.0, XUONG_LUOI_GOC as u16, d.2)).collect();
        bang.dong.extend(truot);
    }
    if ts.ha_tach > 0.0 {
        bang.dong.extend(NUT_TRUOT.map(|n| (n, MOC_TACH, Trs { t: Vec3::new(0.0, -ts.ha_tach, ts.ha_tach_den), ..Trs::DON_VI })));
    }
}
/// B: dời thêm của các xương theo hàm ở trọng số `w` (0 khi bảng không có dòng đánh dấu).
pub fn doi_tach(bang: &BangLai, w: &TrongNut) -> Vec3 {
    let mut s = 0.0f32;
    let mut moc = None;
    for (n, b, t) in &bang.dong {
        if *b == MOC_TACH {
            s = s.max(w[n.chi_so()].clamp(0.0, 1.0));
            moc = Some(t.t);
        }
    }
    moc.map_or(Vec3::ZERO, |m| Vec3::Y * m.y * em(s / m.z.max(1e-6)))
}

/// Trường delta LBS đủ mọi xương (cho `truong_ham` khi lưỡi nghe thêm xương phụ).
pub fn truong_lbs(ra: &RaVung, tt: &[Trs], nen: &[Vec3]) -> Vec<Vec3> {
    let dau: Vec<Vec3> = ra.xuong.iter().map(|x| x.dau.vi_tri(nen)).collect();
    (0..nen.len())
        .map(|i| {
            let (xs, ws) = ra.da.hang(i);
            let p = nen[i];
            xs.iter().zip(ws).map(|(&b, &k)| (dau[b as usize] + tt[b as usize].r * (tt[b as usize].s * (p - dau[b as usize])) + tt[b as usize].t - p) * k).sum()
        })
        .collect()
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::ham::{dung_ham, VungHam};
    use crate::kieu::VungMat;

    #[test]
    fn tat_ve_ban_cu_hai_xuong() {
        let g = crate::ham_gia::dau_gia_ham();
        let vao = g.vao(xuong_mat::kieu::Muc::Phim);
        let tat = ThamSoHam { luoi_goc: 1.0, ha_tach: 0.0, ..Default::default() };
        let (ra, h) = dung_ham(&vao, &tat).unwrap();
        assert_eq!((ra.xuong.len(), ra.bang.dong.len()), (2, 4));
        assert!(h.rang.luoi.iter().all(|&i| h.w[i as usize] == 1.0));
        assert!(doi_tach(&ra.bang, &[1.0; 52]) == Vec3::ZERO);
    }

    #[test]
    fn mac_dinh_ha_va_mem() {
        let g = crate::ham_gia::dau_gia_ham();
        let vao = g.vao(xuong_mat::kieu::Muc::Phim);
        let ts = ThamSoHam::default();
        let (ra, h) = dung_ham(&vao, &ts).unwrap();
        assert_eq!(ra.xuong.len(), 3);
        let wl: Vec<f32> = h.rang.luoi.iter().map(|&i| h.w[i as usize]).collect();
        assert!(wl.iter().all(|x| (0.0..=1.0).contains(x)) && wl.iter().any(|&x| x < 0.1) && wl.iter().any(|&x| x == 1.0));
        let mut w = [0.0f32; 52];
        w[NutArkit::JawLeft.chi_so()] = 1.0;
        let mut tt = vec![Trs::DON_VI; ra.xuong.len()];
        VungHam.lai(&ra, &w, &mut tt);
        assert!((tt[1].t.y + ts.ha_tach).abs() < 1e-7, "{:?}", tt[1].t);
        assert_eq!(tt[XUONG_HAM], tt[XUONG_LUOI_GOC], "trượt: lưỡi cứng theo hàm");
    }
}
