//! So kết quả Rust (`thuc`) với golden (`vang`) → [`KetQua`]. Không bao giờ panic:
//! khác độ dài → trượt có ghi chú; NaN ở bất kỳ bên nào → trượt.
//!
//! Đơn vị lệch theo hàm: `so_so`/`so_f32` = |Δ| từng ô; `so_vec3` = khoảng cách Euclid từng vector;
//! `so_mat4` = max |Δ| trên 16 ô của từng ma trận; `so_quat` = góc xoay (rad) giữa hai quat (q ≡ −q);
//! `so_nguyen` = |Δ| (phải 0); `so_chuoi` = 1 nếu khác. `o_lech_max` là chỉ số phần tử tương ứng.
//! `so_so_tuong_doi`/`so_f32_tuong_doi`: lệch = |Δ| từng ô, nhưng ngưỡng từng ô là
//! `tuyet_doi + tuong_doi·|vàng|`; `o_lech_max` là ô sát/vượt ngưỡng nhất (tỉ lệ |Δ|/ngưỡng ô lớn nhất).

use glam::{DVec4, Mat4, Quat, Vec3};

use crate::doc::mat4_thanh_hang;
use crate::kieu::{KetQua, Nguong, NguongTuongDoi};

/// So hai mảng số thực phẳng, từng ô.
pub fn so_so(khoa: &str, thuc: &[f64], vang: &[f64], n: Nguong) -> KetQua {
    if let Some(kq) = khac_do_dai(khoa, thuc.len(), vang.len(), &n.chuoi()) {
        return kq;
    }
    tong_hop(khoa, thuc.iter().zip(vang).map(|(a, b)| (a - b).abs()), n, |_| String::new())
}

/// Như [`so_so`] cho f32 (đổi sang f64 rồi so).
pub fn so_f32(khoa: &str, thuc: &[f32], vang: &[f32], n: Nguong) -> KetQua {
    let f = |v: &[f32]| v.iter().map(|&x| x as f64).collect::<Vec<_>>();
    so_so(khoa, &f(thuc), &f(vang), n)
}

/// So hai mảng số thực phẳng với ngưỡng tuyệt đối + tương đối (xem [`NguongTuongDoi`]).
/// `lech_max`/`rms` vẫn là |Δ| tuyệt đối; ô đạt khi |Δ| ≤ tuyet_doi + tuong_doi·|vàng|.
pub fn so_so_tuong_doi(khoa: &str, thuc: &[f64], vang: &[f64], n: NguongTuongDoi) -> KetQua {
    if let Some(kq) = khac_do_dai(khoa, thuc.len(), vang.len(), &n.chuoi()) {
        return kq;
    }
    let lech = thuc.iter().zip(vang).map(|(a, b)| (a - b).abs());
    let mut kq = tong_hop(khoa, lech, Nguong { tuyet_doi: f64::INFINITY, rms: n.rms }, |_| String::new());
    kq.nguong = n.chuoi();
    if kq.lech_max.is_infinite() {
        kq.dat = false; // NaN (đã ghi chú) hoặc ∞
        return kq;
    }
    // Ô có tỉ lệ |Δ| / ngưỡng ô lớn nhất (ngưỡng ô = 0 mà Δ ≠ 0 → tỉ lệ ∞).
    let ti_le = |i: usize| {
        let (d, cho) = ((thuc[i] - vang[i]).abs(), n.tuyet_doi + n.tuong_doi * vang[i].abs());
        if d == 0.0 { 0.0 } else if cho > 0.0 { d / cho } else { f64::INFINITY }
    };
    let (mut o, mut tot) = (0usize, 0.0f64);
    for i in 0..thuc.len() {
        if ti_le(i) > tot {
            (o, tot) = (i, ti_le(i));
        }
    }
    let moi_o_dat = (0..thuc.len()).all(|i| n.dat_o((thuc[i] - vang[i]).abs(), vang[i]));
    kq.dat = kq.dat && moi_o_dat;
    if tot > 0.0 {
        kq.o_lech_max = o;
        kq.ghi_chu = format!("ô {o}: thực {} vàng {} (|Δ|/ngưỡng ô = {tot:.3e})", thuc[o], vang[o]);
    }
    kq
}

/// Như [`so_so_tuong_doi`] cho f32 (đổi sang f64 rồi so).
pub fn so_f32_tuong_doi(khoa: &str, thuc: &[f32], vang: &[f32], n: NguongTuongDoi) -> KetQua {
    let f = |v: &[f32]| v.iter().map(|&x| x as f64).collect::<Vec<_>>();
    so_so_tuong_doi(khoa, &f(thuc), &f(vang), n)
}

/// So điểm/hướng: lệch = khoảng cách Euclid (tính bằng f64).
pub fn so_vec3(khoa: &str, thuc: &[Vec3], vang: &[Vec3], n: Nguong) -> KetQua {
    if let Some(kq) = khac_do_dai(khoa, thuc.len(), vang.len(), &n.chuoi()) {
        return kq;
    }
    let lech = thuc.iter().zip(vang).map(|(a, b)| (a.as_dvec3() - b.as_dvec3()).length());
    tong_hop(khoa, lech, n, |i| format!("thực {:?} vàng {:?}", thuc[i], vang[i]))
}

