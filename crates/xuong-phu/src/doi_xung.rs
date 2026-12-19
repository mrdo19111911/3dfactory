//! ĐỐI XỨNG HOÁ trọng số quanh khớp cầu (DA-5.2 đợt 12, TUỲ CHỌN, dùng qua `cau_hinh_16`): trước khi dựng xương
//! phụ, mỗi đỉnh chạm xương của một khớp cầu (cha `tren` hoặc `duoi`, luật `luat_khop_mac_dinh`) — hoặc có ảnh gương
//! chạm — lấy TRUNG BÌNH trọng số của chính nó và của đỉnh gương (đổi xương trái ↔ phải theo vị trí nghỉ của khung).
//! Luật chung theo cấu trúc: gương qua mặt x = 0 (hệ glTF), không dùng tên xương/model.
//! - Bảng đỉnh gương: láng giềng gần nhất của (−x, y, z) lúc nghỉ trong `DUNG_SAI_DINH` (như cổng đo, 1e-5 m;
//!   `xuong-do-da` phụ thuộc crate này nên không dùng lại được `xuong_do_da::doi_xung`). Lưới băm ô, O(n).
//! - Bảng xương gương: xương có (đầu, đuôi) nghỉ gần ảnh gương nhất trong `DUNG_SAI_XUONG`, phải là cặp hai chiều.
//! - Chỉ đổi đỉnh có cặp gương HAI CHIỀU và mọi xương ở hai hàng đều có xương gương; đỉnh khác giữ nguyên từng bit.

use std::collections::HashMap;

use glam::DVec3;
use xuong_kieu::kieu::{BoKhung, Da, NhanVat};

use crate::kieu::LoiPhu;

/// Dung sai ghép cặp đỉnh gương lúc nghỉ (m) — như `DUNG_SAI_GUONG` của cổng đo.
pub const DUNG_SAI_DINH: f64 = 1e-5;
/// Dung sai ghép cặp xương gương (tổng lệch đầu + đuôi, m).
pub const DUNG_SAI_XUONG: f64 = 1e-3;

/// Thống kê một lần đối xứng hoá.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThongKeDoiXung {
    /// Số đỉnh có cặp gương hai chiều / số xương có xương gương.
    pub dinh_co_cap: usize,
    pub xuong_co_cap: usize,
    /// Số đỉnh trong vùng khớp cầu đã lấy trung bình; số bị bỏ (thiếu cặp / thiếu xương gương).
    pub dinh_doi: usize,
    pub dinh_bo: usize,
    /// Lệch trọng số lớn nhất |w − gương(w)| trước khi đối xứng (trên các đỉnh đã đổi).
    pub lech_w_max: f64,
}

fn guong(p: DVec3) -> DVec3 {
    DVec3::new(-p.x, p.y, p.z)
}

/// `doi[i]` = đỉnh gần ảnh gương của `i` nhất trong `dung_sai` (hoà → chỉ số nhỏ hơn). Lưới băm ô cạnh ≥ dung sai:
/// chỉ cần xét 27 ô quanh ảnh gương.
pub fn bang_doi_dinh(dinh: &[DVec3], dung_sai: f64) -> Vec<Option<u32>> {
    let o = dung_sai.max(1e-9) * 4.0;
    let khoa = |p: DVec3| ((p.x / o).floor() as i64, (p.y / o).floor() as i64, (p.z / o).floor() as i64);
    let mut luoi: HashMap<(i64, i64, i64), Vec<u32>> = HashMap::with_capacity(dinh.len());
    for (i, p) in dinh.iter().enumerate().filter(|(_, p)| p.is_finite()) {
        luoi.entry(khoa(*p)).or_default().push(i as u32);
    }
    let d2 = dung_sai * dung_sai;
    dinh.iter().map(|p| {
        let q = guong(*p);
        if !q.is_finite() {
            return None;
        }
        let (a, b, c) = khoa(q);
        let mut tot: Option<(f64, u32)> = None;
        for k in [(a - 1, b, c), (a, b, c), (a + 1, b, c)].into_iter()
            .flat_map(|(x, y, z)| (-1..=1).flat_map(move |dy| (-1..=1).map(move |dz| (x, y + dy, z + dz)))) {
            for &j in luoi.get(&k).map(|v| v.as_slice()).unwrap_or(&[]) {
                let d = (dinh[j as usize] - q).length_squared();
                if d <= d2 && tot.map_or(true, |(td, tj)| d < td || (d == td && j < tj)) {
                    tot = Some((d, j));
                }
            }
        }
        tot.map(|t| t.1)
    }).collect()
}

/// `m[b]` = xương gương của `b` (cặp hai chiều; xương giữa thân → chính nó), theo (đầu, đuôi) lúc nghỉ.
pub fn bang_doi_xuong(kh: &BoKhung, dung_sai: f64) -> Vec<Option<usize>> {
    let dd: Vec<(DVec3, DVec3)> = kh.xuong.iter().map(|x| {
        let m = x.nghi.as_dmat4();
        let dau = m.w_axis.truncate();
        (dau, dau + m.y_axis.truncate() * x.dai as f64)
    }).collect();
    let tim = |b: usize| -> Option<usize> {
        let (h, t) = (guong(dd[b].0), guong(dd[b].1));
        let (j, d) = dd.iter().enumerate().map(|(j, (h2, t2))| (j, h.distance(*h2) + t.distance(*t2)))
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))?;
        (d <= dung_sai).then_some(j)
    };
    let m: Vec<Option<usize>> = (0..kh.so_xuong()).map(tim).collect();
    (0..m.len()).map(|b| m[b].filter(|&j| m[j] == Some(b))).collect()
}

