//! Thước đo MỘT ô của cổng (vùng khớp × tư thế) — cùng cách chọn vùng với thước người kiểm đã cho số nền bảng A
//! (`xuong/vang_py/kiem_da_phu/{vung,do}.py`): mọi tập chọn ở TƯ THẾ NGHỈ trên da của `nv`, dùng lại cho mọi tư thế.
//! - V/V0: `the_tich::ti_le_the_tich` (đoạn −0,4…0,4, như `do_da`); r/r0: `ban_kinh::ti_le_ban_kinh`.
//! - Nhóm tam giác đếm (lật, xuyên, nếp, giãn, bẹp, cạnh): cả ba đỉnh cách tâm khớp < R, cùng bên với khớp; khớp
//!   xa (cẳng, bàn, ngón) thêm điều kiện đỉnh có ≥ 0,5 trọng số trên nhánh xương cha.
//! - Xuyên thêm (thước v3): `xuyen::xuyen_them_bo_cham_nghi` — bỏ tam giác cắt/gần chạm sẵn lúc nghỉ.
//! - Lồi/lõm: đỉnh cùng bộ lọc cách tâm < R_mỏm; không đỉnh nào (tâm sâu trong thân) → dùng R. Khớp NGÓN (thước v4)
//!   bỏ thêm đỉnh có ≥ 0,5 trọng số trên con cháu (trừ chính) của đốt — da của đốt sau / xương sửa khớp sau, theo
//!   cây xương, không tên (`dinh_xa_hon`). Chỉ lồi/lõm đổi; nhóm tam giác (lật, xuyên, …) giữ nguyên.
//!   R, R_mỏm theo loại khớp × cỡ người (luật chung): `ban_kinh_vung.rs`. Ô có thuộc tính `tam_theo_cha` (CHỈ hai ô
//!   vai 150°, `nen_o::O_TAM_THEO_CHA`; đợt 13 lượt 3): đỉnh có trọng số ngoài cây con của cha đo tới tâm da hoá — `tam_cha.rs`.
//! Bản Python cùng định nghĩa (sinh nền N): `xuong/vang_py/_sinh_da_do_nen_thuoc.py`.

use crate::kieu::{ChiSo, VungKhop};
use super::ban_kinh_vung;
use crate::{ban_kinh, gian, lat, mom, nep, the_tich, xuyen};
use xuong_kieu::kieu::*;

/// Tập chọn sẵn (ở nghỉ) cho một vùng khớp.
#[derive(Clone, Debug)]
pub struct VungDo {
    pub vung: VungKhop,
    /// Tâm khớp lúc nghỉ (đầu xương `vung.xuong`).
    pub tam_nghi: Vec3,
    pub ban_kinh: f32,
    pub tam_nhom: Vec<[u32; 3]>,
    pub dinh_mom: Vec<u32>,
    pub ban_kinh_mom: f32,
}

/// Khớp xa (cẳng, bàn, ngón): lọc thêm theo nhánh xương cha.
fn la_khop_xa(k: &BoKhung, i: usize) -> bool {
    let ten = k.vrm_cua(i).map(|t| t.ten()).unwrap_or("");
    ["Lower", "Hand", "Foot", "Toes", "Thumb", "Index", "Middle", "Ring", "Little"].iter().any(|s| ten.contains(s))
}

/// Mặt nạ cây con (xương `i` và mọi con cháu; cha đứng trước con).
fn cay_con(k: &BoKhung, i: usize) -> Vec<bool> {
    let mut m = vec![false; k.so_xuong()];
    m[i] = true;
    for j in i + 1..k.so_xuong() {
        m[j] = k.xuong[j].cha.is_some_and(|c| m[c]);
    }
    m
}

/// Đỉnh `v` có ≥ 0,5 trọng số (cộng f64) trên các xương thuộc mặt nạ `nhanh`; đỉnh ngoài da → false.
fn nang_tren(da: &Da, v: usize, nhanh: &[bool]) -> bool {
    if v >= da.so_dinh() {
        return false;
    }
    let (xs, ws) = da.hang(v);
    let w: f64 = xs.iter().zip(ws).filter(|(x, _)| nhanh.get(**x as usize) == Some(&true)).map(|(_, w)| *w as f64).sum();
    w >= 0.5
}

/// Mặt nạ đỉnh được xét: cùng bên với tâm (tâm ngoài mặt giữa) và (khớp xa) ≥ 0,5 trọng số trên nhánh cha.
fn dinh_hop_le(nv: &NhanVat, i: usize, tam: Vec3) -> Vec<bool> {
    let ben = if tam.x.abs() > 1e-3 { tam.x.signum() } else { 0.0 };
    let mut ok: Vec<bool> = nv.dinh.iter().map(|p| ben == 0.0 || p.x * ben > 0.0).collect();
    let cha = nv.khung.xuong.get(i).and_then(|x| x.cha);
    if let (true, Some(c), Some(da)) = (la_khop_xa(&nv.khung, i), cha, nv.da.as_ref()) {
        let nhanh = cay_con(&nv.khung, c);
        for (v, o) in ok.iter_mut().enumerate().filter(|(v, _)| *v < da.so_dinh()) {
            *o &= nang_tren(da, v, &nhanh);
        }
    }
    ok
}

