//! Tăng tốc tính tâm xoay (DA-1.5): chỉ xét tam giác có CHUNG ÍT NHẤT MỘT CẶP xương với đỉnh + chia luồng.
//!
//! Vì sao đúng: độ giống s(w_p, w_t) = Σ_{j<k} w_pj·w_pk·w_tj·w_tk·exp(…) chỉ khác 0 khi cặp (j, k) có mặt ở CẢ
//! đỉnh lẫn tam giác. Tam giác bị bỏ đóng góp đúng 0,0 vào tử và mẫu của bản thô, nên cộng các tam giác còn lại
//! theo CÙNG thứ tự tăng dần cho kết quả TRÙNG TỪNG BIT với `cor_tam::tinh_tam` (cộng thêm 0,0 không đổi số f64).
//!
//! Cách làm: (1) chỉ mục cặp xương (j, k) → danh sách tam giác có cặp đó (tăng dần); (2) đỉnh cùng tập xương
//! dùng chung một danh sách ứng viên = hợp các danh sách của mọi cặp trong tập (tính một lần mỗi tập);
//! (3) mỗi đỉnh tính độc lập → chia khối liền nhau cho `std::thread::scope`, trùng bit với mọi số luồng.

use crate::cor_tam::{do_giong, dung_tam_giac, hang_thua, HangThua, TamGiacCor, SIGMA_MAC_DINH};
use crate::kieu::TamXoay;
use crate::song_song::chia_chay;
use std::collections::HashMap;
use xuong_kieu::kieu::{DVec3, NhanVat, Vec3};

/// Không có nhóm (đỉnh < 2 xương).
const KHONG_NHOM: u32 = u32::MAX;

/// Đỉnh đã gom nhóm theo tập xương: `nhom[i]` = chỉ số vào `ung_vien` (hoặc `KHONG_NHOM`).
pub struct UngVien {
    pub nhom: Vec<u32>,
    /// Mỗi nhóm: chỉ số tam giác (trong `TamGiacCor`) có chung ≥ 1 cặp xương với tập, tăng dần, không lặp.
    pub ung_vien: Vec<Vec<u32>>,
}

/// Như `cor_tam::tinh_tam` nhưng nhanh, `so_luong` luồng (0/1 = một luồng). Trùng bản thô từng bit.
pub fn tinh_tam_nhanh(nv: &NhanVat, sigma: f32, so_luong: usize) -> TamXoay {
    let sigma = if sigma > 0.0 { sigma as f64 } else { SIGMA_MAC_DINH as f64 };
    let nghich_s2 = 1.0 / (sigma * sigma);
    let hang: Vec<HangThua> = (0..nv.dinh.len()).map(|i| hang_thua(nv.da.as_ref(), i)).collect();
    let tg = dung_tam_giac(&nv.dinh, &nv.tam, &hang);
    let uv = gom_ung_vien(&hang, &tg);
    let mut ra = vec![(Vec3::ZERO, false); nv.dinh.len()];
    chia_chay(&mut ra, so_luong.max(1), |dau, khoi| {
        for (o, r) in khoi.iter_mut().enumerate() {
            let i = dau + o;
            let ds: &[u32] = match uv.nhom[i] {
                KHONG_NHOM => &[],
                g => &uv.ung_vien[g as usize],
            };
            *r = tam_loc(&hang[i], nv.dinh[i], &tg, ds, nghich_s2);
        }
    });
    let (tam, co_tam) = ra.into_iter().unzip();
    TamXoay { tam, co_tam }
}

/// Chỉ mục cặp xương (j < k) → tam giác có cả hai xương (trọng số khác 0), chỉ số tăng dần.
pub fn chi_muc_cap(tg: &TamGiacCor) -> HashMap<(u32, u32), Vec<u32>> {
    let mut cm: HashMap<(u32, u32), Vec<u32>> = HashMap::new();
    for (t, h) in tg.trong_so.iter().enumerate() {
        for (j, &(bj, _)) in h.iter().enumerate() {
            for &(bk, _) in &h[j + 1..] {
                cm.entry((bj, bk)).or_default().push(t as u32);
            }
        }
    }
    cm
}

/// Gom đỉnh ≥ 2 xương theo tập xương, mỗi tập một danh sách tam giác ứng viên.
pub fn gom_ung_vien(hang: &[HangThua], tg: &TamGiacCor) -> UngVien {
    let cm = chi_muc_cap(tg);
    let mut tra: HashMap<Vec<u32>, u32> = HashMap::new();
    let mut uv = UngVien { nhom: vec![KHONG_NHOM; hang.len()], ung_vien: Vec::new() };
    for (i, h) in hang.iter().enumerate() {
        if h.len() < 2 {
            continue;
        }
        let khoa: Vec<u32> = h.iter().map(|&(b, _)| b).collect();
        let g = match tra.get(&khoa) {
            Some(&g) => g,
            None => {
                let g = uv.ung_vien.len() as u32;
                uv.ung_vien.push(hop_cap(&khoa, &cm));
                tra.insert(khoa, g);
                g
            }
        };
        uv.nhom[i] = g;
    }
    uv
}

/// Hợp các danh sách tam giác của mọi cặp (j < k) trong `xuong` (xếp tăng), sắp tăng, bỏ lặp.
fn hop_cap(xuong: &[u32], cm: &HashMap<(u32, u32), Vec<u32>>) -> Vec<u32> {
    let mut ds = Vec::new();
    for (j, &bj) in xuong.iter().enumerate() {
        for &bk in &xuong[j + 1..] {
            if let Some(l) = cm.get(&(bj, bk)) {
                ds.extend_from_slice(l);
            }
        }
    }
    ds.sort_unstable();
    ds.dedup();
    ds
}

/// Tâm một đỉnh chỉ cộng trên tam giác `ds` (tăng dần) — cùng dãy phép tính với `cor_tam::tam_mot_dinh`.
pub fn tam_loc(h: &[(u32, f64)], v: Vec3, tg: &TamGiacCor, ds: &[u32], nghich_s2: f64) -> (Vec3, bool) {
    if h.len() < 2 {
        return (v, h.len() == 1);
    }
    let (mut tu, mut mau) = (DVec3::ZERO, 0.0f64);
    for &t in ds {
        let t = t as usize;
        let sa = do_giong(h, &tg.trong_so[t], nghich_s2) * tg.dien_tich[t];
        tu += tg.trong_tam[t] * sa;
        mau += sa;
    }
    if mau > 1e-300 {
        ((tu / mau).as_vec3(), true)
    } else {
        (v, false)
    }
}
