//! Dữ liệu giả có đáp số biết trước cho các mục DA-3.x (không cần NGUON, không cần Python).
//! Hệ glTF (y lên), mét; tam giác ngược chiều kim đồng hồ nhìn từ ngoài.

use xuong_kieu::kieu::*;

/// Lưới trần: (đỉnh, tam giác).
pub type Luoi = (Vec<Vec3>, Vec<[u32; 3]>);

/// Trụ kín trục y, đáy y = 0, đỉnh y = h, `n` phân đoạn (n ≥ 3), có 2 nắp quạt.
/// Đỉnh: vòng đáy 0..n, vòng trên n..2n, tâm đáy 2n, tâm trên 2n+1. Đáp số giải tích: V = πr²h
/// (đa giác đều: V = n/2·r²·sin(2π/n)·h, xem `the_tich_tru_da_giac`).
pub fn tru_kin(r: f32, h: f32, n: usize) -> Luoi {
    let n = n.max(3);
    let mut dinh = Vec::with_capacity(2 * n + 2);
    for y in [0.0, h] {
        for i in 0..n {
            let g = std::f32::consts::TAU * i as f32 / n as f32;
            dinh.push(Vec3::new(r * g.cos(), y, r * g.sin()));
        }
    }
    dinh.push(Vec3::ZERO);
    dinh.push(Vec3::new(0.0, h, 0.0));
    let (n32, cd, ct) = (n as u32, 2 * n as u32, 2 * n as u32 + 1);
    let mut tam = Vec::with_capacity(4 * n);
    for i in 0..n32 {
        let j = (i + 1) % n32;
        tam.push([i, n32 + j, j]); // mặt bên, pháp tuyến hướng ra xa trục
        tam.push([i, n32 + i, n32 + j]);
        tam.push([cd, i, j]); // nắp đáy, pháp tuyến −y
        tam.push([ct, n32 + j, n32 + i]); // nắp trên, pháp tuyến +y
    }
    (dinh, tam)
}

/// πr²h.
pub fn the_tich_tru(r: f32, h: f32) -> f64 {
    std::f64::consts::PI * (r as f64).powi(2) * h as f64
}

/// Thể tích đúng của trụ đa giác đều n cạnh nội tiếp bán kính r.
pub fn the_tich_tru_da_giac(r: f32, h: f32, n: usize) -> f64 {
    let n = n as f64;
    0.5 * n * (r as f64).powi(2) * (std::f64::consts::TAU / n).sin() * h as f64
}

/// Trụ kín bọc thành `NhanVat` (không khung, không da).
pub fn nhan_vat_tru(r: f32, h: f32, n: usize) -> NhanVat {
    let (dinh, tam) = tru_kin(r, h, n);
    NhanVat { ten: "tru_gia".into(), dinh, tam, ..Default::default() }
}

/// Ống gập 90° dựng sẵn: cùng tam giác, đỉnh nghỉ (thẳng) và đỉnh gập.
#[derive(Clone, Debug, PartialEq)]
pub struct OngGap {
    pub nghi: Vec<Vec3>,
    pub gap: Vec<Vec3>,
    pub tam: Vec<[u32; 3]>,
}

/// Ống kín trục y từ −dai/2 tới +dai/2 (n phân đoạn, `so_tang` ≥ 2 tầng chẵn, có nắp). Bản gập: nửa trên (y > 0)
/// xoay CỨNG 90° quanh trục x qua gốc → (x, y, z) ↦ (x, −z, y); vòng y = 0 đứng yên (như LBS 1 xương/đỉnh, không
/// trộn): dải tam giác nối giữa vòng y = 0 và vòng kế bị kéo/lật, phía trong nếp hai nửa chồng nhau. Bản thẳng có
/// đáp số `the_tich_tru_da_giac(r, dai, n)`; bản gập KHÔNG có đáp số giải tích (đo được ≈ 0,975 V thẳng với
/// r = 0,04, dai = 0,4, n = 48, 20 tầng).
pub fn ong_gap_90(r: f32, dai: f32, n: usize, so_tang: usize) -> OngGap {
    let (n, so_tang) = (n.max(3), so_tang.max(2) & !1);
    let mut nghi = Vec::new();
    for k in 0..=so_tang {
        let y = -dai / 2.0 + dai * k as f32 / so_tang as f32;
        for i in 0..n {
            let g = std::f32::consts::TAU * i as f32 / n as f32;
            nghi.push(Vec3::new(r * g.cos(), y, r * g.sin()));
        }
    }
    let (cd, ct) = (nghi.len() as u32, nghi.len() as u32 + 1);
    nghi.push(Vec3::new(0.0, -dai / 2.0, 0.0));
    nghi.push(Vec3::new(0.0, dai / 2.0, 0.0));
    let (n32, tren) = (n as u32, (so_tang * n) as u32);
    let mut tam = Vec::new();
    for k in 0..so_tang as u32 {
        for i in 0..n32 {
            let j = (i + 1) % n32;
            let (a, b) = (k * n32, (k + 1) * n32);
            tam.push([a + i, b + j, a + j]);
            tam.push([a + i, b + i, b + j]);
        }
    }
    for i in 0..n32 {
        let j = (i + 1) % n32;
        tam.push([cd, i, j]);
        tam.push([ct, tren + j, tren + i]);
    }
    let gap = nghi.iter().map(|p| if p.y > 1e-7 { Vec3::new(p.x, -p.z, p.y) } else { *p }).collect();
    OngGap { nghi, gap, tam }
}

