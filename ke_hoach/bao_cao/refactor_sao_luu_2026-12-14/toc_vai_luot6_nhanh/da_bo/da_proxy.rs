//! Da (trọng số LBS) cho ĐỈNH PROXY của mảnh rộng — vị trí da của proxy cho giới hạn lệch theo da (`RongNhanh`).
//! Hai luật chung: chép da lưới hiển thị (`da_theo_luoi`, ưu tiên) hoặc lấy trọng số da THÂN nội suy trọng tâm tại điểm gần nhất trên thân nghỉ (`KcLuoi`),
//! gộp theo xương (thứ tự xương tăng dần), bỏ trọng số < 1e-4, chuẩn hoá tổng = 1. Tất định.

use crate::kieu::{Da, ThanMac, Vec3};
use xuong_va_cham::kc_luoi::{diem_gan_tam_giac, KcLuoi};

/// Da của các điểm `dinh` (ở dáng nghỉ của `than`). `kc` = `KcLuoi` thân nghỉ.
pub fn da_theo_than(dinh: &[Vec3], than: &ThanMac, kc: &KcLuoi) -> Da {
    let mut da = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    let mut hang: Vec<(u32, f32)> = Vec::new();
    for &p in dinh {
        hang.clear();
        let (_, ti) = kc.diem_gan(p);
        if let Some(t) = than.tam.get(ti as usize) {
            let x = t.map(|k| than.dinh[k as usize]);
            let b = diem_gan_tam_giac(p, x[0], x[1], x[2]).1;
            for (k, &v) in t.iter().enumerate() {
                let (xs, ws) = than.da.hang(v as usize);
                xs.iter().zip(ws).for_each(|(&xg, &w)| hang.push((xg, w * b[k])));
            }
        }
        hang.sort_by_key(|h| h.0);
        let mut gop: Vec<(u32, f32)> = Vec::new();
        for &(x, w) in &hang {
            match gop.last_mut() {
                Some(g) if g.0 == x => g.1 += w,
                _ => gop.push((x, w)),
            }
        }
        gop.retain(|g| g.1 >= 1e-4);
        let tong: f32 = gop.iter().map(|g| g.1).sum();
        if tong > 0.0 {
            gop.iter().for_each(|g| (da.xuong.push(g.0), da.trong_so.push(g.1 / tong)).1);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    da
}

/// Da của các điểm `dinh` chép từ đỉnh GẦN NHẤT của lưới hiển thị (`luoi`, da `da_luoi`, cùng dáng nghỉ) — đúng như
/// LBS của lưới hiển thị nơi đỉnh proxy trùng đỉnh hiển thị (proxy hàn). Vét cạn O(|dinh|·|luoi|), chỉ lúc dựng.
pub fn da_theo_luoi(dinh: &[Vec3], luoi: &[Vec3], da_luoi: &Da) -> Da {
    let mut da = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    for &p in dinh {
        let gan = (0..luoi.len()).min_by(|&a, &b| luoi[a].distance_squared(p).total_cmp(&luoi[b].distance_squared(p)));
        if let Some(j) = gan.filter(|&j| j < da_luoi.so_dinh()) {
            let (xs, ws) = da_luoi.hang(j);
            (da.xuong.extend_from_slice(xs), da.trong_so.extend_from_slice(ws));
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    da
}
