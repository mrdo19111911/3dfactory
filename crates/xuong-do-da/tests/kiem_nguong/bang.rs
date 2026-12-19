//! Mức A VIẾT LẠI ĐỘC LẬP từ bảng A1–A7 trong da_nguong_de_xuat.md (không chép `bang_a.rs` của tác giả).
use xuong_do_da::kieu::Nguong;

/// Ngưỡng mức A của ô (tư thế, tên VRM) từ ngưỡng cũ; `s` = tỉ lệ cỡ người (nhân giới hạn mm).
pub fn nguong_a(t: &str, v: &str, cu: &Nguong, s: f32) -> Nguong {
    let mut n = cu.clone();
    let ngon_dai = v.ends_with("Proximal") && !v.contains("Thumb") && !v.contains("Metacarpal");
    match t {
        "ngoi_xom" if v.contains("UpperLeg") => n.bep05_max = Some(165),                       // A1
        "vai_150" if v.contains("UpperArm") => {                                                // A2 + A6
            n.bep05_max = Some(45);
            n.canh_min_min = Some(0.30);
            n.canh_max_max = Some(3.9);
            n.lat_max = Some(0);
        }
        "vai_90" if v.contains("UpperArm") => n.lat_max = Some(0),                              // A6
        "nam_tay" if ngon_dai => n.lat_max = Some(4),                                           // A3
        "nam_tay" if v.ends_with("ThumbProximal") => {                                          // A4
            n.v_max = Some(1.25);
            n.loi_max_mm = Some(4.0 * s);
        }
        "khuyu_120" | "khuyu_140" if v.contains("LowerArm") => {                                // A5
            n.lat_max = Some(2);
            n.xuyen_max = Some(4);
        }
        "goi_120" if v.contains("LowerLeg") => {                                                // A7
            n.xuyen_max = Some(2);
            n.loi_max_mm = Some(7.0 * s);
            n.lom_min_mm = Some(-4.0 * s);
        }
        _ => {}
    }
    n
}
