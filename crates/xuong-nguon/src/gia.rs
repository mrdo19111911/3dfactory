//! NGUON-2.5 — `NcmNhanVat` GIẢ để chạy `MayHinh` + `dung` không cần file ngoài.
//!
//! Đáp án tham khảo: `newcharmorph/gia.py::nhan_vat_gia()` (12 đỉnh, 2 kiểu "Kieu1"/"Kieu2", DON, DUONG, AM, 4 TO_HOP,
//! bản riêng kiểu 2, meta "tuoi", 4 xương goc/lung/co/tay) — golden `trong_so`/`luoi_nghi` ca `gia` thêm morph TAT
//! "Tat_thu" và lưu ở khoá `vao.gia.nv.*` (đọc bằng `doc_ncm::doc_truong(z, "vao.gia.nv.", …)`).
//! `ncm_gia()` Rust = bản đó + "Tat_thu" (đủ 5 loại). Riêng để chạy `dung` (cần leftUpperArm/rightUpperArm khi hạ
//! tay), `ncm_gia_rigify()` đổi/thêm xương tên rigify (goc, spine.001, upper_arm.L, forearm.L, upper_arm.R,
//! forearm.R), khớp CSR tổng 1, da CSR tổng 1, có đỉnh > 4 xương để thử cắt K.
//!
//! Số ngẫu nhiên của Python (`default_rng(7)`: độ lệch y của lưới gốc, chỉ số + delta morph) chép nguyên từng
//! bit f32 từ golden; `nen[1] = nen[0]·1.1 + 0.01` tính f32 như numpy (trùng từng bit, test `gia_thu`).
//! Hằng `Y`, `CHI_SO`, `DELTA` (và `CON_TRO`, `TEN_MORPH`) chép từ khoá `vao.gia.nv.*` của golden (giống nhau ở cả ba):
//! `xuong/vang/nguon/trong_so.npz` md5 d044c6a53666d7c0beedb858f5f0186d, `luoi_nghi.npz` md5
//! 9e48256e6643505f4a1a0333336df3df, `tu_the.npz` md5 1db04e42c1d1346bfcf3349684fef8b3 (sinh bởi
//! `xuong/vang_py/sinh_nguon_hinh.py` từ `newcharmorph/gia.py`). Golden sinh lại / đổi md5 → chép lại; test
//! `gia_trung_golden_tung_bit` sẽ báo khi lệch.

use crate::kieu::{BangMeta, BangThanh, BoXuongNguon, KhoMorph, NcmNhanVat, ThamSo, NGUON_CHARMORPH};
use glam::DVec3;

const N: usize = 12;
/// Độ lệch y (f32) của 12 đỉnh lưới gốc (`0.05·rng.standard_normal(12)`).
const Y: [f32; N] = [
    6.150767e-05, 0.014937277, -0.013706893, -0.04452959, -0.02273354, -0.04958233, 0.00300718, 0.06701076,
    -0.024610326, -0.031023744, 0.024492102, 0.017844351,
];
const TEN_MORPH: [&str; 9] = [
    "Don_rong", "Than_Cao_max", "Than_Cao_min", "Mat_A-B_max-max", "Mat_A-B_max-min", "Mat_A-B_min-max",
    "Mat_A-B_min-min", "Kieu2/Don_rong", "Tat_thu",
];
const CON_TRO: [usize; 10] = [0, 3, 7, 12, 18, 21, 25, 30, 36, 39];
const CHI_SO: [u32; 39] = [
    2, 7, 11, 0, 1, 4, 9, 2, 4, 9, 10, 11, 3, 4, 5, 6, 7, 9, 0, 1, 4, 0, 4, 5, 8, 4, 6, 7, 10, 11, 0, 2, 6, 8, 9, 11, 0,
    5, 11,
];
const DELTA: [f32; 117] = [
    0.03476516, -0.06721073, -0.022880789, -0.09506114, -0.064476885, -0.092086755, -0.011754557, -0.06337232,
    0.013563218, -0.026934644, -0.0024250473, 0.0056654494, -0.076506786, -0.023887664, -0.048925955, -0.040441863,
    0.05304493, -0.040376734, -0.0016260853, 0.044219494, -0.029180022, 0.067941174, -0.07735723, 0.042969134,
    0.0059677013, -0.03207352, 0.100020826, 0.038112987, -0.059964444, 0.0037258114, 0.028834479, -0.009439106,
    0.03414551, -0.003325866, 0.033362377, 0.07192613, -0.02896508, -0.009809799, 0.04493819, 0.057261102,
    -0.06617639, -0.039732117, 0.032345172, -0.09962099, -0.023158493, -0.0048643462, 0.06285075, 0.034470197,
    -0.01636067, -0.018428795, -0.01250977, 0.07617647, -0.021401247, -0.01518402, -0.055703357, -0.0005760734,
    -0.022179062, 0.05830639, 0.032654427, -0.0012071807, 0.03341905, -0.016993478, 0.05260632, 0.017334003,
    -0.084410205, -0.101766445, -0.015223844, -0.04499638, 0.008202639, 0.11223783, -0.04158616, -0.03119718,
    0.010270197, 0.024650665, -0.008820304, 0.0017643424, -0.05272423, 0.012991955, -0.042897824, 0.048603337,
    0.009637295, 0.0044653243, -0.029551418, -0.0059304913, -0.09988731, -0.056570373, 0.01814199, -0.106428355,
    0.042330425, -0.08730482, 0.06245744, 0.07208536, -0.0032902453, -0.013695814, -0.007993348, -0.048757616,
    0.05492934, -0.027144596, -0.0025595205, -0.03966482, -0.031303655, -0.063886255, 0.06285346, -0.0077043786,
    0.048296083, 0.00066622987, -0.034720175, -0.016334264, 0.0017096384, 0.067987375, 0.061236054, -0.025515353,
    -0.014898475, -0.02636921, 0.028486317, -0.002803222, 0.03734428,
];

