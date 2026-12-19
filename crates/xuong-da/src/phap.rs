//! Pháp tuyến đỉnh kiểu "gather": mỗi đỉnh tự cộng pháp tuyến các tam giác kề (CSR đỉnh → tam giác, chỉ số
//! tam giác tăng dần), nên chia luồng theo đỉnh không cần khoá và kết quả không phụ thuộc thứ tự luồng.
//! Thứ tự cộng (tam giác tăng dần, bắt đầu từ 0) giống bản "scatter" của xem cũ → trùng nó từng bit.
//! Ba cách cho cùng kết quả từng bit: tính thẳng (`phap_tuyen_gather`, không bộ đệm), hai lượt
//! (`phap_mat_khoi` → `phap_tu_mat_khoi`, bản đa luồng cũ, giữ để so) hoặc theo lát (`phap_khoi_lat`, bộ đệm
//! mặt nhỏ trong cache, dùng cho bản đa luồng từ DA-1.9 vòng 3).

use xuong_kieu::kieu::Vec3;

/// Bảng kề CSR: tam giác kề đỉnh i là `tam[con_tro[i]..con_tro[i+1]]` (chỉ số tam giác, tăng dần).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeTam {
    pub con_tro: Vec<u32>,
    pub tam: Vec<u32>,
}

/// Dựng bảng kề cho `n_dinh` đỉnh. Tam giác có chỉ số đỉnh ≥ `n_dinh` bị bỏ qua. Tam giác suy biến có một
/// đỉnh lặp thì đỉnh đó nhận tam giác hai lần (như bản scatter).
pub fn ke_tam(n_dinh: usize, tam: &[[u32; 3]]) -> KeTam {
    let hop_le = |t: &[u32; 3]| t.iter().all(|&v| (v as usize) < n_dinh);
    let mut dem = vec![0u32; n_dinh + 1];
    for t in tam.iter().filter(|t| hop_le(t)) {
        for &v in t {
            dem[v as usize + 1] += 1;
        }
    }
    for i in 0..n_dinh {
        dem[i + 1] += dem[i];
    }
    let mut ghi = dem.clone();
    let mut ds = vec![0u32; dem[n_dinh] as usize];
    for (k, t) in tam.iter().enumerate().filter(|(_, t)| hop_le(t)) {
        for &v in t {
            ds[ghi[v as usize] as usize] = k as u32;
            ghi[v as usize] += 1;
        }
    }
    KeTam { con_tro: dem, tam: ds }
}

/// Pháp tuyến mặt chưa chuẩn hoá `(b − a) × (c − a)` (độ dài = 2 × diện tích). Tam giác trỏ ngoài → 0.
#[inline]
pub fn phap_mat(dinh: &[Vec3], t: &[u32; 3]) -> Vec3 {
    match (dinh.get(t[0] as usize), dinh.get(t[1] as usize), dinh.get(t[2] as usize)) {
        (Some(&a), Some(&b), Some(&c)) => (b - a).cross(c - a),
        _ => Vec3::ZERO,
    }
}

/// Tổng các pháp tuyến mặt kề rồi chuẩn hoá; tổng 0 (hoặc không mặt nào) → (0, 1, 0).
#[inline]
fn chuan_hoa(s: Vec3) -> Vec3 {
    s.try_normalize().unwrap_or(Vec3::Y)
}

/// Các tam giác kề đỉnh `i` (rỗng nếu `i` ngoài bảng kề).
#[inline]
fn ke_cua(ke: &KeTam, i: usize) -> &[u32] {
    if i + 1 < ke.con_tro.len() {
        &ke.tam[ke.con_tro[i] as usize..ke.con_tro[i + 1] as usize]
    } else {
        &[]
    }
}

/// ra[i] = chuẩn hoá Σ (b − a) × (c − a) của các tam giác kề (trọng số theo diện tích); suy biến → (0, 1, 0).
/// Cần `ra.len() == dinh.len()` và `ke` dựng từ cùng `tam`. Không cấp phát.
pub fn phap_tuyen_gather(dinh: &[Vec3], tam: &[[u32; 3]], ke: &KeTam, ra: &mut [Vec3]) {
    gather_thang(dinh, tam, ke, 0, ra);
}

/// Như `phap_tuyen_gather` cho khối đỉnh `[dau, dau + ra.len())`.
fn gather_thang(dinh: &[Vec3], tam: &[[u32; 3]], ke: &KeTam, dau: usize, ra: &mut [Vec3]) {
    for (i, r) in ra.iter_mut().enumerate() {
        let mut s = Vec3::ZERO;
        for &k in ke_cua(ke, dau + i) {
            s += phap_mat(dinh, &tam[k as usize]);
        }
        *r = chuan_hoa(s);
    }
}

/// Số đỉnh mỗi lát của `phap_khoi_lat` (lưới cục bộ: ~1,35 × 8 192 pháp tuyến mặt ≈ 130 KB, nằm gọn L2).
const DINH_MOI_LAT: usize = 4096;

