//! Mức A của ngưỡng P (điều phối quyết 2026-12-12, `ke_hoach/bao_cao/da_nguong_de_xuat.md` A3–A7): sửa theo TỪNG Ô
//! (tư thế + vùng VRM) lên ngưỡng P theo tư thế của `bang_p.rs`. A1, A2 (người kiểm bác) KHÔNG áp. Bảng cũ vẫn gọi được.

use crate::kieu::Nguong;

/// Chọn bảng ngưỡng P: `Moi` (mặc định của cổng, có A3–A7) hoặc `Cu` (trước 2026-12-12, để so trước/sau).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BangP {
    Cu,
    #[default]
    Moi,
}

/// Một dòng sửa: (tư thế, điều kiện vùng VRM, sửa). Số mm chưa nhân tỉ lệ cỡ người (cổng nhân sau bằng `nhan_mm`).
type Dong = (&'static str, fn(&str) -> bool, fn(&mut Nguong));

/// Gốc 4 ngón dài = đốt `Proximal` không phải ngón cái (ngón cái: `ThumbMetacarpal`/`ThumbProximal`/`ThumbDistal`).
fn goc_ngon_dai(v: &str) -> bool {
    v.ends_with("Proximal") && !v.contains("Thumb")
}

pub(super) const DONG_A: [Dong; 8] = [
    // A3: gốc trỏ/giữa/nhẫn/út (.01) lật 0 → ≤ 4
    ("nam_tay", goc_ngon_dai, |n| n.lat_max = Some(4)),
    // A3 mở rộng (điều phối): thumb.01 (ThumbMetacarpal) lật 0 → ≤ 1 (≈ 0,1 % của ~1 244 tam giác)
    ("nam_tay", |v| v.ends_with("ThumbMetacarpal"), |n| n.lat_max = Some(1)),
    // A4: thumb.02 V max 1,05 → 1,25; lồi 2 → 4 mm
    ("nam_tay", |v| v.ends_with("ThumbProximal"), |n| {
        n.v_max = Some(1.25);
        n.loi_max_mm = Some(4.0);
    }),
    // A5 (siết): khuỷu 120/140 lật ≤ 2, xuyên ≤ 4
    ("khuyu_120", |v| v.contains("LowerArm"), |n| {
        n.lat_max = Some(2);
        n.xuyen_max = Some(4);
    }),
    ("khuyu_140", |v| v.contains("LowerArm"), |n| {
        n.lat_max = Some(2);
        n.xuyen_max = Some(4);
    }),
    // A6 (siết): vai 90/150 thêm lật ≤ 0
    ("vai_90", |v| v.contains("UpperArm"), |n| n.lat_max = Some(0)),
    ("vai_150", |v| v.contains("UpperArm"), |n| n.lat_max = Some(0)),
    // A7 (siết): gối 120 thêm xuyên ≤ 2, lồi ≤ 7 mm, lõm ≥ −4 mm
    ("goi_120", |v| v.contains("LowerLeg"), |n| {
        n.xuyen_max = Some(2);
        n.loi_max_mm = Some(7.0);
        n.lom_min_mm = Some(-4.0);
    }),
];

/// Áp các dòng mức A khớp ô (`tu_the`, `vung`) lên `ng` (ngưỡng P theo tư thế).
pub(super) fn ap_muc_a(tu_the: &str, vung: &str, mut ng: Nguong) -> Nguong {
    for (t, khop, sua) in DONG_A.iter() {
        if *t == tu_the && khop(vung) {
            sua(&mut ng);
        }
    }
    ng
}