fn chuoi(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn nen() -> Vec<Vec<[f32; 3]>> {
    let goc: Vec<[f32; 3]> = (0..N).map(|i| [[-0.2, 0.0, 0.2][i % 3], Y[i], 0.5 * (i / 3) as f32]).collect();
    let k2 = goc.iter().map(|p| p.map(|x| x * 1.1_f32 + 0.01_f32)).collect();
    vec![goc, k2]
}

/// Bảng thanh: 4 thanh, 9 morph (DON, DUONG, AM, 4 TO_HOP, DON bản riêng Kieu2, TAT).
fn bang_thanh() -> BangThanh {
    BangThanh {
        ten: chuoi(&["Don_rong", "Than_Cao", "Mat_A", "Mat_B"]),
        nho_nhat: vec![0.0, -1.0, -1.0, -1.0],
        lon_nhat: vec![1.0; 4],
        mac_dinh: vec![0.0; 4],
        nguon: vec![NGUON_CHARMORPH.to_string(); 4],
        loai: vec![0, 1, 2, 3, 3, 3, 3, 0, -1],
        tr_con_tro: vec![0, 1, 2, 3, 5, 7, 9, 11, 12, 12],
        tr_thanh: vec![0, 1, 1, 2, 3, 2, 3, 2, 3, 2, 3, 0],
        tr_dau: vec![1.0, 1.0, 1.0, 1.0, 1.0, 1.0, -1.0, -1.0, 1.0, -1.0, -1.0, 1.0],
    }
}

/// 4 xương: goc → lung (khớp 0) → co (khớp 1), goc → tay (khớp 2) (`_bo_xuong_gia`).
fn bo_xuong() -> BoXuongNguon {
    let t = 1.0 / 3.0;
    BoXuongNguon {
        ten: chuoi(&["goc", "lung", "co", "tay"]),
        cha: vec![-1, 0, 1, 0],
        khop_dau: vec![-1, 0, 1, 2],
        khop_duoi: vec![-1, 1, 3, -1],
        khop_ten: chuoi(&["k_lung", "k_co", "k_tay", "k_dinh"]),
        k_con_tro: vec![0, 3, 6, 8, 9],
        k_chi_so: vec![3, 4, 5, 6, 7, 8, 9, 11, 10],
        k_trong_so: vec![t, t, t, t, t, t, 0.5, 0.5, 1.0],
        k_lech: vec![DVec3::ZERO, DVec3::new(0.0, 0.01, 0.0), DVec3::ZERO, DVec3::new(0.0, 0.0, 0.02)],
        d_con_tro: vec![0, 1, 2, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21],
        d_xuong: vec![0, 0, 0, 0, 1, 0, 1, 0, 1, 1, 2, 1, 2, 1, 2, 2, 3, 2, 3, 2, 3],
        d_trong_so: vec![
            1.0, 1.0, 1.0, 0.4, 0.6, 0.4, 0.6, 0.4, 0.6, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.7, 0.3, 0.7, 0.3, 0.7, 0.3,
        ],
    }
}

/// Nhân vật giả = `newcharmorph.gia.nhan_vat_gia()` + morph TAT "Tat_thu" (trùng golden ca `gia`).
pub fn ncm_gia() -> NcmNhanVat {
    let mut bat = vec![vec![true; 9]; 2];
    bat[0][7] = false; // Kieu1 không dùng bản riêng của Kieu2
    bat[1][0] = false; // Kieu2 dùng bản riêng, tắt bản chung
    NcmNhanVat {
        ten: "gia".into(),
        tam: (0..8u32).map(|i| [i, i + 1, i + 3]).collect(),
        kieu_ten: chuoi(&["Kieu1", "Kieu2"]),
        nen: nen(),
        kieu_mac_dinh: 0,
        bat,
        kho: KhoMorph {
            ten: chuoi(&TEN_MORPH),
            n_dinh: N,
            con_tro: CON_TRO.to_vec(),
            chi_so: CHI_SO.to_vec(),
            delta: DELTA.as_chunks::<3>().0.to_vec(),
        },
        thanh: bang_thanh(),
        meta: BangMeta {
            ten: chuoi(&["tuoi"]),
            con_tro: vec![0, 2],
            thanh: vec![1, 0],
            c0: vec![-0.5, 0.0],
            c1: vec![0.75, 0.25],
        },
        xuong: Some(bo_xuong()),
        canh_bao: Vec::new(),
    }
}

/// Bộ xương 6 xương tên rigify: hông (tầng 0) → ngực (tầng 2), hai tay ngang từ đỉnh 8 (trái, +x) / 6 (phải).
/// 9 khớp, mỗi khớp tổng trọng số 1; đỉnh 10 nghe cả 6 xương (> 4, để thử cắt K).
fn bo_xuong_rigify() -> BoXuongNguon {
    let t = 1.0 / 3.0;
    let x = |v: f64| DVec3::new(v, 0.0, 0.0);
    BoXuongNguon {
        ten: chuoi(&["goc", "spine.001", "upper_arm.L", "forearm.L", "upper_arm.R", "forearm.R"]),
        cha: vec![-1, 0, 1, 2, 1, 4],
        khop_dau: vec![0, 1, 3, 4, 6, 7],
        khop_duoi: vec![1, 2, 4, 5, 7, 8],
        khop_ten: chuoi(&["k_hong", "k_lung", "k_nguc", "k_vai_L", "k_khuyu_L", "k_co_tay_L", "k_vai_R", "k_khuyu_R", "k_co_tay_R"]),
        k_con_tro: vec![0, 3, 6, 9, 10, 11, 12, 13, 14, 15],
        k_chi_so: vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 8, 8, 8, 6, 6, 6],
        k_trong_so: vec![t, t, t, t, t, t, t, t, t, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
        k_lech: vec![DVec3::ZERO, DVec3::ZERO, DVec3::ZERO, x(0.05), x(0.3), x(0.55), x(-0.05), x(-0.3), x(-0.55)],
        d_con_tro: vec![0, 1, 2, 3, 5, 7, 9, 12, 13, 16, 18, 24, 26],
        d_xuong: vec![0, 0, 0, 0, 1, 0, 1, 0, 1, 1, 4, 5, 1, 1, 2, 3, 4, 5, 0, 1, 2, 3, 4, 5, 2, 3],
        d_trong_so: vec![
            1.0, 1.0, 1.0, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.3, 0.5, 0.2, 1.0, 0.3, 0.5, 0.2, 0.6, 0.4, 0.3, 0.2, 0.15,
            0.15, 0.1, 0.1, 0.6, 0.4,
        ],
    }
}

/// Nhân vật giả có 6 xương tên rigify (chạy được `dung::tu_newcharmorph` cả khi hạ tay).
pub fn ncm_gia_rigify() -> NcmNhanVat {
    NcmNhanVat { ten: "gia_rigify".into(), xuong: Some(bo_xuong_rigify()), ..ncm_gia() }
}

/// Một bộ tham số giả hợp lệ với `ncm_gia()` (rỗng = mặc định).
pub fn tham_so_gia() -> ThamSo {
    let mut p = ThamSo::default();
    for (t, v) in [("Don_rong", 0.4), ("Than_Cao", 0.5), ("Mat_A", 0.3), ("Mat_B", -0.2)] {
        p.gia_tri.insert(t.into(), v);
    }
    p.meta.insert("tuoi".into(), 0.5);
    p
}

#[cfg(test)]
#[path = "gia_thu.rs"]
mod thu;
