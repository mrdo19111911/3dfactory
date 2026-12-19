//! Vùng màu da người thật trong CIELAB (D65, người quan sát 2°): xét trong/ngoài, đưa về màu gần nhất (`chieu_da`, theo
//! ΔE*ab 1976) và đường đi của màu khi kéo MỘT thanh R, G hoặc B (`keo_da`). Màu vào/ra là RGB TUYẾN TÍNH 0..1.
//!
//! Nguồn số (phổ kế; TB = trung bình nhóm, SD = độ lệch chuẩn):
//! - [X] Xiao và cs. 2017, Skin Res Technol 23(1):21–29, bảng 2 (960 người; máy d/8). TB (SD) của a*, b*: Hoa 9,8 (2,7),
//!   15,4 (1,8); Thái 9,7 (2,6), 17,9 (2,1). L* người Âu 29–73.
//! - [W] Wang, Luo và cs. 2017, Color Res Appl 42(6):764–774, bảng 4 (3 máy đo). Nhóm da tối: L* 38–42, C*ab 14,5–18,3,
//!   h_ab 51–62°; ba nhóm còn lại đo bằng máy TSR và d/8: h_ab 59–65°. Góc màu TB của mặt 56°, của tay chân 70°. Da sáng
//!   và da rất tối đều ít bão hoà hơn da vừa (dáng "quả chuối").
//! - [E] Everett và cs. 2012, Clin Nurs Res 21(4):495–516: da đen L* 46,5 ± 8,1 → TB − 2,5 SD ≈ 26.
use crate::mau_rgb::{sang_u8, tu_u8};

/// Mốc của vùng da: [L*, C*ab thấp nhất, cao nhất, h_ab thấp nhất, cao nhất (độ)]; giữa hai mốc nội suy thẳng.
/// - L* 24 và 81: [E] 26 và [X] 73, nới ra (ước) cho đủ 6 màu da của gói nhúng `mau/da` (L* 26,1–80,5).
/// - C* thấp nhất 14 ở da vừa: [X] TB − 2 SD của nhóm Thái = 14,4. Hai đầu 12: ước, theo dáng quả chuối [W].
/// - C* cao nhất 18 ở da tối: [W] nhóm da tối 18,3. Da vừa 26,5: [X] TB + 2 SD của nhóm Thái = 26,6. Da sáng 19: ước, theo
///   dáng quả chuối [W] (màu sẵn "Rất sáng" có C* 17,5).
/// - h cao nhất 64° ở da tối: [W] nhóm da tối cao nhất 61,8°, nới 2° (ước) → không ra ô liu. Từ L* 60: [W] tay chân 70°.
/// - h thấp nhất 44° (da ửng đỏ): ước, thấp hơn TB thấp nhất của [W] (51°) 7°. Da sáng 50°: ước → không ra hồng nhạt.
const VUNG: [[f32; 5]; 4] =
    [[24.0, 12.0, 18.0, 44.0, 64.0], [40.0, 14.0, 26.5, 44.0, 64.0], [60.0, 14.0, 26.5, 44.0, 70.0], [81.0, 12.0, 19.0, 50.0, 70.0]];
const L_TOI: f32 = VUNG[0][0];
const L_SANG: f32 = VUNG[3][0];
/// Sai số cho phép khi xét "trong vùng" (đơn vị CIELAB): rất nhỏ so với ngưỡng mắt thấy (~1).
const SAI: f32 = 0.01;
/// Kéo tiếp sau khi chạm mép: sau chừng này đơn vị L* thì sắc da (a*, b*) về lại như lúc bắt đầu kéo.
const VE_SAC_CU: f32 = 15.0;

fn f_lab(t: f32) -> f32 {
    if t > 216.0 / 24389.0 { t.cbrt() } else { t * (841.0 / 108.0) + 4.0 / 29.0 }
}

fn f_lab_nguoc(t: f32) -> f32 {
    if t > 6.0 / 29.0 { t * t * t } else { (t - 4.0 / 29.0) * (108.0 / 841.0) }
}

