//! Dữ liệu giả cho chuyển dáng (MAT-2.5): "5 dáng thử" của đầu giả có mí (`gia_mi`) — cùng topology, khác
//! cỡ nhãn cầu / khe mí / độ tròn khe / môi — và hình L3 `eyeBlink` giả dựng giải tích trên một dáng.

use crate::gia::dau_gia;
use crate::gia_mi::{them_mi_mu, MotMi, CAO, DAY_MI, NHAN_CAU};
use crate::kieu::{Hinh, Vec3};

/// 5 dáng thử của kế hoạch: mặt gốc, Eyes big ±1, Eyes round +1, Lips full +1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DangThu {
    Goc,
    MatTo,
    MatNho,
    MatTron,
    MoiDay,
}

impl DangThu {
    pub const TAT_CA: [DangThu; 5] = [DangThu::Goc, DangThu::MatTo, DangThu::MatNho, DangThu::MatTron, DangThu::MoiDay];
}

/// (tỉ lệ bán kính nhãn cầu, khe mí giữa m, mũ độ tròn khe, dời tâm mắt ra ngoài/lên m, môi dày m).
fn thong_so(d: DangThu) -> (f32, f32, f32, [f32; 2], f32) {
    match d {
        DangThu::Goc => (1.0, 0.008, 1.0, [0.0, 0.0], 0.0),
        DangThu::MatTo => (1.1, 0.0105, 1.0, [0.0015, 0.001], 0.0),
        DangThu::MatNho => (0.92, 0.0055, 1.0, [-0.001, -0.0005], 0.0),
        DangThu::MatTron => (1.0, 0.010, 0.5, [0.0, 0.0], 0.0),
        DangThu::MoiDay => (1.0, 0.008, 1.0, [0.0, 0.0], 0.002),
    }
}

/// Đầu giả ở dáng `dang` (đỉnh, tam giác, hai mí). Mọi dáng cùng số đỉnh và cùng tam giác.
pub fn dau_gia_dang(dang: DangThu) -> (Vec<Vec3>, Vec<[u32; 3]>, Vec<MotMi>) {
    let (ty_r, khe, mu, dich, moi) = thong_so(dang);
    let (mut d, mut t) = dau_gia();
    let so_cau = d.len() - 2 * 86; // 2 nhãn cầu 2 + 7·12 đỉnh ở cuối `dau_gia`
    // Môi dày: đẩy vùng quanh khe miệng ra trước (Gauss σ 8 mm).
    let mieng = Vec3::new(0.0, -0.032, 0.088);
    for p in d[..so_cau].iter_mut() {
        *p += Vec3::Z * (moi * (-p.distance_squared(mieng) / (2.0 * 0.008 * 0.008)).exp());
    }
    let mut mi = Vec::new();
    for (k, &(c, r)) in NHAN_CAU.iter().enumerate() {
        let ben = if c.x > 0.0 { 1.0 } else { -1.0 };
        let c2 = c + Vec3::new(dich[0] * ben, dich[1], 0.0);
        for p in d[so_cau + 86 * k..so_cau + 86 * (k + 1)].iter_mut() {
            *p = c2 + (*p - c) * ty_r;
        }
        mi.push(them_mi_mu(&mut d, &mut t, c2, r * ty_r + DAY_MI, khe, mu));
    }
    (d, t, mi)
}

/// Góc (φ ngang, ψ ngẩng) của điểm trên vỏ mí tâm `c`.
fn goc_cau(p: Vec3, c: Vec3) -> (f32, f32, f32) {
    let h = p - c;
    let r = h.length();
    (h.x.atan2(h.z), (h.y / r).clamp(-1.0, 1.0).asin(), r)
}

/// Hình `eyeBlink` giả trên dáng `dinh` (mí dựng bởi `gia_mi`): mỗi cột mí quay quanh tâm nhãn cầu, bờ trên đi
/// phần `ty_tren` của quãng khép, hai bờ còn dây cung `khe_con` (âm = chớp quá tay, hai bờ đè nhau);
/// hàng trên cùng (ψ = ±CAO) đứng yên.
pub fn chop_gia(dinh: &[Vec3], mi: &[MotMi], khe_con: f32, ty_tren: f32) -> Hinh {
    let mut dich: Vec<(u32, Vec3)> = Vec::new();
    let psi_max = CAO.to_radians();
    for m in mi {
        // Mỗi cột: (φ, ψ bờ trên, ψ bờ dưới).
        let cot: Vec<(f32, f32, f32)> = m
            .cap
            .tren
            .iter()
            .zip(&m.cap.duoi)
            .map(|(&a, &b)| {
                let (phi, au, _) = goc_cau(dinh[a as usize], m.tam);
                (phi, au, goc_cau(dinh[b as usize], m.tam).1)
            })
            .collect();
        let ben = m.tren.iter().map(|&v| (v, true)).chain(m.duoi.iter().map(|&v| (v, false)));
        for (v, tren) in ben {
            let (phi, psi, r) = goc_cau(dinh[v as usize], m.tam);
            let Some(&(_, au, al)) = cot.iter().find(|x| (x.0 - phi).abs() < 1e-3) else { continue };
            let g = 2.0 * (khe_con * 0.5 / r).clamp(-1.0, 1.0).asin();
            let dong = ((au - al) - g).max(0.0);
            let (bo, bo_moi, dinh_ham) =
                if tren { (au, au - ty_tren * dong, psi_max) } else { (al, al + (1.0 - ty_tren) * dong, -psi_max) };
            let psi2 = bo_moi + (psi - bo) * (dinh_ham - bo_moi) / (dinh_ham - bo);
            let p = m.tam + r * Vec3::new(psi2.cos() * phi.sin(), psi2.sin(), psi2.cos() * phi.cos());
            dich.push((v, p - dinh[v as usize]));
        }
    }
    dich.sort_by_key(|x| x.0);
    Hinh { ten: "eyeBlink".into(), chi_so: dich.iter().map(|x| x.0).collect(), delta: dich.iter().map(|x| x.1).collect() }
}