/// So ma trận: lệch mỗi ma trận = max |Δ| trên 16 ô; ghi chú nêu (hàng, cột) theo quy ước numpy.
pub fn so_mat4(khoa: &str, thuc: &[Mat4], vang: &[Mat4], n: Nguong) -> KetQua {
    if let Some(kq) = khac_do_dai(khoa, thuc.len(), vang.len(), &n.chuoi()) {
        return kq;
    }
    let o_max = |i: usize| -> (usize, f64) {
        let (a, b) = (mat4_thanh_hang(&thuc[i]), mat4_thanh_hang(&vang[i]));
        let mut tot = (0, 0.0);
        for j in 0..16 {
            let d = (a[j] - b[j]).abs();
            if d.is_nan() {
                return (j, f64::NAN);
            }
            if d > tot.1 {
                tot = (j, d);
            }
        }
        tot
    };
    let lech = (0..thuc.len()).map(|i| o_max(i).1);
    tong_hop(khoa, lech, n, |i| {
        let j = o_max(i).0;
        format!("ô [{}, {}]: thực {} vàng {}", j / 4, j % 4, mat4_thanh_hang(&thuc[i])[j], mat4_thanh_hang(&vang[i])[j])
    })
}

/// So số nguyên: phải bằng tuyệt đối.
pub fn so_nguyen(khoa: &str, thuc: &[i64], vang: &[i64]) -> KetQua {
    if let Some(kq) = khac_do_dai(khoa, thuc.len(), vang.len(), "= 0") {
        return kq;
    }
    let lech = thuc.iter().zip(vang).map(|(a, b)| (*a as f64 - *b as f64).abs());
    let mut kq = tong_hop(khoa, lech, Nguong::tuyet_doi(0.0), |i| format!("thực {} vàng {}", thuc[i], vang[i]));
    kq.nguong = "= 0".into();
    kq
}

/// So chuỗi: phải bằng tuyệt đối; lệch ô = 1 nếu khác.
pub fn so_chuoi<A: AsRef<str>, B: AsRef<str>>(khoa: &str, thuc: &[A], vang: &[B]) -> KetQua {
    if let Some(kq) = khac_do_dai(khoa, thuc.len(), vang.len(), "bằng") {
        return kq;
    }
    let lech = thuc.iter().zip(vang).map(|(a, b)| if a.as_ref() == b.as_ref() { 0.0 } else { 1.0 });
    let mut kq = tong_hop(khoa, lech, Nguong::tuyet_doi(0.0), |i| {
        format!("thực {:?} vàng {:?}", thuc[i].as_ref(), vang[i].as_ref())
    });
    kq.nguong = "bằng".into();
    kq
}

/// So quaternion theo góc xoay (rad) giữa hai quat, coi q ≡ −q; tự chuẩn hoá, tính bằng f64.
/// Công thức ổn định số: góc = 4·atan2(|a − s·b|, |a + s·b|), s = dấu(a·b).
pub fn so_quat(khoa: &str, thuc: &[Quat], vang: &[Quat], goc_max: f64) -> KetQua {
    let n = Nguong::tuyet_doi(goc_max);
    if let Some(kq) = khac_do_dai(khoa, thuc.len(), vang.len(), &format!("{} rad", n.chuoi())) {
        return kq;
    }
    let goc = |a: Quat, b: Quat| -> f64 {
        let (a, b) = (DVec4::from(a.to_array().map(f64::from)), DVec4::from(b.to_array().map(f64::from)));
        let (a, b) = (a / a.length(), b / b.length());
        let b = if a.dot(b) < 0.0 { -b } else { b };
        4.0 * (a - b).length().atan2((a + b).length())
    };
    let lech = thuc.iter().zip(vang).map(|(a, b)| goc(*a, *b));
    let mut kq = tong_hop(khoa, lech, n, |i| format!("thực {:?} vàng {:?}", thuc[i], vang[i]));
    kq.nguong = format!("{} rad", n.chuoi());
    kq
}

/// KetQua trượt khi hai mảng khác độ dài (`None` nếu bằng nhau).
fn khac_do_dai(khoa: &str, n_thuc: usize, n_vang: usize, nguong: &str) -> Option<KetQua> {
    (n_thuc != n_vang).then(|| KetQua {
        khoa: khoa.to_string(),
        lech_max: f64::INFINITY,
        o_lech_max: n_thuc.min(n_vang),
        rms: f64::NAN,
        nguong: nguong.to_string(),
        ghi_chu: format!("khác độ dài: thực {n_thuc}, vàng {n_vang}"),
        dat: false,
    })
}

/// Gộp dãy lệch từng phần tử thành KetQua. Lệch NaN → trượt (ô NaN đầu tiên được báo).
/// `chi_tiet(i)` mô tả phần tử i (gọi một lần cho ô lệch nhất).
fn tong_hop(khoa: &str, lech: impl Iterator<Item = f64>, n: Nguong, chi_tiet: impl Fn(usize) -> String) -> KetQua {
    let (mut max, mut o, mut tong2, mut dem, mut nan) = (0.0f64, 0usize, 0.0f64, 0usize, None);
    for (i, d) in lech.enumerate() {
        dem += 1;
        if d.is_nan() {
            nan.get_or_insert(i);
            continue;
        }
        tong2 += d * d;
        if d > max {
            (max, o) = (d, i);
        }
    }
    let rms = if dem == 0 { 0.0 } else { (tong2 / dem as f64).sqrt() };
    let (lech_max, o_lech_max, ghi_chu, co_nan) = match nan {
        Some(i) => (f64::INFINITY, i, format!("NaN ở phần tử {i}"), true),
        None if dem > 0 && max > 0.0 => (max, o, chi_tiet(o), false),
        None => (max, o, String::new(), false),
    };
    let dat = !co_nan && lech_max <= n.tuyet_doi && n.rms.is_none_or(|r| rms <= r);
    KetQua { khoa: khoa.to_string(), lech_max, o_lech_max, rms, nguong: n.chuoi(), ghi_chu, dat }
}
