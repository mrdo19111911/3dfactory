//! `sinh_lai_xuong`: tìm điểm bám cho từng đỉnh mới (song song, tất định) rồi nội suy da + nút gạt.

use crate::kieu::{BaoCaoChuyen, LoiChuyen};
use crate::luoi_o::{LuoiO, Trung};
use crate::tron::{tron_da, tron_hinh};
use glam::Vec3;
use std::time::Instant;
use xuong_kieu::luoi::NhanVat;

/// Bán kính (mét) tìm tam giác cũ CÙNG PHÍA quanh mỗi đỉnh mới. Ngoài bán kính này mà chưa có ⇒ bám điểm gần nhất
/// bất kỳ và đếm vào `so_dinh_xa`. 1 cm: lớn hơn nhiều độ lệch hình của công cụ dọn lưới (cỡ µm), nhỏ hơn cỡ
/// một ngón tay để không bám sang chi khác.
pub const BAN_KINH_TIM: f32 = 0.01;

/// Mỗi luồng ít nhất chừng này đỉnh (dưới đó tạo luồng tốn hơn phần lợi).
const DINH_MOI_LUONG: usize = 4096;

/// Chép khung xương, bảng gắn da và nút gạt của `cu` sang lưới `moi` (cùng hình, khác số đỉnh).
/// `moi` giữ nguyên tên, đỉnh, tam giác, UV, pháp tuyến, nhóm vật liệu, ghi chú; khung / da / nút gạt của `moi`
/// (nếu có) bị thay. Tìm trên MỌI tam giác của `cu` (không xét nhóm / loại bề mặt). Không đọc ghi đĩa, không log.
pub fn sinh_lai_xuong(cu: &NhanVat, moi: &NhanVat) -> Result<(NhanVat, BaoCaoChuyen), LoiChuyen> {
    let t0 = Instant::now();
    if cu.khung.so_xuong() == 0 {
        return Err(LoiChuyen::CuKhongXuong);
    }
    let Some(da_cu) = &cu.da else { return Err(LoiChuyen::CuKhongDa) };
    if cu.tam.is_empty() {
        return Err(LoiChuyen::CuKhongMat);
    }
    if moi.dinh.is_empty() {
        return Err(LoiChuyen::MoiRong);
    }
    cu.kiem().map_err(|e| LoiChuyen::SaiKieu(format!("nhân vật gốc: {e:?}")))?;
    moi.kiem().map_err(|e| LoiChuyen::SaiKieu(format!("lưới mới: {e:?}")))?;

    let Some((trung, xa)) = diem_bam(cu, moi) else { return Err(LoiChuyen::CuKhongMat) };
    let da = tron_da(da_cu, &cu.tam, &trung, da_cu.nhieu_nhat());
    let hinh = tron_hinh(&cu.hinh, cu.dinh.len(), &cu.tam, &trung);
    let ra = NhanVat { khung: cu.khung.clone(), da: Some(da), hinh, ..moi.clone() };
    ra.kiem().map_err(|e| LoiChuyen::SaiKieu(format!("kết quả: {e:?}")))?;

    let mut d: Vec<f32> = trung.iter().map(|t| t.d2.sqrt() * 1000.0).collect();
    d.sort_unstable_by(f32::total_cmp);
    let p99 = d[((d.len() as f64 * 0.99).ceil() as usize).clamp(1, d.len()) - 1];
    let bc = BaoCaoChuyen {
        so_dinh: moi.dinh.len(),
        lech_p99_mm: p99,
        lech_max_mm: *d.last().unwrap_or(&0.0),
        so_dinh_xa: xa,
        ms: t0.elapsed().as_secs_f32() * 1000.0,
    };
    Ok((ra, bc))
}

/// Pháp tuyến đỉnh KHÔNG chuẩn hoá = Σ tích có hướng của tam giác kề (theo chiều quấn). Đỉnh lẻ → 0 (không lọc).
fn phap_dinh(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<Vec3> {
    let mut ra = vec![Vec3::ZERO; dinh.len()];
    for t in tam {
        let [a, b, c] = t.map(|i| i as usize);
        let n = (dinh[b] - dinh[a]).cross(dinh[c] - dinh[a]);
        ra[a] += n;
        ra[b] += n;
        ra[c] += n;
    }
    ra
}

/// Điểm bám (tam giác của `cu` + toạ độ trọng tâm) của mọi đỉnh `moi` + số đỉnh "xa"; `cu` không có tam giác hợp
/// lệ nào → None. Công khai để chẩn đoán / test. Chia khối liền nhau cho các luồng; mỗi đỉnh tính độc lập với cùng
/// dãy phép tính ⇒ kết quả không phụ thuộc số luồng (tất định từng bit).
pub fn diem_bam(cu: &NhanVat, moi: &NhanVat) -> Option<(Vec<Trung>, usize)> {
    let luoi = LuoiO::moi(&cu.dinh, &cu.tam);
    let phap_mat: Vec<Vec3> = cu
        .tam
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| cu.dinh[i as usize]);
            (b - a).cross(c - a)
        })
        .collect();
    let phap_moi = phap_dinh(&moi.dinh, &moi.tam);
    let mot = |i: usize| -> Option<(Trung, bool)> {
        let (p, n) = (moi.dinh[i], phap_moi[i]);
        if n != Vec3::ZERO {
            if let Some(t) = luoi.gan_nhat(p, BAN_KINH_TIM, |ti| phap_mat[ti as usize].dot(n) > 0.0) {
                return Some((t, false));
            }
        }
        Some((luoi.gan_nhat(p, f32::INFINITY, |_| true)?, n != Vec3::ZERO))
    };
    let n = moi.dinh.len();
    let so_luong = std::thread::available_parallelism().map_or(1, |x| x.get()).min(n.div_ceil(DINH_MOI_LUONG)).max(1);
    let mut ra = vec![None; n];
    let co_khoi = n.div_ceil(so_luong);
    std::thread::scope(|s| {
        for (k, khoi) in ra.chunks_mut(co_khoi).enumerate() {
            let mot = &mot;
            s.spawn(move || {
                for (j, o) in khoi.iter_mut().enumerate() {
                    *o = mot(k * co_khoi + j);
                }
            });
        }
    });
    let ra: Vec<(Trung, bool)> = ra.into_iter().collect::<Option<_>>()?;
    let xa = ra.iter().filter(|x| x.1).count();
    Some((ra.into_iter().map(|x| x.0).collect(), xa))
}