/// Đối xứng hoá quanh mọi khớp cầu theo luật mặc định (`luat_khop_mac_dinh`: xương `tren` và `duoi` của khớp).
pub fn doi_xung_hoa(nv: &NhanVat) -> Result<(NhanVat, ThongKeDoiXung), LoiPhu> {
    let kh = &nv.khung;
    let goc: Vec<usize> = crate::luat::luat_khop_mac_dinh(kh).iter()
        .flat_map(|l| [Some(l.tren.as_str()), l.duoi.as_deref()])
        .flatten().filter_map(|t| kh.vi_tri(t)).collect();
    doi_xung_hoa_quanh(nv, &goc)
}

/// Đối xứng hoá các đỉnh chạm một xương trong `goc` (hoặc có ảnh gương chạm). Σw mỗi đỉnh vẫn = 1.
pub fn doi_xung_hoa_quanh(nv: &NhanVat, goc: &[usize]) -> Result<(NhanVat, ThongKeDoiXung), LoiPhu> {
    let da = nv.da.as_ref().ok_or(LoiPhu::ThieuDa)?;
    let dinh: Vec<DVec3> = nv.dinh.iter().map(|p| p.as_dvec3()).collect();
    let doi = bang_doi_dinh(&dinh, DUNG_SAI_DINH);
    let mx = bang_doi_xuong(&nv.khung, DUNG_SAI_XUONG);
    let mut la_goc = vec![false; nv.khung.so_xuong()];
    for &b in goc {
        if b < la_goc.len() {
            la_goc[b] = true;
        }
    }
    let n = da.so_dinh().min(dinh.len());
    let cham = |v: usize| da.hang(v).0.iter().any(|&b| la_goc.get(b as usize) == Some(&true));
    let hai_chieu = |v: usize| doi[v].filter(|&u| doi[u as usize] == Some(v as u32)).map(|u| u as usize);
    let mut tk = ThongKeDoiXung { dinh_co_cap: (0..n).filter(|&v| hai_chieu(v).is_some()).count(),
                                  xuong_co_cap: mx.iter().filter(|m| m.is_some()).count(), ..Default::default() };
    let mut ra = Da { con_tro: Vec::with_capacity(da.con_tro.len()), xuong: Vec::with_capacity(da.xuong.len()),
                      trong_so: Vec::with_capacity(da.trong_so.len()) };
    ra.con_tro.push(0);
    let mut hang: Vec<(u32, f64)> = Vec::new();
    for v in 0..da.so_dinh() {
        let (x, w) = da.hang(v);
        let doi_duoc = v < n && (cham(v) || doi[v].is_some_and(|u| (u as usize) < n && cham(u as usize)));
        let moi = if doi_duoc { hai_chieu(v).filter(|&u| u < n).and_then(|u| tron_hang(da, &mx, v, u, &mut hang)) } else { None };
        match moi {
            Some(l) => {
                tk.dinh_doi += 1;
                tk.lech_w_max = tk.lech_w_max.max(l);
                ra.xuong.extend(hang.iter().map(|p| p.0));
                ra.trong_so.extend(hang.iter().map(|p| p.1 as f32));
            }
            None => {
                tk.dinh_bo += doi_duoc as usize;
                ra.xuong.extend_from_slice(x);
                ra.trong_so.extend_from_slice(w);
            }
        }
        ra.con_tro.push(ra.xuong.len() as u32);
    }
    Ok((NhanVat { da: Some(ra), ..nv.clone() }, tk))
}

/// Hàng mới của `v` = ½ (hàng v + gương(hàng u)), xếp w giảm dần (hoà → chỉ số xương nhỏ hơn), chuẩn hoá Σ = 1.
/// Trả lệch |w − gương| lớn nhất; None nếu có xương không có xương gương (giữ nguyên hàng).
fn tron_hang(da: &Da, mx: &[Option<usize>], v: usize, u: usize, hang: &mut Vec<(u32, f64)>) -> Option<f64> {
    hang.clear();
    let cong = |b: u32, w: f64, dau: f64, hang: &mut Vec<(u32, f64)>| match hang.iter_mut().find(|p| p.0 == b) {
        Some(p) => p.1 += w * dau,
        None => hang.push((b, w * dau)),
    };
    let (xv, wv) = da.hang(v);
    let (xu, wu) = da.hang(u);
    let mut lech: Vec<(u32, f64)> = Vec::new();
    for (&b, &w) in xv.iter().zip(wv) {
        mx.get(b as usize).copied().flatten()?;
        cong(b, 0.5 * w as f64, 1.0, hang);
        cong(b, w as f64, 1.0, &mut lech);
    }
    for (&b, &w) in xu.iter().zip(wu) {
        let g = mx.get(b as usize).copied().flatten()? as u32;
        cong(g, 0.5 * w as f64, 1.0, hang);
        cong(g, w as f64, -1.0, &mut lech);
    }
    hang.retain(|p| p.1 > 0.0);
    hang.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let tong: f64 = hang.iter().map(|p| p.1).sum();
    if tong <= 0.0 {
        return None;
    }
    hang.iter_mut().for_each(|p| p.1 /= tong);
    Some(lech.iter().map(|p| p.1.abs()).fold(0.0, f64::max))
}
