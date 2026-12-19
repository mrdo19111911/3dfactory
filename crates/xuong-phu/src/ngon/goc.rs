//! Khớp GỐC ngón GỌN XƯƠNG (DA-2.10 vòng 5, tuỳ chọn `CauHinhNgon::goc_gon`). Khớp gốc = (bàn → đốt 1), "bàn" là xương
//! có ≥ `nhan::SO_NGON_MIN` chuỗi con (nhận theo cấu trúc, `nhan::chuoi_ngon`). Khác bản lề vòng × múi:
//! 1. MỘT vòng (phần gập f = ½), chỉ HAI múi lòng / lưng (±n). n ⟂ trục đốt 1 và ⟂ "đường đốt tay" (hướng tới đầu
//!    chuỗi kề gần nhất); chọn trong cặp trục múi (X hay Z của đốt 1) cặp ít song song với đường đốt tay hơn.
//! 2. Phần vòng của đỉnh nằm ở HAI BÊN (phía chuỗi kề, trọng số múi (u·s)²) không có xương: trả ½ về họ trên, ½ về họ
//!    dưới (= cùng phần gập ½ nhưng không đẩy K, không xoay quanh tâm riêng) — da kẽ không bị hai múi bên của hai
//!    ngón kề đẩy vào nhau.
//! 3. Dải nới đỉnh chưa dính đốt 1 (lòng bàn) chỉ theo phần `hai_phia` (`trong_so_goc`): 1 (như bản lề) kéo da lòng
//!    bàn theo mọi ngón → V gốc giữa 1,4–1,6, lồi út 9,6 mm; 0 → V gốc 0,72–0,91; ½ (`GOC_GON`) → V 0,82–0,99.
//! 4. Tuỳ chọn thử `ke` (`CauHinhNgon::goc_ke`): bớt phần vòng ở da dính chuỗi khác — làm lật TĂNG (23 → 27–30), bỏ.
//! ⇒ mỗi đỉnh nhận ≤ 1 xương mới cho mỗi khớp gốc (múi ±n có dấu trái nhau).

use xuong_kieu::kieu::{BoKhung, LopXuong, NhanVat, Vec3};

use super::nhan::chuoi_ngon;
use crate::ban_le::{ban_kinh_khop, doc_truc, ten_sua, u_doc, ThamSoVong};
use crate::kieu::{BoBa, GhiPhu, LoiPhu, LuatPhu};
use crate::trong_so as ts;

/// Có phải khớp gốc (cha là bàn) không.
pub(super) fn la_goc(kh: &BoKhung, luat: &LuatPhu) -> bool {
    kh.vi_tri(&luat.tren).is_some_and(|b| !chuoi_ngon(kh, b).is_empty())
}

/// Chỉ số múi (trong 4 múi của `ts::mui`: X, Z, −X, −Z) của cặp lòng/lưng ±n cho khớp gốc (bàn `b`, đốt 1 `d`).
fn cap_long_lung(kh: &BoKhung, b: usize, d: usize) -> [usize; 2] {
    let p = kh.dau(d);
    let ke = chuoi_ngon(kh, b).into_iter().map(|c| c[0]).filter(|&c| c != d)
        .min_by(|&x, &y| kh.dau(x).distance(p).total_cmp(&kh.dau(y).distance(p)));
    let Some(ke) = ke else { return [1, 3] };
    let m = kh.xuong[d].nghi;
    let (x, z) = (m.x_axis.truncate(), m.z_axis.truncate());
    let s: Vec3 = kh.dau(ke) - p;
    if s.dot(x).abs() >= s.dot(z).abs() { [1, 3] } else { [0, 2] }
}

/// Chuỗi ngón chủ của mỗi xương (đốt 1 của chuỗi; đi ngược cha tới con trực tiếp của một bàn), None = ngoài ngón.
fn chu_chuoi(kh: &BoKhung) -> Vec<Option<usize>> {
    (0..kh.so_xuong()).map(|mut b| loop {
        match kh.xuong[b].cha {
            Some(c) if !chuoi_ngon(kh, c).is_empty() => return Some(b),
            Some(c) => b = c,
            None => return None,
        }
    }).collect()
}

