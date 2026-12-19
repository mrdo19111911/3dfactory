//! Thể tích toàn thân: bỏ các thành phần liên thông nhỏ (mắt, răng, lưỡi) rồi cộng thể tích kín.
//! Chưa có hàm Python tương ứng (mới, DA-3.4); thành phần liên thông như `scipy connected_components` trong `do_da`.
//! Luật chung: thành phần giữ lại khi số đỉnh ≥ `ti_le_bo` × tổng số đỉnh (không tên riêng theo model).

use xuong_kieu::kieu::*;

/// Thành phần nhỏ hơn tỉ lệ này của tổng số đỉnh thì bỏ (mặc định 2 %).
pub const TI_LE_BO_MAC_DINH: f32 = 0.02;

/// Gốc của `i` trong rừng hợp-nhất (nén đường đi nửa bước).
fn goc(cha: &mut [u32], mut i: u32) -> u32 {
    while cha[i as usize] != i {
        let ong = cha[cha[i as usize] as usize];
        cha[i as usize] = ong;
        i = ong;
    }
    i
}

/// Nhãn thành phần liên thông (qua cạnh tam giác) của mỗi đỉnh; trả (nhãn mỗi đỉnh, số thành phần).
/// Đỉnh không thuộc tam giác nào là một thành phần riêng. Nhãn đánh 0.. theo thứ tự đỉnh nhỏ nhất của thành phần
/// (tất định). Tam giác trỏ ngoài `n_dinh` bị bỏ qua.
pub fn thanh_phan(n_dinh: usize, tam: &[[u32; 3]]) -> (Vec<u32>, usize) {
    let mut cha: Vec<u32> = (0..n_dinh as u32).collect();
    for t in tam.iter().filter(|t| t.iter().all(|&v| (v as usize) < n_dinh)) {
        let a = goc(&mut cha, t[0]);
        for &v in &t[1..] {
            let b = goc(&mut cha, v);
            if a != b {
                // gốc là đỉnh nhỏ hơn → nhãn tất định
                let (nho, lon) = if a < b { (a, b) } else { (b, a) };
                cha[lon as usize] = nho;
            }
        }
    }
    let mut nhan = vec![u32::MAX; n_dinh];
    let mut so = 0usize;
    for i in 0..n_dinh as u32 {
        let g = goc(&mut cha, i) as usize;
        if nhan[g] == u32::MAX {
            nhan[g] = so as u32;
            so += 1;
        }
        nhan[i as usize] = nhan[g];
    }
    (nhan, so)
}

/// Các tam giác thuộc thành phần có số đỉnh ≥ `ti_le_bo` × tổng số đỉnh.
pub fn tam_than_chinh(nv: &NhanVat, ti_le_bo: f32) -> Vec<[u32; 3]> {
    let n = nv.dinh.len();
    let (nhan, so) = thanh_phan(n, &nv.tam);
    let mut dem = vec![0usize; so];
    nhan.iter().for_each(|&l| dem[l as usize] += 1);
    let san = ti_le_bo.max(0.0) as f64 * n as f64;
    let giu: Vec<bool> = dem.iter().map(|&c| c as f64 >= san).collect();
    nv.tam.iter().filter(|t| (t[0] as usize) < n && giu[nhan[t[0] as usize] as usize]).copied().collect()
}

/// Thể tích toàn thân (m³) đo trên `dinh_moi`, chỉ các thành phần chính.
pub fn the_tich_than(nv: &NhanVat, dinh_moi: &[Vec3], ti_le_bo: f32) -> f64 {
    crate::the_tich::the_tich_kin(dinh_moi, &tam_than_chinh(nv, ti_le_bo))
}

/// V/V0 toàn thân.
pub fn ti_le_the_tich_than(nv: &NhanVat, dinh_moi: &[Vec3]) -> f32 {
    let v0 = the_tich_than(nv, &nv.dinh, TI_LE_BO_MAC_DINH);
    (the_tich_than(nv, dinh_moi, TI_LE_BO_MAC_DINH) / v0.max(1e-30)) as f32
}
