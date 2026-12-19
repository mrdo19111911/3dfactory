//! Dữ liệu GIẢ để crate thử độc lập (như `_phu_ong.ong_thu` của Python, ở hệ glTF): ống dọc trục +x từ
//! x = 0 tới `DAI`, trục ở y = `CAO`, z = 0; `SO_VONG` đỉnh/vòng × `SO_TANG` tầng; n xương bằng nhau nối đuôi.
//! Bản trộn: trọng số tuyến tính trong ±`NUA_TRON` quanh mỗi khớp. Bản cứng: mỗi đỉnh đúng 1 xương (w = 1).
//! Kèm đáp số f64 (`dap_so`) và kiểm dữ liệu (`kiem_gia`) — không gọi hàm lõi còn `todo!()`.

use std::f32::consts::TAU;
use xuong_kieu::kieu::{BoKhung, DMat4, DQuat, DVec3, Da, Mat4, NhanVat, Vec3};
use xuong_kieu::khung::{LopXuong, Xuong};

pub const SO_VONG: usize = 20;
pub const SO_TANG: usize = 61;
/// Chiều dài ống (mét).
pub const DAI: f32 = 0.6;
pub const BAN_KINH: f32 = 0.04;
/// Độ cao trục ống (trục y glTF, mét).
pub const CAO: f32 = 1.2;
/// Nửa bề rộng vùng trộn quanh khớp (mét).
pub const NUA_TRON: f32 = 0.03;

/// Ống 2 / 3 xương có vùng trộn; ống `so_xuong` xương mỗi đỉnh 1 xương (trọng số cứng 0/1).
#[rustfmt::skip]
pub fn ong_2_xuong() -> NhanVat { ong(2, false) }
#[rustfmt::skip]
pub fn ong_3_xuong() -> NhanVat { ong(3, false) }
#[rustfmt::skip]
pub fn ong_cung(so_xuong: usize) -> NhanVat { ong(so_xuong, true) }

/// Ống `so_xuong` (≥ 1) xương; `cung` = 1 xương/đỉnh, không thì có vùng trộn.
pub fn ong(so_xuong: usize, cung: bool) -> NhanVat {
    assert!(so_xuong >= 1, "ống cần ít nhất 1 xương");
    let mut da = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    for t in 0..SO_TANG {
        let hang = hang_da(t, so_xuong, cung);
        for _ in 0..SO_VONG {
            for &(b, w) in &hang {
                da.xuong.push(b);
                da.trong_so.push(w);
            }
            da.con_tro.push(da.xuong.len() as u32);
        }
    }
    let loai = if cung { "cung" } else { "tron" };
    NhanVat {
        ten: format!("ong_{so_xuong}_xuong_{loai}"),
        dinh: dinh_ong(),
        tam: tam_ong(),
        khung: khung_ong(so_xuong),
        da: Some(da),
        ..Default::default()
    }
}

/// Toạ độ x của tầng t.
pub fn x_tang(t: usize) -> f32 {
    DAI * t as f32 / (SO_TANG - 1) as f32
}

/// Đỉnh: tầng t, góc θ_j = 2πj/SO_VONG → (x_t, CAO + r·cosθ, r·sinθ); chỉ số = t·SO_VONG + j.
pub fn dinh_ong() -> Vec<Vec3> {
    let mut v = Vec::with_capacity(SO_VONG * SO_TANG);
    for t in 0..SO_TANG {
        for j in 0..SO_VONG {
            let th = TAU * j as f32 / SO_VONG as f32;
            v.push(Vec3::new(x_tang(t), CAO + BAN_KINH * th.cos(), BAN_KINH * th.sin()));
        }
    }
    v
}

/// Tam giác thân ống (kín quanh chu vi, không nắp), ngược chiều kim đồng hồ nhìn từ ngoài.
pub fn tam_ong() -> Vec<[u32; 3]> {
    let id = |t: usize, j: usize| (t * SO_VONG + j % SO_VONG) as u32;
    let mut ds = Vec::with_capacity(2 * SO_VONG * (SO_TANG - 1));
    for t in 0..SO_TANG - 1 {
        for j in 0..SO_VONG {
            ds.push([id(t, j), id(t, j + 1), id(t + 1, j + 1)]);
            ds.push([id(t, j), id(t + 1, j + 1), id(t + 1, j)]);
        }
    }
    ds
}

/// Khung n xương dọc +x, cha trước con. Cột Y = +x thế giới (đầu→đuôi), cột X = −y, cột Z = +z.
pub fn khung_ong(so_xuong: usize) -> BoKhung {
    let l = DAI / so_xuong as f32;
    let xs = (0..so_xuong)
        .map(|i| Xuong {
            ten: format!("xuong_{i}"),
            cha: i.checked_sub(1),
            nghi: Mat4::from_cols(
                Vec3::NEG_Y.extend(0.0),
                Vec3::X.extend(0.0),
                Vec3::Z.extend(0.0),
                Vec3::new(l * i as f32, CAO, 0.0).extend(1.0),
            ),
            dai: l,
            lop: LopXuong::Chinh,
        })
        .collect();
    BoKhung::moi(xs, Vec::new()).expect("khung ống giả hợp lệ")
}

