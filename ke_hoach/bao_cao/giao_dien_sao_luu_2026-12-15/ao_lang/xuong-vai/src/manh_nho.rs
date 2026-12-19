//! Giản lược proxy KHI KẸT (gói sửa VAI-3.5): `gian_canh` giữ topology (mỗi thành phần rời ≥ 3 đỉnh, góc biên
//! cố định) nên lưới có hàng trăm mảnh vụn (cúc, hạt, ren: 160/228 thành phần của một bộ thật nhỏ hơn một ô
//! proxy) không thể xuống ≤ ngân sách đỉnh. Thả điều kiện CÓ KIỂM SOÁT: thử lại sau khi bỏ khỏi lưới dựng
//! proxy các thành phần có diện tích < he × l² (l = cạnh đích), he = 1, 4, 16 (thành phần lớn nhất không bao
//! giờ bị bỏ). Đỉnh đẹp của mảnh bị bỏ vẫn bám vào tam giác proxy gần nhất (`bam_proxy`, phần dư khung → tư thế
//! nghỉ dựng lại đúng) — mảnh vụn đi theo vải gần nó, không tự mô phỏng. Số mảnh bị bỏ ghi vào báo cáo.
//! Vẫn kẹt → lỗi nêu nguyên nhân đo được: số thành phần, số cặp tam giác kề gập ngược (> 90°, lưới gập/chồng).

use crate::don_luoi::BaoCaoProxy;
use crate::gian_canh::gian_canh;
use crate::kieu::Vec3;

/// Hệ số ngưỡng diện tích (× l²) thử lần lượt.
pub const HE_MANH: [f64; 3] = [1.0, 4.0, 16.0];

type KetQua = (Vec<Vec3>, Vec<[u32; 3]>, Vec<bool>);

/// Thành phần liên thông (qua đỉnh chung) của từng tam giác; trả (mã thành phần mỗi tam giác, số thành phần).
pub fn thanh_phan_tam(so_dinh: usize, tam: &[[u32; 3]]) -> (Vec<u32>, usize) {
    let mut cha: Vec<u32> = (0..so_dinh as u32).collect();
    fn goc(cha: &mut [u32], mut x: u32) -> u32 {
        while cha[x as usize] != x {
            cha[x as usize] = cha[cha[x as usize] as usize];
            x = cha[x as usize];
        }
        x
    }
    for t in tam {
        for k in 1..3 {
            let (a, b) = (goc(&mut cha, t[0]), goc(&mut cha, t[k]));
            if a != b {
                cha[a.max(b) as usize] = a.min(b);
            }
        }
    }
    let mut ma = vec![u32::MAX; so_dinh];
    let mut so = 0usize;
    let tp = tam.iter().map(|t| {
        let r = goc(&mut cha, t[0]) as usize;
        if ma[r] == u32::MAX {
            (ma[r], so) = (so as u32, so + 1);
        }
        ma[r]
    });
    (tp.collect(), so)
}

/// Bỏ tam giác của các thành phần diện tích < `nguong` (m²), trừ thành phần lớn nhất; trả (tam giác còn lại,
/// số thành phần bị bỏ).
pub fn bo_manh_nho(dinh: &[Vec3], tam: &[[u32; 3]], nguong: f64) -> (Vec<[u32; 3]>, u32) {
    let (tp, so) = thanh_phan_tam(dinh.len(), tam);
    let mut dt = vec![0f64; so];
    for (t, &c) in tam.iter().zip(&tp) {
        let x = t.map(|i| dinh[i as usize]);
        dt[c as usize] += 0.5 * (x[1] - x[0]).cross(x[2] - x[0]).length() as f64;
    }
    let lon = (0..so).max_by(|&a, &b| dt[a].total_cmp(&dt[b]).then(b.cmp(&a))).unwrap_or(0);
    let bo: Vec<bool> = (0..so).map(|c| c != lon && dt[c] < nguong).collect();
    let con = tam.iter().zip(&tp).filter(|(_, &c)| !bo[c as usize]).map(|(t, _)| *t).collect();
    (con, bo.iter().filter(|&&b| b).count() as u32)
}

/// Số cặp tam giác kề (chung cạnh) có pháp tuyến ngược nhau (gập > 90°).
pub fn so_cap_gap(dinh: &[Vec3], tam: &[[u32; 3]]) -> usize {
    let n: Vec<Vec3> = tam.iter().map(|t| { let x = t.map(|i| dinh[i as usize]); (x[1] - x[0]).cross(x[2] - x[0]) }).collect();
    crate::ke_tam::ke_canh(tam)
        .iter()
        .enumerate()
        .flat_map(|(a, k3)| k3.iter().map(move |&b| (a, b)))
        .filter(|&(a, b)| b != u32::MAX && (a as u32) < b && n[a].dot(n[b as usize]) < 0.0)
        .count()
}

/// `gian_canh`, kẹt thì thử lại sau khi bỏ mảnh nhỏ (xem đầu file); ghi `bc.so_manh_bo`.
pub fn gian_canh_bo_manh(dinh: Vec<Vec3>, tam: Vec<[u32; 3]>, goc: Vec<bool>, toi_da: usize, l: f32, bc: &mut BaoCaoProxy) -> Result<KetQua, String> {
    let mut loi = match gian_canh(dinh.clone(), tam.clone(), goc.clone(), toi_da, l) {
        Ok(x) => return Ok(x),
        Err(e) => e,
    };
    let mut so_cu = 0;
    for he in HE_MANH {
        let (con, so) = bo_manh_nho(&dinh, &tam, he * (l as f64) * (l as f64));
        if so == so_cu {
            continue;
        }
        so_cu = so;
        match gian_canh(dinh.clone(), con, goc.clone(), toi_da, l) {
            Ok(x) => {
                bc.so_manh_bo = so;
                return Ok(x);
            }
            Err(e) => loi = e,
        }
    }
    let (_, so_tp) = thanh_phan_tam(dinh.len(), &tam);
    Err(format!(
        "{loi}; đã bỏ {so_cu} mảnh < {} m² vẫn kẹt — lưới có {so_tp} thành phần, {} cặp tam giác kề gập ngược > 90° (lưới gập/chồng)",
        HE_MANH[HE_MANH.len() - 1] * (l as f64) * (l as f64),
        so_cap_gap(&dinh, &tam)
    ))
}