thread_local! {
    /// Bộ đệm pháp tuyến mặt của lát đang làm (mỗi luồng một cái, dùng lại giữa các khung).
    static DEM_LAT: std::cell::RefCell<Vec<Vec3>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Pháp tuyến đỉnh của khối `[dau, dau + ra.len())`, MỘT lượt theo lát: mỗi lát 4 096 đỉnh tính pháp tuyến
/// các mặt trong khoảng chỉ số `[t0, t1)` phủ mọi mặt kề lát vào bộ đệm nhỏ (nằm trong cache), rồi cộng như
/// `phap_tuyen_gather`. Không ghi/đọc lại bộ đệm mặt cả lưới (12 MB/1 triệu mặt) qua RAM. Lát không cục bộ
/// (khoảng mặt dài hơn số lượt kề — tính thẳng ít tích có hướng hơn) → tính thẳng. Trùng
/// `phap_tuyen_gather` từng bit (cùng `phap_mat`, cùng thứ tự cộng).
pub fn phap_khoi_lat(dinh: &[Vec3], tam: &[[u32; 3]], ke: &KeTam, dau: usize, ra: &mut [Vec3]) {
    DEM_LAT.with(|dem| {
        let mut dem = dem.borrow_mut();
        for (j, lat) in ra.chunks_mut(DINH_MOI_LAT).enumerate() {
            mot_lat(dinh, tam, ke, dau + j * DINH_MOI_LAT, lat, &mut dem);
        }
    });
}

/// Khoảng chỉ số mặt `[t0, t1]` phủ mọi mặt kề các đỉnh `[dau, dau + so)`, nếu lát "cục bộ": khoảng ngắn
/// hơn số lượt kề (tính cả khoảng ít tích có hướng hơn tính thẳng). Không cục bộ / rỗng / ngoài bảng → `None`.
fn khoang_mat(ke: &KeTam, dau: usize, so: usize) -> Option<(u32, u32)> {
    let cuoi = dau + so;
    if cuoi >= ke.con_tro.len() {
        return None;
    }
    // Mọi lượt kề của lát nằm liền nhau trong `ke.tam` → min/max một lát cắt liên tục.
    let ds = &ke.tam[ke.con_tro[dau] as usize..ke.con_tro[cuoi] as usize];
    let (t0, t1) = (ds.iter().copied().min()?, ds.iter().copied().max()?);
    (((t1 - t0) as usize) < ds.len()).then_some((t0, t1))
}

/// Lưới có cục bộ không (thứ tự mặt theo thứ tự đỉnh): xét tối đa 8 lát rải đều, đa số cục bộ → `true`.
/// Dùng để chọn giữa bản theo lát và bản hai lượt khi chạy đa luồng. Rẻ (≤ 8 lát × ~25k chỉ số).
pub fn luoi_cuc_bo(ke: &KeTam) -> bool {
    let n = ke.con_tro.len().saturating_sub(1);
    let so_lat = n.div_ceil(DINH_MOI_LAT);
    let so_mau = so_lat.min(8);
    let tot = (0..so_mau)
        .map(|j| j * so_lat / so_mau * DINH_MOI_LAT)
        .filter(|&dau| khoang_mat(ke, dau, DINH_MOI_LAT.min(n - dau)).is_some())
        .count();
    2 * tot > so_mau
}

/// Một lát của `phap_khoi_lat`.
fn mot_lat(dinh: &[Vec3], tam: &[[u32; 3]], ke: &KeTam, dau: usize, ra: &mut [Vec3], dem: &mut Vec<Vec3>) {
    let Some((t0, t1)) = khoang_mat(ke, dau, ra.len()) else {
        return gather_thang(dinh, tam, ke, dau, ra);
    };
    dem.clear();
    dem.extend(tam[t0 as usize..=t1 as usize].iter().map(|t| phap_mat(dinh, t)));
    for (i, r) in ra.iter_mut().enumerate() {
        let mut s = Vec3::ZERO;
        for &k in ke_cua(ke, dau + i) {
            s += dem[(k - t0) as usize];
        }
        *r = chuan_hoa(s);
    }
}

/// Lượt 1: pháp tuyến mặt của khối tam giác `[dau, dau + ra.len())`.
pub fn phap_mat_khoi(dinh: &[Vec3], tam: &[[u32; 3]], dau: usize, ra: &mut [Vec3]) {
    let tam = &tam[dau..dau + ra.len()];
    for (r, t) in ra.iter_mut().zip(tam) {
        *r = phap_mat(dinh, t);
    }
}

/// Lượt 2: pháp tuyến đỉnh của khối đỉnh `[dau, dau + ra.len())` từ pháp tuyến mặt `mat` (của lượt 1).
/// Trùng `phap_tuyen_gather` từng bit.
pub fn phap_tu_mat_khoi(mat: &[Vec3], ke: &KeTam, dau: usize, ra: &mut [Vec3]) {
    for (k, r) in ra.iter_mut().enumerate() {
        let mut s = Vec3::ZERO;
        for &t in ke_cua(ke, dau + k) {
            s += mat[t as usize];
        }
        *r = chuan_hoa(s);
    }
}