/// Tổng trọng số mỗi đỉnh trên xương của các chuỗi KHÁC (cùng bàn `b`) với chuỗi mở đầu bằng `d`.
fn w_chuoi_khac(bb: &BoBa, chu: &[Option<usize>], kh: &BoKhung, b: usize, d: usize, n: usize) -> Vec<f64> {
    let mut ra = vec![0.0; n];
    for ((&v, &c), &g) in bb.hang.iter().zip(&bb.cot).zip(&bb.gt) {
        if let Some(Some(f)) = chu.get(c as usize) {
            if *f != d && kh.xuong[*f].cha == Some(b) {
                ra[v as usize] += g;
            }
        }
    }
    ra
}

/// Thêm xương gốc gọn cho các luật `ds` (đều là khớp gốc) vào `nv`. Trả (nhân vật, ghi mới — đã đo bảng K).
pub(super) fn them_goc(nv: &NhanVat, ds: &[LuatPhu], ts_v: &ThamSoVong, [hai_phia, ke, k_dinh]: [f64; 3],
                       so_cu: usize) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
    let (kh, n) = (&nv.khung, nv.dinh.len());
    let mut chu = chu_chuoi(kh);
    let mut bb = ts::da_bo_ba(nv.da.as_ref().ok_or(LoiPhu::ThieuDa)?);
    let (mut ten, mut cha, mut nghi, mut dai, mut ghi) = (vec![], vec![], vec![], vec![], vec![]);
    for luat in ds {
        let duoi = luat.duoi.as_deref().ok_or_else(|| LoiPhu::Khac(format!("gốc '{}' thiếu duoi", luat.tren)))?;
        let it = kh.vi_tri(&luat.tren).ok_or_else(|| LoiPhu::KhongCoXuong(luat.tren.clone()))?;
        let idu = kh.vi_tri(duoi).ok_or_else(|| LoiPhu::KhongCoXuong(duoi.into()))?;
        if kh.xuong[idu].cha != Some(it) {
            return Err(LoiPhu::KhongPhaiCon { tren: luat.tren.clone(), duoi: duoi.into() });
        }
        if kh.vi_tri(&ten_sua(duoi, 1)[0]).is_some() {
            return Err(LoiPhu::DaCoXuongPhu(duoi.into()));
        }
        let ho = |i: usize| -> Vec<u32> {
            std::iter::once(i).chain(ts::xuong_phu_con(kh, i, LopXuong::Xoan)).map(|j| j as u32).collect()
        };
        let (ho_t, ho_d) = (ho(it), ho(idu));
        let (w_t, w_d) = (ts::tong_theo_dinh(&bb, &ho_t, n), ts::tong_theo_dinh(&bb, &ho_d, n));
        let nhuong: Vec<f64> = w_t.iter().zip(&w_d).map(|(a, b)| a.min(*b)).collect();
        let m = ts::mui(kh, &nv.dinh, idu);
        let Some(ban_kinh) = ban_kinh_khop(&m.r, &nhuong) else { continue };
        let h = (ts_v.rong * ban_kinh).min(ts_v.tran_dai * kh.xuong[it].dai.min(kh.xuong[idu].dai) as f64);
        let cap = cap_long_lung(kh, it, idu);
        let dau = (kh.so_xuong() + ten.len()) as u32;
        let khac = w_chuoi_khac(&bb, &chu, kh, it, idu, n);
        let giu: Vec<f64> = khac.iter().zip(&w_d).map(|(&k, &d)| 1.0 - ke * if k > 0.0 { k / (k + d) } else { 0.0 })
            .collect();
        bb = vong_gon(&bb, &nv.dinh, kh, [it, idu], [&ho_t, &ho_d], [&w_t, &w_d], h, cap, dau, [hai_phia], &giu);
        chu.extend([Some(idu); 2]);
        let ten_moi = ten_sua(duoi, 2);
        ten.extend(ten_moi.iter().cloned());
        cha.extend([it, it]);
        dai.extend([ban_kinh as f32; 2]);
        nghi.extend(cap.map(|c| m.nghi[c]));
        ghi.push(GhiPhu { loai: ts_v.loai.into(), tren: luat.tren.clone(), duoi: Some(duoi.into()), ten: ten_moi,
                          he_so: vec![0.5; 2], ban_kinh: ban_kinh as f32, rong: h as f32, ..Default::default() });
    }
    let khung = ts::noi_xuong(kh, &ten, &cha, &nghi, &dai, LopXuong::Sua)?;
    let mut ghi_du = GhiPhu::doc_tu(nv)?;
    ghi_du.extend(ghi.iter().cloned());
    let bb = super::gioi_han::gioi_han_k(&bb, n, k_dinh as usize, so_cu, &khung, &ghi_du);
    let da = ts::bo_ba_thanh_da(&bb, n, None);
    let ra = NhanVat { khung, da: Some(da), ..nv.clone() };
    crate::can::can_bang(&ra, &mut ghi, None, ts_v.k_tran)?;
    Ok((ra, ghi))
}

