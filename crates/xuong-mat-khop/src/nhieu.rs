//! Khớp nhiều hình (MAT-6.1): ghép cặp hình có đích gương nhau (núm L/R) → chỉ GIẢI hình đứng trước, hình sau lấy
//! nghiệm LẬT GƯƠNG (`khop_l3::khop_lat`) nên cặp L/R đối xứng đúng tới làm tròn f32 và đỡ một nửa việc giải. Hình cần
//! giải chia cho các luồng (`std::thread::scope`, không crate ngoài). Kết quả tất định, không phụ thuộc số luồng.

use crate::bai_khop::{delta_day, kiem_vao};
use crate::guong::Guong;
use crate::khop_l3::{chon_xuong, khop_hinh, khop_lat};
use crate::kieu::{Hinh, KhopXuong, LoiMat, TuyChonKhop, VaoKhop};
use glam::DVec3;
use std::sync::atomic::{AtomicUsize, Ordering};

/// `doi[i] = Some(j)`, j < i: hình i có đích gương của hình j (mỗi j ghép tối đa một i). Hình hỏng không ghép.
fn cap_guong(vao: &VaoKhop, dich: &[Hinh], g: &Guong, tc: &TuyChonKhop) -> Vec<Option<usize>> {
    let day: Vec<Option<Vec<DVec3>>> =
        dich.iter().map(|h| kiem_vao(vao, h).ok().map(|_| delta_day(vao.nen.len(), h, tc.ty_le_ho_tro).0)).collect();
    let lon: Vec<f64> = day.iter().map(|d| d.as_ref().map_or(0.0, |d| d.iter().map(|v| v.length()).fold(0.0, f64::max))).collect();
    let (mut doi, mut da_ghep) = (vec![None; dich.len()], vec![false; dich.len()]);
    for i in 0..dich.len() {
        let Some(b) = &day[i] else { continue };
        let gan = |j: usize| (lon[j] - lon[i]).abs() <= 2.0 * crate::guong::DUNG_SAI_DICH * lon[j];
        let j = (0..i).find(|&j| !da_ghep[j] && doi[j].is_none() && gan(j) && day[j].as_ref().is_some_and(|a| g.la_cap(a, b)));
        if let Some(j) = j {
            (doi[i], da_ghep[j]) = (Some(j), true);
        }
    }
    doi
}

/// Chạy `viec(i)` cho mọi i trong `ds` trên tối đa `so_luong` luồng; kết quả theo đúng thứ tự `ds`.
fn song_song<F>(ds: &[usize], so_luong: usize, viec: F) -> Vec<Result<KhopXuong, LoiMat>>
where
    F: Fn(usize) -> Result<KhopXuong, LoiMat> + Sync,
{
    let tiep = AtomicUsize::new(0);
    let so_luong = so_luong.min(ds.len()).max(1);
    let ra: Vec<(usize, Result<KhopXuong, LoiMat>)> = std::thread::scope(|s| {
        let tho: Vec<_> = (0..so_luong)
            .map(|_| {
                s.spawn(|| {
                    let mut cua = Vec::new();
                    loop {
                        let k = tiep.fetch_add(1, Ordering::Relaxed);
                        let Some(&i) = ds.get(k) else { break cua };
                        cua.push((k, viec(i)));
                    }
                })
            })
            .collect();
        tho.into_iter().flat_map(|t| t.join().unwrap_or_default()).collect()
    });
    let mut kq: Vec<Option<Result<KhopXuong, LoiMat>>> = (0..ds.len()).map(|_| None).collect();
    ra.into_iter().for_each(|(k, r)| kq[k] = Some(r));
    // Luồng hỏng (không thể với mã không panic) → hình của nó báo lỗi, thứ tự vẫn giữ.
    kq.into_iter().map(|r| r.unwrap_or_else(|| Err(LoiMat::Khac("luồng khớp L3 dừng bất thường".into())))).collect()
}

/// Như `khop_nhieu_luong` với số luồng = số lõi.
pub fn khop_nhieu(vao: &VaoKhop, dich: &[Hinh], tc: &TuyChonKhop) -> Vec<Result<KhopXuong, LoiMat>> {
    khop_nhieu_luong(vao, dich, tc, std::thread::available_parallelism().map_or(1, |n| n.get()))
}

/// Chọn xương + khớp nhiều hình trên `so_luong` luồng (1 = tuần tự). Hình có đích gương của một hình đứng trước lấy
/// nghiệm lật gương (`KhopXuong::lat_guong`); lật không được (xương thiếu gương) thì giải riêng.
pub fn khop_nhieu_luong(vao: &VaoKhop, dich: &[Hinh], tc: &TuyChonKhop, so_luong: usize) -> Vec<Result<KhopXuong, LoiMat>> {
    let mot = |h: &Hinh| chon_xuong(vao, h, tc).and_then(|c| khop_hinh(vao, h, &c, tc));
    let g = Guong::moi(vao);
    let doi = cap_guong(vao, dich, &g, tc);
    let goc: Vec<usize> = (0..dich.len()).filter(|&i| doi[i].is_none()).collect();
    let mut kq: Vec<Option<Result<KhopXuong, LoiMat>>> = (0..dich.len()).map(|_| None).collect();
    for (&i, r) in goc.iter().zip(song_song(&goc, so_luong, |i| mot(&dich[i]))) {
        kq[i] = Some(r);
    }
    for i in 0..dich.len() {
        let Some(j) = doi[i] else { continue };
        let lat = match &kq[j] {
            Some(Ok(k)) => khop_lat(vao, &dich[i], k, &g, tc),
            _ => Ok(None),
        };
        kq[i] = Some(lat.transpose().unwrap_or_else(|| mot(&dich[i])));
    }
    kq.into_iter().map(|r| r.unwrap_or_else(|| Err(LoiMat::Khac("thiếu kết quả khớp".into())))).collect()
}
