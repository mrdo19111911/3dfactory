//! Phép tính một đỉnh của bám mặt (`bam_mat`): bám (Newton có kiểm nghiệm / điểm gần nhất), dựng lại, khung tam
//! giác, hệ số pha theo kc, làm mượt pha dọc cạnh áo.

use crate::bam_mat::ChoBam;
use crate::bam_mat_than::ThanBam;
use crate::bam_truot::giai_newton;
use crate::kieu::Vec3;
use xuong_va_cham::kc_luoi::diem_gan_tam_giac;

/// Hệ số pha theo kc nghỉ tới thân: 1 khi d ≤ `bam`, 0 khi d ≥ `mo`, smoothstep giữa.
pub fn pha_kc(d: f32, bam: f32, mo: f32) -> f32 {
    let x = ((mo - d) / (mo - bam).max(1e-9)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Bám một đỉnh vào tam giác `t`: Newton (chỉ nhận nghiệm gần điểm gần nhất: mặt bám lệch ≤ d/2 + 1 mm, cao lệch
/// ≤ d/4 + 1 mm — loại nghiệm giả cao âm ở xa); không được → điểm gần nhất + cao dọc pháp tuyến nội suy. Phần dư
/// lưu trong khung cục bộ tam giác (xoay theo tam giác).
pub fn bam_mot(p: Vec3, t: u32, tb: &ThanBam, so_xap_xi: &mut u32) -> ChoBam {
    let tg = tb.tam[t as usize];
    let x = tg.map(|i| tb.dinh[i as usize]);
    let nk = tg.map(|i| tb.pt[i as usize]);
    let (q, b0) = diem_gan_tam_giac(p, x[0], x[1], x[2]);
    let d = (p - q).length();
    let hop = |b: Vec3, cao: f32| {
        let s = b.x * x[0] + b.y * x[1] + b.z * x[2];
        s.distance(q) <= 0.5 * d + 1e-3 && (cao - d).abs() <= 0.25 * d + 1e-3
    };
    let (bary, cao) = match giai_newton(p, x, nk, b0) {
        Some((b, c)) if hop(b, c) => (b, c),
        _ => {
            *so_xap_xi += 1;
            let nh = (b0.x * nk[0] + b0.y * nk[1] + b0.z * nk[2]).normalize_or_zero();
            (b0, (p - q).dot(nh))
        }
    };
    let mut c = ChoBam { tam: t, bary, cao, lech: Vec3::ZERO };
    let r = p - dung_mot(&c, x, nk);
    let k = khung_tam(x);
    c.lech = Vec3::new(r.dot(k[0]), r.dot(k[1]), r.dot(k[2]));
    c
}

/// Vị trí bám (chưa cộng phần dư): Σ bᵢ·xᵢ + cao·n̂(b).
#[inline]
pub fn dung_mot(c: &ChoBam, x: [Vec3; 3], n: [Vec3; 3]) -> Vec3 {
    let b = c.bary;
    b.x * x[0] + b.y * x[1] + b.z * x[2] + c.cao * (b.x * n[0] + b.y * n[1] + b.z * n[2]).normalize_or_zero()
}

/// Khung trực chuẩn của tam giác: (cạnh 0 chuẩn hoá, pháp tuyến × cạnh, pháp tuyến). Suy biến → 0.
#[inline]
pub fn khung_tam(x: [Vec3; 3]) -> [Vec3; 3] {
    let t = (x[1] - x[0]).normalize_or_zero();
    let n = (x[1] - x[0]).cross(x[2] - x[0]).normalize_or_zero();
    [t, n.cross(t), n]
}

/// Làm mượt pha dọc cạnh áo (Jacobi trung bình với kề, `vong` vòng, thứ tự cố định); đỉnh trùng giữ pha đại diện;
/// đỉnh không có chỗ bám (`co[i]` sai) giữ pha 0.
pub fn muot_pha(pha: &mut [f32], co: &[bool], tam: &[[u32; 3]], dai: &[u32], vong: usize) {
    if vong == 0 || tam.is_empty() {
        return;
    }
    let (mut tong, mut dem) = (vec![0.0f32; pha.len()], vec![0u32; pha.len()]);
    for _ in 0..vong {
        tong.iter_mut().for_each(|x| *x = 0.0);
        dem.iter_mut().for_each(|x| *x = 0);
        for t in tam {
            for k in 0..3 {
                let (a, b) = (dai[t[k] as usize] as usize, dai[t[(k + 1) % 3] as usize] as usize);
                (tong[a], tong[b], dem[a], dem[b]) = (tong[a] + pha[b], tong[b] + pha[a], dem[a] + 1, dem[b] + 1);
            }
        }
        for (i, p) in pha.iter_mut().enumerate() {
            if dem[i] > 0 && co[i] {
                *p = 0.5 * (*p + tong[i] / dem[i] as f32);
            }
        }
        for i in 0..pha.len() {
            pha[i] = pha[dai[i] as usize];
        }
    }
}
