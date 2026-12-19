//! Bảng nền + cổng P CHÉP TAY từ `xuong/ke_hoach/02_da.md` mục 5 bảng A (người kiểm tự gõ, không đọc `nguong.rs`).
//! Nền: (V, lật, xuyên, nếp, giãn>2, bẹp<0,5, lồi mm, lõm mm); NaN / −1 = "–". Cổ: giãn ≤ 3, bẹp ≤ 12 (nền "(cũ)").
pub const N: f32 = f32::NAN;

pub struct Nen {
    pub ten: &'static str,
    pub v: f32,
    pub d: [i32; 5],
    pub loi: f32,
    pub lom: f32,
}

pub const NEN: [Nen; 12] = [
    Nen { ten: "khuyu_45", v: 1.001, d: [0, 0, 0, 0, 0], loi: 1.1, lom: 0.0 },
    Nen { ten: "khuyu_70", v: 0.966, d: [0, 0, 1, -1, -1], loi: 1.7, lom: -0.6 },
    Nen { ten: "khuyu_90", v: 0.986, d: [0, 0, 0, 0, 0], loi: 4.9, lom: -0.2 },
    Nen { ten: "khuyu_120", v: 0.928, d: [0, 0, 0, 1, 22], loi: 5.2, lom: -0.6 },
    Nen { ten: "khuyu_140", v: 0.885, d: [0, 27, 5, 6, 50], loi: 5.2, lom: -1.0 },
    Nen { ten: "goi_120", v: 0.966, d: [0, 0, 6, 36, 87], loi: 8.4, lom: -2.0 },
    Nen { ten: "hang_90", v: 1.004, d: [51, 89, 43, 95, 96], loi: 0.0, lom: -5.3 },
    Nen { ten: "vai_90", v: 0.954, d: [0, 0, 0, 10, 0], loi: 3.0, lom: 0.0 },
    Nen { ten: "vai_150", v: 0.870, d: [0, 0, 0, 60, 112], loi: 6.2, lom: -0.9 },
    Nen { ten: "co_cui_40", v: 1.02, d: [0, 0, -1, 3, 12], loi: N, lom: N },
    Nen { ten: "co_ngua_40", v: 0.96, d: [0, 0, -1, 3, 12], loi: N, lom: N },
    Nen { ten: "co_xoay_40", v: 0.98, d: [0, 0, -1, 3, 12], loi: N, lom: N },
];

/// Cổng P: (tên, dung sai V quanh 1, [lật, xuyên, nếp, giãn>2, bẹp] (−1 = không xét), lồi ≤, lõm ≥) — NaN = không xét.
pub const P: [(&str, f32, [i32; 5], f32, f32); 12] = [
    ("khuyu_45", 0.03, [0, 0, 0, -1, -1], 1.0, N),
    ("khuyu_70", 0.03, [0, 0, 1, -1, -1], 2.0, N),
    ("khuyu_90", 0.05, [0, 5, 5, -1, -1], 4.0, -3.0),
    ("khuyu_120", 0.05, [5, 10, 10, -1, -1], 8.0, N),
    ("khuyu_140", 0.05, [10, 20, -1, -1, -1], 10.0, N),
    ("goi_120", 0.05, [5, -1, -1, 15, 40], N, N),
    ("hang_90", 0.05, [20, 30, -1, -1, 60], N, N),
    ("vai_90", 0.03, [-1, -1, -1, 10, -1], N, N),
    ("vai_150", 0.05, [-1, -1, -1, -1, 37], N, N),
    ("co_cui_40", 0.03, [0, 0, -1, -1, 12], N, N),
    ("co_ngua_40", 0.03, [0, 0, -1, -1, 12], N, N),
    ("co_xoay_40", 0.03, [0, 0, -1, -1, 12], N, N),
];
