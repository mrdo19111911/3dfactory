//! Chấm "mức B" (ĐỔI CÁCH CHẤM, chỉ mô phỏng trong test). Xuất phát từ ngưỡng mức A của ô, rồi:
//! (B1) lật, bẹp, xuyên: GIỮ giá trị ngưỡng nhưng chỉ đếm NGOÀI "dải nếp phía trong" (`do_them::dai_nep`; xuyên: bỏ cặp có
//!      cả hai tam giác trong dải) — CHỈ ở ô gập sâu có da chạm da thật (`O_NEP`: đùi háng 90 / ngồi xổm: lật, bẹp, xuyên;
//!      vai 150: bẹp). Lần chạy thử áp cho MỌI ô: dải chiếm 30–66 % vùng khuỷu/gối và phá thử "lật trong dải gối" lọt
//!      ⇒ không áp rộng;
//! (B2) cạnh min/max: phân vị 0,5 % / 99,5 % thay cực trị một cạnh, với GIÁ TRỊ NGƯỠNG CŨ (0,43 / 3,0) — không nới số.
//! Gồ cục bộ và độ sâu xuyên được đo (in ra) nhưng KHÔNG chấm: phân bố tự nhiên của chúng không tách được lỗi (xem báo cáo).
use super::bang_a::nguong_a;
use super::chay::ODo;
use xuong_do_da::kieu::ChiSo;
use xuong_do_da::nguong::kiem;

/// Ô áp B1: (tư thế, VRM chứa, áp cho lật+xuyên?).
pub const O_NEP: [(&str, &str, bool); 3] = [("hang_90", "UpperLeg", true), ("ngoi_xom", "UpperLeg", true), ("vai_150", "UpperArm", false)];

/// Danh sách chỉ số trượt theo mức B.
pub fn kiem_b(o: &ODo, s: f32) -> Vec<String> {
    let a = nguong_a(&o.tu_the, &o.vrm, &o.ng, s);
    let mut n = a.clone();
    (n.lat_max, n.bep05_max, n.xuyen_max, n.canh_min_min, n.canh_max_max) = (None, None, None, None, None);
    let mut ra = kiem(&o.cs, &n);
    let b = &o.b;
    let nep = O_NEP.iter().find(|x| x.0 == o.tu_the && o.vrm.contains(x.1));
    let (lat, xuyen) = if nep.is_some_and(|x| x.2) { (b.lat_ngoai, b.xuyen_ngoai) } else { (o.cs.lat, o.cs.xuyen_them) };
    let bep = if nep.is_some() { b.bep_ngoai } else { o.cs.bep05 };
    if let Some(m) = a.lat_max.filter(|&m| lat > m) {
        ra.push(format!("lat* {lat}>{m}"));
    }
    if let Some(m) = a.bep05_max.filter(|&m| bep > m) {
        ra.push(format!("bep* {bep}>{m}"));
    }
    if let Some(m) = a.xuyen_max.filter(|&m| xuyen > m) {
        ra.push(format!("xuyen* {xuyen}>{m}"));
    }
    if let Some(m) = o.ng.canh_min_min.filter(|&m| b.canh_lo < m) {
        ra.push(format!("canh_p0.5 {:.3}<{m}", b.canh_lo));
    }
    if let Some(m) = o.ng.canh_max_max.filter(|&m| b.canh_hi > m) {
        ra.push(format!("canh_p99.5 {:.2}>{m}", b.canh_hi));
    }
    ra
}

/// Như `kiem_b` cho số đo phá thử (ChiSo + ThemB riêng, cùng ô).
pub fn kiem_b_voi(o: &ODo, cs: &ChiSo, b: &super::do_them::ThemB, s: f32) -> Vec<String> {
    kiem_b(&ODo { cs: cs.clone(), b: b.clone(), ..o.clone() }, s)
}