/// `ong_gap_90(0,04; 0,4; 48; 20)`: số tam giác lật khi phần xoay coi như đứng yên (pháp tuyến gập · pháp tuyến
/// nghỉ < 0), đếm lại ở `tests/tu_the_chuan.rs::f_gia_ong_gap_90_dem_lai`.
pub const ONG_GAP_90_LAT: usize = 40;
/// Như trên: số cặp tam giác không chung đỉnh cắt nhau ở bản gập / bản nghỉ, theo ĐÚNG quy ước module thật
/// (`xuyen::doan_cat_tam_f64`: nới f64 trước khi trừ, Möller–Trumbore nhân f = 1/det, ε = 1e-9; vét cạn =
/// `cap_tu_xuyen` BVH = 51, ổn định với ε 1e-15..1e-7). NHẠY phép thử: nhiều cặp chạm sát mép ở vòng y = 0 —
/// trừ p→q ở f32 hoặc chia det từng số cho 53, dựng toạ độ f64 thuần / ε ≥ 1e-6 cho 44; số 56 (DA-3.1) không tái
/// hiện được (xem kiem/bien_ban/DA-3.8.toml). Bộ đếm xuyên phải dùng đúng phép thử này khi so hằng.
pub const ONG_GAP_90_XUYEN: usize = 51;
pub const ONG_GAP_90_XUYEN_NGHI: usize = 0;

/// Số cặp tam giác (không chung đỉnh) cắt nhau trong `bo_xuyen`.
pub const SO_CAP_XUYEN: usize = 2;
/// Số tam giác lật trong `bo_lat`.
pub const SO_TAM_LAT: usize = 3;
/// Số tam giác của `bo_lat`.
pub const SO_TAM_BO_LAT: usize = 8;

/// 5 tam giác: T0⟂T1 xuyên nhau, T2⟂T3 xuyên nhau (cách xa cặp đầu 10 m), T4 CHUNG ĐỈNH với T0 và cũng cắt
/// T0 về hình học (phải bị loại vì chung đỉnh). Đáp số: `SO_CAP_XUYEN` = 2 cặp (0,1), (2,3).
pub fn bo_xuyen() -> Luoi {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let mut dinh = Vec::new();
    for dx in [0.0, 10.0] {
        dinh.extend([v(dx - 1.0, -1.0, 0.0), v(dx + 1.0, -1.0, 0.0), v(dx, 1.0, 0.0)]);
        dinh.extend([v(dx, -0.2, -1.0), v(dx, -0.2, 1.0), v(dx, 2.0, 0.0)]);
    }
    dinh.extend([v(-0.3, -0.5, -1.0), v(-0.3, -0.5, 1.0)]);
    let tam = vec![[0, 1, 2], [3, 4, 5], [6, 7, 8], [9, 10, 11], [0, 12, 13]];
    (dinh, tam)
}

/// Bộ lật: `SO_TAM_BO_LAT` tam giác rời nhau trong mặt y = 0; bản mới đổi chỗ 2 đỉnh đầu của tam giác 1, 4, 6
/// (pháp tuyến đảo). Không xương → phần xoay trộn = đơn vị. Trả (nghỉ, mới, tam).
pub fn bo_lat() -> (Vec<Vec3>, Vec<Vec3>, Vec<[u32; 3]>) {
    let mut nghi = Vec::new();
    let mut tam = Vec::new();
    for k in 0..SO_TAM_BO_LAT as u32 {
        let x = k as f32 * 0.1;
        nghi.extend([Vec3::new(x, 0.0, 0.0), Vec3::new(x + 0.05, 0.0, 0.0), Vec3::new(x, 0.0, -0.05)]);
        tam.push([3 * k, 3 * k + 1, 3 * k + 2]);
    }
    let mut moi = nghi.clone();
    for k in [1usize, 4, 6] {
        moi.swap(3 * k, 3 * k + 1);
    }
    (nghi, moi, tam)
}

/// Độ lệch trái/phải cài sẵn trong `luoi_doi_xung_lech` (m).
pub const LECH_CAI_SAN: f32 = 0.001;

/// Lưới đối xứng qua x = 0 có lệch cài sẵn.
#[derive(Clone, Debug, PartialEq)]
pub struct LuoiDoiXung {
    pub dinh: Vec<Vec3>,
    pub tam: Vec<[u32; 3]>,
    /// Đỉnh đối xứng đúng (theo cách dựng).
    pub doi: Vec<u32>,
    /// Đỉnh bị dời `LECH_CAI_SAN` theo +z (bên +x).
    pub dinh_lech: u32,
}

/// Lưới 5 hàng × 4 cột x ∈ {−0,1; −0,05; 0,05; 0,1}, đỉnh (hàng 2, x = 0,1) dời 1 mm theo z.
/// Đáp số: max lệch gương = `LECH_CAI_SAN`.
pub fn luoi_doi_xung_lech() -> LuoiDoiXung {
    let xs = [-0.1f32, -0.05, 0.05, 0.1];
    let mut dinh = Vec::new();
    let mut doi = Vec::new();
    for h in 0..5u32 {
        for (c, &x) in xs.iter().enumerate() {
            dinh.push(Vec3::new(x, 0.1 * h as f32, 0.02 * (h as f32 * 0.7).sin()));
            doi.push(h * 4 + (3 - c as u32));
        }
    }
    let mut tam = Vec::new();
    for h in 0..4u32 {
        for c in 0..3u32 {
            let (a, b) = (h * 4 + c, (h + 1) * 4 + c);
            tam.push([a, a + 1, b + 1]);
            tam.push([a, b + 1, b]);
        }
    }
    let dinh_lech = 2 * 4 + 3;
    dinh[dinh_lech as usize].z += LECH_CAI_SAN;
    LuoiDoiXung { dinh, tam, doi, dinh_lech }
}
