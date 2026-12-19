//! Dựng MỘT khớp cầu cổ: như `khop_cau::them_khop_cau_voi` với một luật, khác ở phần "thân": chỉ xương CHÍNH (lớp Chinh) ngoài
//! chi mới nhường trọng số cho khớp; xương phụ đã có (vai, háng, khớp cổ trước) KHÔNG bị chia lại — nên đỉnh quanh vai/háng
//! không đổi trọng số (bản gốc `them_khop_cau_voi` có chia, làm vai 150° lệch khi thêm khớp cổ).

use xuong_kieu::kieu::{LopXuong, NhanVat};

use crate::ban_le::{ban_kinh_khop, doc_truc, o_vong, phan_vong, trong_so_vong};
use crate::khop_cau::{cay_con, ten_mui};
use crate::kieu::{BoBa, GhiPhu, LoiPhu, LuatPhu};
use crate::trong_so::{self as ts, SO_MUI};

/// Thêm khớp cầu cho luật `l` (đã kiểm: `duoi` là con trực tiếp của `tren`, chưa có xương khớp). Trả (nhân vật, ghi mới);
/// bảng K đã đo (`can_bang`). Khớp không có vùng trộn → trả nhân vật y nguyên, không ghi.
pub fn them_mot_khop(nv: &NhanVat, l: &LuatPhu, so_vong: usize, rong: f64, k_tran: f64) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
    let (kh, n) = (&nv.khung, nv.dinh.len());
    let bb = ts::da_bo_ba(nv.da.as_ref().ok_or(LoiPhu::ThieuDa)?);
    let duoi = l.duoi.clone().ok_or_else(|| LoiPhu::Khac(format!("khớp cổ '{}' thiếu duoi", l.tren)))?;
    let it = kh.vi_tri(&l.tren).ok_or_else(|| LoiPhu::KhongCoXuong(l.tren.clone()))?;
    let idu = kh.vi_tri(&duoi).ok_or_else(|| LoiPhu::KhongCoXuong(duoi.clone()))?;
    if kh.xuong[idu].cha != Some(it) {
        return Err(LoiPhu::KhongPhaiCon { tren: l.tren.clone(), duoi });
    }
    if kh.vi_tri(&ten_mui(&duoi, 1)[0]).is_some() {
        return Err(LoiPhu::DaCoXuongPhu(duoi));
    }
    let chi = cay_con(kh, idu);
    let than: Vec<u32> = (0..kh.so_xuong()).filter(|&b| !chi[b] && kh.xuong[b].lop == LopXuong::Chinh).map(|b| b as u32).collect();
    let ho_duoi: Vec<u32> = std::iter::once(idu).chain(kh.con(idu).filter(|&j| kh.xuong[j].lop != LopXuong::Chinh)).map(|j| j as u32).collect();
    let (w_than, w_d) = (ts::tong_theo_dinh(&bb, &than, n), ts::tong_theo_dinh(&bb, &ho_duoi, n));
    let a: Vec<f64> = w_than.iter().zip(&w_d).map(|(t, d)| if *d > 0.0 { *t } else { 0.0 }).collect(); // một chi: cả phần thân chính của đỉnh dính chi
    let nhuong: Vec<f64> = w_d.iter().zip(&a).map(|(x, y)| x.min(*y)).collect();
    let m = ts::mui(kh, &nv.dinh, idu);
    let Some(ban_kinh) = ban_kinh_khop(&m.r, &nhuong) else { return Ok((nv.clone(), Vec::new())) };
    let c = so_vong + 2;
    let mut w = trong_so_vong(&a, &w_d, &doc_truc(kh, &nv.dinh, idu), rong * ban_kinh, so_vong, true);
    let mut than_con = w_than.clone();
    for v in 0..n {
        if w_d[v] <= 0.0 {
            w[v * c..(v + 1) * c].fill(0.0);
            w[v * c] = a[v];
        }
        if a[v] > 0.0 {
            than_con[v] -= a[v] - w[v * c];
        }
    }
    let la_ho_d = mat_na(kh.so_xuong(), &ho_duoi);
    let mut giu = vec![1.0f64; bb.gt.len()];
    for (e, g) in giu.iter_mut().enumerate() {
        let v = bb.hang[e] as usize;
        if la_ho_d[bb.cot[e] as usize] {
            *g *= w[v * c + c - 1] / if w_d[v] > 0.0 { w_d[v] } else { 1.0 };
        }
    }
    let moi = o_vong(&w, so_vong, &m.w, kh.so_xuong() as u32);
    let (mut hang, mut cot, mut gt) = (moi.hang, moi.cot, moi.gt);
    for v in (0..n).filter(|&v| a[v] <= 0.0 && w[v * c] > 1e-12) {
        hang.push(v as u32);
        cot.push(it as u32);
        gt.push(w[v * c]);
    }
    let la_than = mat_na(kh.so_xuong(), &than);
    let mut bb_moi = BoBa { hang: bb.hang.clone(), cot: bb.cot.clone(), gt: Vec::with_capacity(bb.gt.len()) };
    for (e, (&g, &k)) in bb.gt.iter().zip(&giu).enumerate() {
        let v = bb.hang[e] as usize;
        let k = if la_than[bb.cot[e] as usize] { k * than_con[v].max(0.0) / if w_than[v] > 0.0 { w_than[v] } else { 1.0 } } else { k };
        bb_moi.gt.push(g * k);
    }
    bb_moi.hang.extend(hang);
    bb_moi.cot.extend(cot);
    bb_moi.gt.extend(gt);
    let so = so_vong * SO_MUI;
    let nghi: Vec<_> = (0..so_vong).flat_map(|_| m.nghi.iter().copied()).collect();
    let khung = ts::noi_xuong(kh, &ten_mui(&duoi, so), &vec![it; so], &nghi, &vec![ban_kinh as f32; so], LopXuong::Sua)?;
    let mut g = GhiPhu { loai: "khop_cau".into(), tren: l.tren.clone(), duoi: Some(duoi.clone()), ten: ten_mui(&duoi, so),
                         he_so: phan_vong(so_vong), ban_kinh: ban_kinh as f32, rong: (rong * ban_kinh) as f32, ..Default::default() };
    crate::khop_cau_tinh::ghi_co_chi_lac(&mut g, crate::khop_cau_tinh::van_nguoc_da_ghi(nv).as_ref());
    let ra = NhanVat { khung, da: Some(ts::bo_ba_thanh_da(&bb_moi, n, None)), ..nv.clone() };
    let mut ghi = vec![g];
    crate::can::can_bang(&ra, &mut ghi, None, k_tran)?;
    Ok((ra, ghi))
}

fn mat_na(so: usize, cot: &[u32]) -> Vec<bool> {
    let mut m = vec![false; so];
    cot.iter().for_each(|&c| m[c as usize] = true);
    m
}