/// Hàng da (xương, w) của tầng t, trọng số giảm dần.
fn hang_da(t: usize, n: usize, cung: bool) -> Vec<(u32, f32)> {
    if cung {
        return vec![((t * n / (SO_TANG - 1)).min(n - 1) as u32, 1.0)];
    }
    let (x, l) = (x_tang(t), DAI / n as f32);
    for j in 1..n {
        let xj = l * j as f32;
        if (x - xj).abs() < NUA_TRON {
            let wc = (x - (xj - NUA_TRON)) / (2.0 * NUA_TRON);
            let (cha, con) = (((j - 1) as u32, 1.0 - wc), (j as u32, wc));
            return if cha.1 >= con.1 { vec![cha, con] } else { vec![con, cha] };
        }
    }
    vec![(((x / l) as usize).min(n - 1) as u32, 1.0)]
}

/// Ma trận da f32 từ ma trận thế giới mới (f64): M[b] = W_mới[b] · nghi[b]⁻¹, tính f64 rồi ép f32.
pub fn ma_tran_da_tu(khung: &BoKhung, the_gioi_moi: &[DMat4]) -> Vec<Mat4> {
    the_gioi_moi
        .iter()
        .zip(&khung.xuong)
        .map(|(w, x)| (*w * x.nghi.as_dmat4().inverse()).as_mat4())
        .collect()
}

/// Đáp số f64: v'_i = Σ_j w_ij · (W_mới[b] · nghi[b]⁻¹) · v_i. Với ống cứng (1 xương/đỉnh) đây đúng là
/// biến đổi cứng của đỉnh theo xương của nó. Hàng rỗng giữ nguyên.
pub fn dap_so(nv: &NhanVat, the_gioi_moi: &[DMat4]) -> Vec<DVec3> {
    let m: Vec<DMat4> =
        the_gioi_moi.iter().zip(&nv.khung.xuong).map(|(w, x)| *w * x.nghi.as_dmat4().inverse()).collect();
    let da = nv.da.as_ref().expect("ống giả có da");
    (0..nv.dinh.len())
        .map(|i| {
            let p = nv.dinh[i].as_dvec3();
            let (xs, ws) = da.hang(i);
            if xs.is_empty() {
                return p;
            }
            xs.iter().zip(ws).map(|(&b, &w)| m[b as usize].transform_point3(p) * w as f64).sum()
        })
        .collect()
}

/// `so` biến đổi cứng giả ngẫu nhiên tất định (xoay trục bất kỳ góc ∈ [−π, π], dời ∈ [−0,5; 0,5] m).
pub fn bien_doi_cung(so: usize, hat: u64) -> Vec<DMat4> {
    let mut s = hat.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let mut ngau = move || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    (0..so)
        .map(|_| {
            let truc = DVec3::new(ngau() - 0.5, ngau() - 0.5, ngau() - 0.5).normalize_or(DVec3::Y);
            let goc = (ngau() * 2.0 - 1.0) * std::f64::consts::PI;
            let doi = DVec3::new(ngau() - 0.5, ngau() - 0.5, ngau() - 0.5);
            DMat4::from_rotation_translation(DQuat::from_axis_angle(truc, goc), doi)
        })
        .collect()
}

/// Kiểm dữ liệu giả: cha < con, CSR đúng cỡ, chỉ số xương hợp lệ, Σw = 1 ± 1e-5, w > 0 giảm dần, tam trong.
pub fn kiem_gia(nv: &NhanVat) -> Result<(), String> {
    let nx = nv.khung.so_xuong();
    for (i, x) in nv.khung.xuong.iter().enumerate() {
        if x.cha.is_some_and(|c| c >= i) {
            return Err(format!("xương {i}: cha không đứng trước"));
        }
    }
    let da = nv.da.as_ref().ok_or("thiếu da")?;
    let n = nv.dinh.len();
    if da.so_dinh() != n || da.con_tro[0] != 0 || da.con_tro[n] as usize != da.xuong.len() {
        return Err("con_tro sai cỡ".into());
    }
    if da.xuong.len() != da.trong_so.len() || da.con_tro.windows(2).any(|c| c[0] > c[1]) {
        return Err("CSR sai".into());
    }
    for i in 0..n {
        let (xs, ws) = da.hang(i);
        if xs.iter().any(|&b| b as usize >= nx) {
            return Err(format!("đỉnh {i}: xương ngoài khung"));
        }
        if ws.iter().any(|&w| w <= 0.0) || ws.windows(2).any(|c| c[0] < c[1]) {
            return Err(format!("đỉnh {i}: trọng số không dương/giảm dần"));
        }
        let s: f32 = ws.iter().sum();
        if !xs.is_empty() && (s - 1.0).abs() > 1e-5 {
            return Err(format!("đỉnh {i}: Σw = {s}"));
        }
    }
    if nv.tam.iter().flatten().any(|&v| v as usize >= n) {
        return Err("tam giác trỏ ngoài".into());
    }
    Ok(())
}