/// Khớp ngón: mặt nạ đỉnh thuộc xương XA HƠN đốt `i` (≥ 0,5 trọng số trên con cháu của `i`, trừ chính `i`);
/// khớp khác (hoặc không da): không đỉnh nào.
pub fn dinh_xa_hon(nv: &NhanVat, i: usize) -> Vec<bool> {
    let Some(da) = nv.da.as_ref().filter(|_| ban_kinh_vung::la_khop_ngon(&nv.khung, i)) else {
        return vec![false; nv.dinh.len()];
    };
    let mut con = cay_con(&nv.khung, i);
    con[i] = false;
    (0..nv.dinh.len()).map(|v| nang_tren(da, v, &con)).collect()
}

/// Chọn sẵn mọi tập của vùng `vung` ở nghỉ.
pub fn chuan_bi(nv: &NhanVat, vung: &VungKhop) -> VungDo {
    let i = vung.xuong;
    if i >= nv.khung.so_xuong() {
        let (tam_nghi, tam_nhom, dinh_mom) = (Vec3::ZERO, Vec::new(), Vec::new());
        return VungDo { vung: vung.clone(), tam_nghi, ban_kinh: 0.0, tam_nhom, dinh_mom, ban_kinh_mom: 0.0 };
    }
    let c0 = nv.khung.dau(i);
    let (r, mut rm) = ban_kinh_vung::ban_kinh(&nv.khung, i, ban_kinh_vung::ti_le_co(&nv.dinh));
    let ok = dinh_hop_le(nv, i, c0);
    let trong = |v: usize, rr: f32| ok[v] && nv.dinh[v].distance(c0) < rr;
    let tam_nhom = nv.tam.iter().filter(|t| t.iter().all(|&v| trong(v as usize, r))).copied().collect();
    let xa = dinh_xa_hon(nv, i);
    let chon = |rr: f32| (0..nv.dinh.len()).filter(|&v| !xa[v] && trong(v, rr)).map(|v| v as u32).collect::<Vec<u32>>();
    let mut dinh_mom = chon(rm);
    if dinh_mom.is_empty() {
        rm = r;
        dinh_mom = chon(rm);
    }
    VungDo { vung: vung.clone(), tam_nghi: c0, ban_kinh: r, tam_nhom, dinh_mom, ban_kinh_mom: rm }
}

/// Đo một ô (thước lồi/lõm cũ): `ma_tran_da`/`the_gioi` của tư thế, `dinh_moi` = da đã gắn.
pub fn do_o(nv: &NhanVat, vd: &VungDo, ma_tran_da: &[Mat4], the_gioi: &[Mat4], dinh_moi: &[Vec3]) -> ChiSo {
    do_o_voi(nv, vd, ma_tran_da, the_gioi, dinh_moi, false)
}

/// `do_o`; `tam_theo_cha` = thuộc tính ô (`nen_o::la_tam_theo_cha`): lồi/lõm theo `tam_cha.rs`. Tắt = `do_o` từng bit.
pub fn do_o_voi(nv: &NhanVat, vd: &VungDo, ma_tran_da: &[Mat4], the_gioi: &[Mat4], dinh_moi: &[Vec3], tam_theo_cha: bool) -> ChiSo {
    let t = &vd.tam_nhom;
    let g = gian::do_gian(&nv.dinh, dinh_moi, t);
    let c1 = the_gioi.get(vd.vung.xuong).map(|w| w.w_axis.truncate()).unwrap_or(vd.tam_nghi);
    // ô có thuộc tính tâm theo cha: đỉnh có trọng số ngoài cây con của cha đo tới tâm da hoá (`tam_cha`); còn lại như cũ
    let tam = if tam_theo_cha { super::tam_cha::tam_tung_dinh(nv, vd, ma_tran_da, c1) } else { None };
    let (loi, lom) = match tam {
        Some(tam) => super::tam_cha::loi_lom_tam_rieng(&nv.dinh, dinh_moi, vd, &tam),
        None => mom::loi_lom_mm(&nv.dinh, dinh_moi, &vd.dinh_mom, vd.tam_nghi, c1, vd.ban_kinh_mom),
    };
    ChiSo {
        v_v0: the_tich::ti_le_the_tich(nv, dinh_moi, &vd.vung),
        r_r0: ban_kinh::ti_le_ban_kinh(nv, dinh_moi, &vd.vung),
        lat: lat::dem_lat(nv, ma_tran_da, dinh_moi, t),
        xuyen_them: xuyen::xuyen_them_bo_cham_nghi(&nv.dinh, dinh_moi, t),
        nep_moi: nep::nep_moi(&nv.dinh, dinh_moi, t),
        gian2: g.gian_tren_2,
        bep05: g.bep_duoi_05,
        canh_max: g.canh_max,
        canh_min: g.canh_min,
        loi_mm: loi,
        lom_mm: lom,
    }
}