/// [trên, vòng, dưới] × tổng họ, phẳng theo hàng: như `trong_so_vong` 1 vòng, dải nới u nhân (s + (1 − s)·a) với s =
/// phần dính đốt 1, a = `hai_phia` (0 = chỉ đỉnh đã dính đốt 1 — da lòng bàn giữ nguyên; 1 = dải đủ hai phía).
fn trong_so_goc(w_t: &[f64], w_d: &[f64], t: &[f64], h: f64, a: f64) -> Vec<f64> {
    let mut tong = Vec::with_capacity(t.len());
    let e: Vec<f64> = w_t.iter().zip(w_d).zip(t).map(|((&x, &y), &z)| {
        let tt = x + y;
        tong.push(tt);
        let s = y / if tt > 0.0 { tt } else { 1.0 };
        let (u, doc) = u_doc(z, h);
        let u = u * (s + (1.0 - s) * a);
        u * doc + (1.0 - u) * s
    }).collect();
    let mut w = ts::mu(&e, 3);
    w.chunks_mut(3).zip(&tong).for_each(|(hang, tt)| hang.iter_mut().for_each(|x| *x *= tt));
    w
}

/// Chia lại trọng số quanh một khớp gốc: [trên, vòng, dưới] (`trong_so_goc`, 1 vòng), phần vòng × `giu` → múi ±n theo
/// cos², phần còn lại (hai bên, da kẽ) → ½ trên + ½ dưới. Họ trống → xương chính của họ.
#[allow(clippy::too_many_arguments)]
fn vong_gon(bb: &BoBa, dinh: &[Vec3], kh: &BoKhung, [it, idu]: [usize; 2], [ho_t, ho_d]: [&[u32]; 2],
            [w_t, w_d]: [&[f64]; 2], h: f64, cap: [usize; 2], dau: u32, [hai_phia]: [f64; 1], giu: &[f64]) -> BoBa {
    let w = trong_so_goc(w_t, w_d, &doc_truc(kh, dinh, idu), h, hai_phia);
    let m = ts::mui(kh, dinh, idu);
    let nv = dinh.len();
    let (mut tren, mut duoi) = (vec![0.0; nv], vec![0.0; nv]);
    let mut ra = BoBa::default();
    let mut moi = BoBa::default();
    for v in 0..nv {
        let vong = w[v * 3 + 1];
        let wm = m.w[v];
        let ben = vong * (1.0 - giu[v] * (wm[cap[0]] + wm[cap[1]])).max(0.0);
        tren[v] = w[v * 3] + 0.5 * ben;
        duoi[v] = w[v * 3 + 2] + 0.5 * ben;
        for (k, &c) in cap.iter().enumerate() {
            let g = vong * giu[v] * wm[c];
            if g > 1e-12 {
                moi.hang.push(v as u32);
                moi.cot.push(dau + k as u32);
                moi.gt.push(g);
            }
        }
    }
    let ti_le = |w_ho: &[f64], muc: &[f64]| -> Vec<f64> {
        w_ho.iter().zip(muc).map(|(&x, &y)| if x > 0.0 { y / x } else { 0.0 }).collect()
    };
    let (ve_t, ve_d) = (ti_le(w_t, &tren), ti_le(w_d, &duoi));
    for ((&v, &cot), &g) in bb.hang.iter().zip(&bb.cot).zip(&bb.gt) {
        let mut g = g;
        if ho_t.contains(&cot) {
            g *= ve_t[v as usize];
        }
        if ho_d.contains(&cot) {
            g *= ve_d[v as usize];
        }
        ra.hang.push(v);
        ra.cot.push(cot);
        ra.gt.push(g);
    }
    ra.hang.extend(moi.hang);
    ra.cot.extend(moi.cot);
    ra.gt.extend(moi.gt);
    for (w_ho, muc, i) in [(w_t, &tren, it), (w_d, &duoi, idu)] {
        for v in 0..nv {
            if w_ho[v] <= 0.0 && muc[v] != 0.0 {
                ra.hang.push(v as u32);
                ra.cot.push(i as u32);
                ra.gt.push(muc[v]);
            }
        }
    }
    ra
}
