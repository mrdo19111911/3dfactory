//! NGUON-4.5 — `tu_newcharmorph`: ghép các bước → `KetQuaDung` (CHỈ gọi module con, không tự tính).
//!
//! Đáp án Python: `bo_xuong/tu_ncm.py::tu_newcharmorph` (+ `_sinh_luoi`, `_ha_tay`, `_sai_cay_vrm`). Các bước:
//! 0. nv.xuong None → `LoiNguon::KhongCoXuong`. Kiểm chỉ số khớp/cha/da MỘT LẦN (`dung_buoc::kiem_chi_so`).
//! 1. `MayHinh::moi` + `dat_tham_so(ThamSo{gia_tri: p.gia_tri})` — CHỈ dùng `p.gia_tri` (bỏ meta/kieu/tu_the/
//!    ti_le như `_sinh_luoi`); thanh_da_kep = kẹp từng giá trị vào khoảng.
//! 2. ha_tay_do ≠ 0: `ten_vrm::anh_xa(tên nguồn)`; thiếu left/rightUpperArm → lỗi; lưới =
//!    `tu_the_ncm::dat_tu_the` với góc leftUpperArm (0, +g, 0), rightUpperArm (0, −g, 0), g = radians(ha_tay_do).
//! 3. `khung_luat::thu_tu_cha_truoc` → moi[cũ] = mới, cha mới; `khop::khop_tu_luoi` trên lưới ĐÃ hạ tay;
//!    `khung_luat::dau_duoi`; `khung_truc::dung_nghi`; tam_xoay = tâm nếu |đầu − tâm| > SAT.
//! 4. `da_csr::da_tu_csr(…, so_xuong_moi_dinh, moi)`; `ten_vrm::anh_xa(tên mới)`, `thieu_bat_buoc`, `sai_cay`.
//! 5. Dựng NhanVat hệ Python (lop = Chinh, BoKhung::moi) rồi `doi_truc::nhan_vat` MỘT lần ở cuối; tam_xoay qua
//!    `doi_truc::diem_ep`. `nv.ten` = nguồn; `ghi_chu["nguon"]` = "newcharmorph:<tên>".
//!
//! Khác Python: chỉ số ngoài phạm vi → `LoiNguon` (Python: IndexError hoặc âm thầm); đỉnh có hàng da rỗng/tổng 0
//! → hàng rỗng (Python NaN), đếm bằng `dem_hang_da_rong` (BaoCaoDung chưa có trường để báo).
//!
//! Kiểm: golden `nguon/dung` (makima, nv_giap_tim_canh × hạ tay {0, 45°} × K {0, 8}): đỉnh ≤ 2e-5 m,
//! nghi ≤ 1e-5, da chỉ số tuyệt đối + trọng số ≤ 1e-6, bao_cao bằng; ≤ 150 ms (release).

use crate::da_csr::da_tu_csr;
use crate::khop::khop_tu_luoi;
use crate::khung_luat::{dau_duoi, SAT};
use crate::khung_truc::dung_nghi;
use crate::kieu::{BaoCaoDung, KetQuaDung, LoiNguon, NcmNhanVat, ThamSo};
use crate::{doi_truc, ten_vrm};
use std::collections::BTreeMap;
use xuong_kieu::kieu::{BoKhung, LopXuong, NhanVat, TuyChonDung, Xuong};

#[path = "dung_buoc.rs"]
mod buoc;
pub use buoc::dem_hang_da_rong;

/// Khoá ghi chú tâm xoay nguồn (như `KHOA_TAM` Python) — Rust giữ ở `KetQuaDung::tam_xoay`.
pub const KHOA_TAM: &str = "tam_xoay_nguon";

/// Dựng nhân vật glTF từ newcharmorph + tham số + tuỳ chọn (hạ tay, số xương/đỉnh).
pub fn tu_newcharmorph(nv: &NcmNhanVat, p: &ThamSo, tc: &TuyChonDung) -> Result<KetQuaDung, LoiNguon> {
    let x = nv.xuong.as_ref().ok_or_else(|| LoiNguon::KhongCoXuong(nv.ten.clone()))?;
    buoc::kiem_chi_so(x, nv.n_dinh())?;
    let (mut dinh, da_ap) = buoc::sinh_luoi(nv, p)?;
    if dinh.len() != nv.n_dinh() {
        return Err(LoiNguon::SaiCo { vat: "lưới nghỉ (N)".into(), can: nv.n_dinh(), co: dinh.len() });
    }
    let ha_tay_do = f64::from(tc.ha_tay_do);
    if ha_tay_do != 0.0 {
        dinh = buoc::ha_tay(x, &dinh, ha_tay_do)?;
    }
    let s = buoc::sap_lai(x)?;
    let dd = dau_duoi(&s.cha, &s.khop_dau, &s.khop_duoi, &khop_tu_luoi(x, &dinh));
    let kn = dung_nghi(&s.cha, &dd.dau, &dd.duoi)?;
    let k = tc.so_xuong_moi_dinh as usize;
    let (da, cat) = da_tu_csr(&x.d_con_tro, &x.d_xuong, &x.d_trong_so, k, Some(&s.moi))?;
    let vrm = ten_vrm::anh_xa(&s.ten);
    let bao_cao = BaoCaoDung {
        thanh_da_kep: da_ap,
        ha_tay_do,
        so_xuong: s.ten.len(),
        so_xuong_moi_dinh: tc.so_xuong_moi_dinh,
        so_xuong_moi_dinh_nguon: x.d_con_tro.windows(2).map(|c| c[1].saturating_sub(c[0])).max().unwrap_or(0),
        cat_k4: cat.k4,
        cat_k8: cat.k8,
        cat: cat.k,
        vrm_thieu_bat_buoc: ten_vrm::thieu_bat_buoc(&vrm),
        vrm_sai_cay: ten_vrm::sai_cay(&s.cha, &vrm),
    };
    let tam_xoay = (0..s.ten.len())
        .map(|b| ((dd.dau[b] - dd.tam[b]).length() > SAT).then(|| doi_truc::diem_ep(dd.tam[b])))
        .collect();
    let xuong: Vec<Xuong> = s
        .ten
        .into_iter()
        .zip(s.cha)
        .zip(kn.nghi.iter().zip(&kn.dai))
        .map(|((ten, cha), (m, &dai))| Xuong { ten, cha, nghi: m.as_mat4(), dai: dai as f32, lop: LopXuong::Chinh })
        .collect();
    let nv_py = NhanVat {
        ten: nv.ten.clone(),
        dinh: dinh.iter().map(|p| p.as_vec3()).collect(),
        tam: nv.tam.clone(),
        khung: BoKhung::moi(xuong, vrm)?,
        da: Some(da),
        ghi_chu: BTreeMap::from([("nguon".to_string(), format!("newcharmorph:{}", nv.ten))]),
        ..NhanVat::default()
    };
    let nv_gltf = doi_truc::nhan_vat(&nv_py);
    nv_gltf.kiem()?;
    Ok(KetQuaDung { nv: nv_gltf, tam_xoay, bao_cao })
}

#[cfg(test)]
#[path = "dung_thu.rs"]
mod thu;

#[cfg(test)]
#[path = "dung_vang.rs"]
pub(crate) mod vang;