/// RGB tuyến tính (sRGB, D65) → CIELAB [L*, a*, b*].
pub fn lab([r, g, b]: [f32; 3]) -> [f32; 3] {
    let x = f_lab((0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b) / 0.950_47);
    let y = f_lab(0.212_672_9 * r + 0.715_152_2 * g + 0.072_175 * b);
    let z = f_lab((0.019_333_9 * r + 0.119_192 * g + 0.950_304_1 * b) / 1.088_83);
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

/// CIELAB → RGB tuyến tính. Vùng da nằm trọn trong gam sRGB nên kẹp chỉ bỏ sai số làm tròn.
fn tu_lab([l, a, b]: [f32; 3]) -> [f32; 3] {
    let fy = (l + 16.0) / 116.0;
    let (x, y, z) = (0.950_47 * f_lab_nguoc(fy + a / 500.0), f_lab_nguoc(fy), 1.088_83 * f_lab_nguoc(fy - b / 200.0));
    [
        3.240_454_2 * x - 1.537_138_5 * y - 0.498_531_4 * z,
        -0.969_266 * x + 1.876_010_8 * y + 0.041_556 * z,
        0.055_643_4 * x - 0.204_025_9 * y + 1.057_225_2 * z,
    ]
    .map(|x| x.clamp(0.0, 1.0))
}

/// [a*, b*] gần `[a, b]` nhất trong lát cắt độ sáng `l` của vùng da (lát cắt là một miếng hình quạt).
fn gan_lat(l: f32, [a, b]: [f32; 2]) -> [f32; 2] {
    let i = VUNG[1..3].iter().filter(|m| l > m[0]).count();
    let (p, q) = (VUNG[i], VUNG[i + 1]);
    let t = ((l - p[0]) / (q[0] - p[0])).clamp(0.0, 1.0);
    let [c0, c1, h0, h1] = [1, 2, 3, 4].map(|k| p[k] + t * (q[k] - p[k]));
    let (c, h) = (a.hypot(b), b.atan2(a).to_degrees());
    if (h0..=h1).contains(&h) {
        let k = c.clamp(c0, c1) / c;
        return [a * k, b * k];
    }
    let [x, y] = [h0, h1].map(|g| {
        let (s, co) = g.to_radians().sin_cos();
        let c = (a * co + b * s).clamp(c0, c1);
        [c * co, c * s]
    });
    let d = |q: [f32; 2]| (q[0] - a).hypot(q[1] - b);
    if d(x) <= d(y) { x } else { y }
}

/// Màu tuyến tính `c` có nằm trong vùng màu da người thật không.
pub fn trong_vung_da(c: [f32; 3]) -> bool {
    let [l, a, b] = lab(c);
    let [a2, b2] = gan_lat(l, [a, b]);
    (L_TOI - SAI..=L_SANG + SAI).contains(&l) && (a2 - a).hypot(b2 - b) <= SAI
}

/// Màu da người thật gần `c` nhất (ΔE*ab 1976); `c` đã trong vùng thì trả lại đúng `c`.
pub fn chieu_da(c: [f32; 3]) -> [f32; 3] {
    if trong_vung_da(c) {
        return c;
    }
    let [l, a, b] = lab(c);
    let cach2 = |l2: f32| {
        let [a2, b2] = gan_lat(l2, [a, b]);
        (l2 - l).powi(2) + (a2 - a).powi(2) + (b2 - b).powi(2)
    };
    // Dò L* từng đơn vị rồi chia ba quanh chỗ tốt nhất.
    let tho = (L_TOI as i32..=L_SANG as i32).map(|x| x as f32).min_by(|x, y| cach2(*x).total_cmp(&cach2(*y))).unwrap_or(L_TOI);
    let (mut lo, mut hi) = ((tho - 1.0).max(L_TOI), (tho + 1.0).min(L_SANG));
    for _ in 0..20 {
        let d = (hi - lo) / 3.0;
        if cach2(lo + d) <= cach2(hi - d) { hi -= d } else { lo += d }
    }
    let l2 = 0.5 * (lo + hi);
    let [a2, b2] = gan_lat(l2, [a, b]);
    tu_lab([l2, a2, b2])
}

/// Màu da khi kéo kênh `k` (0 = R, 1 = G, 2 = B) từ màu `goc` tới giá trị sRGB `v`; luôn nằm trong vùng da:
/// 1. còn trong vùng thì chỉ kênh `k` đổi;
/// 2. chạm mép thì đi tiếp dọc vùng da về phía sáng/tối tới khi kênh `k` = `v` (hai kênh kia tự dịch theo), sắc da về dần
///    như `goc`; hết vùng thì dừng (kênh `k` khi đó chưa tới `v`).
pub fn keo_da(goc: [f32; 3], k: usize, v: u8) -> [f32; 3] {
    let goc = chieu_da(goc);
    let mut u = sang_u8(goc)[k];
    let len = v > u;
    let mut mep = goc;
    loop {
        if u == v {
            return mep;
        }
        u = if len { u + 1 } else { u - 1 };
        let mut x = goc;
        x[k] = tu_u8([u; 3])[k];
        if !trong_vung_da(x) {
            break;
        }
        mep = x;
    }
    let ([l, a, b], [_, ga, gb]) = (lab(mep), lab(goc));
    let tai = |l2: f32| {
        let w = ((l2 - l).abs() / VE_SAC_CU).min(1.0);
        let [a2, b2] = gan_lat(l2, [a + w * (ga - a), b + w * (gb - b)]);
        tu_lab([l2, a2, b2])
    };
    let dich = tu_u8([v; 3])[k];
    let (mut gan, mut xa) = (l, if len { L_SANG } else { L_TOI });
    for _ in 0..20 {
        let giua = 0.5 * (gan + xa);
        if (tai(giua)[k] < dich) == len { gan = giua } else { xa = giua }
    }
    tai(xa)
}

/// Khoảng giá trị sRGB kênh `k` đi được khi kéo từ màu `goc`.
pub fn khoang_da(goc: [f32; 3], k: usize) -> (u8, u8) {
    let dau = |v| sang_u8(keo_da(goc, k, v))[k];
    (dau(0), dau(255))
}
