//! Bảng ngưỡng THAY THẾ "mức A" (đổi giá trị, KHÔNG đổi cách chấm) — chỉ dùng trong test để mô phỏng; cổng không đổi.
//! Mỗi dòng: (tư thế, VRM chứa chuỗi, sửa). Ô không khớp dòng nào giữ ngưỡng P hiện tại. Căn cứ: `da_nguong_de_xuat.md`.
use xuong_do_da::kieu::{ChiSo, Nguong};
use xuong_do_da::nguong::kiem;

pub struct Dong {
    pub tu_the: &'static str,
    /// Chuỗi con của tên VRM ("" = mọi ô của tư thế).
    pub vung: &'static str,
    pub mo_ta: &'static str,
    pub sua: fn(&mut Nguong, f32),
}

/// Bảng mức A (s = tỉ lệ cỡ người, chỉ nhân ngưỡng mm).
pub const BANG_A: [Dong; 9] = [
    Dong { tu_the: "ngoi_xom", vung: "UpperLeg", mo_ta: "bẹp ≤ 60 → ≤ 165 (giữ lật ≤ 20, xuyên ≤ 30)", sua: |n, _| n.bep05_max = Some(165) },
    Dong { tu_the: "vai_150", vung: "UpperArm", mo_ta: "bẹp ≤ 37 → ≤ 45; cạnh min ≥ 0,43 → ≥ 0,30; cạnh max ≤ 3,0 → ≤ 3,9", sua: |n, _| {
        n.bep05_max = Some(45);
        n.canh_min_min = Some(0.30);
        n.canh_max_max = Some(3.9);
    } },
    Dong { tu_the: "nam_tay", vung: "Proximal", mo_ta: "gốc 4 ngón dài: lật 0 → ≤ 4 (≈ 0,1 % vùng)", sua: |n, _| n.lat_max = Some(4) },
    Dong { tu_the: "nam_tay", vung: "ThumbProximal", mo_ta: "thumb.02: V max 1,05 → 1,25; lồi ≤ 2 → ≤ 4 mm", sua: |n, s| {
        n.v_max = Some(1.25);
        n.loi_max_mm = Some(4.0 * s);
    } },
    Dong { tu_the: "khuyu_120", vung: "LowerArm", mo_ta: "SIẾT lật ≤ 5 → ≤ 2, xuyên ≤ 10 → ≤ 4", sua: |n, _| {
        n.lat_max = Some(2);
        n.xuyen_max = Some(4);
    } },
    Dong { tu_the: "khuyu_140", vung: "LowerArm", mo_ta: "SIẾT lật ≤ 10 → ≤ 2, xuyên ≤ 20 → ≤ 4", sua: |n, _| {
        n.lat_max = Some(2);
        n.xuyen_max = Some(4);
    } },
    Dong { tu_the: "vai_90", vung: "UpperArm", mo_ta: "SIẾT thêm lật ≤ 0 (chưa có ngưỡng lật)", sua: |n, _| n.lat_max = Some(0) },
    Dong { tu_the: "vai_150", vung: "UpperArm", mo_ta: "SIẾT thêm lật ≤ 0 (chưa có ngưỡng lật)", sua: |n, _| n.lat_max = Some(0) },
    Dong { tu_the: "goi_120", vung: "LowerLeg", mo_ta: "SIẾT thêm xuyên ≤ 2, lồi ≤ 7 mm, lõm ≥ −4 mm (chưa có)", sua: |n, s| {
        n.xuyen_max = Some(2);
        n.loi_max_mm = Some(7.0 * s);
        n.lom_min_mm = Some(-4.0 * s);
    } },
];

/// Ngưỡng mức A của ô (tư thế `t`, VRM `v`) từ ngưỡng hiện tại `cu`.
pub fn nguong_a(t: &str, v: &str, cu: &Nguong, s: f32) -> Nguong {
    let mut n = cu.clone();
    for d in BANG_A.iter().filter(|d| d.tu_the == t && v.contains(d.vung)) {
        // "Proximal" không áp cho ngón cái (ThumbProximal có dòng riêng)
        if d.vung == "Proximal" && v.contains("Thumb") {
            continue;
        }
        (d.sua)(&mut n, s);
    }
    n
}

/// Trượt theo ngưỡng hiện tại và theo mức A.
pub fn hai_muc(t: &str, v: &str, cs: &ChiSo, cu: &Nguong, s: f32) -> (Vec<String>, Vec<String>) {
    (kiem(cs, cu), kiem(cs, &nguong_a(t, v, cu, s)))
}
