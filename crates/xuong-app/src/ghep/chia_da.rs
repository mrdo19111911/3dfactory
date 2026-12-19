//! Trọng số xương cho đỉnh mới của lưới đã chia nhỏ (dùng khi xuất). Hợp đồng: `ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_XUAT.md` (X-3).
use xuong_chia::BangChia;
use xuong_kieu::kieu::Da;

/// Da của lưới đã chia: hàng đỉnh gốc chép nguyên (thiếu hàng → rỗng); hàng đỉnh mới = trung bình hai hàng cha theo HỢP
/// xương, sắp giảm dần (hoà: chỉ số xương nhỏ trước), giữ tối đa `k_toi_da` xương (0 = không giới hạn), chuẩn hoá Σw = 1.
/// Hai cha rỗng → rỗng; một cha rỗng → lấy hàng cha kia. Số hàng = `bang.so_dinh()`.
pub fn noi_suy_da(bang: &BangChia, da: &Da, k_toi_da: usize) -> Da {
    let n = bang.so_dinh_goc as usize;
    let m = da.so_dinh().min(n);
    let mut ra = Da { con_tro: Vec::with_capacity(bang.so_dinh() + 1), ..Da::default() };
    ra.con_tro.push(0);
    if m > 0 {
        ra.con_tro.extend_from_slice(&da.con_tro[1..=m]);
        let cuoi = da.con_tro[m] as usize;
        ra.xuong.extend_from_slice(&da.xuong[..cuoi]);
        ra.trong_so.extend_from_slice(&da.trong_so[..cuoi]);
    }
    ra.con_tro.resize(n + 1, ra.xuong.len() as u32);
    let mut tam: Vec<(u32, f32)> = Vec::new();
    for &[a, b] in &bang.cha {
        tron_hang(&mut ra, a as usize, b as usize, k_toi_da, &mut tam);
    }
    ra
}

/// Thêm một hàng = trộn hàng `a` và `b` của chính `ra`.
fn tron_hang(ra: &mut Da, a: usize, b: usize, k: usize, tam: &mut Vec<(u32, f32)>) {
    tam.clear();
    let ((xa, wa), (xb, wb)) = (ra.hang(a), ra.hang(b));
    let gioi_han = if k == 0 { usize::MAX } else { k };
    match (wa.is_empty(), wb.is_empty()) {
        (true, true) => {}
        // một bên rỗng, bên kia đã đủ gọn: chép nguyên từng bit
        (true, false) if wb.len() <= gioi_han => tam.extend(xb.iter().copied().zip(wb.iter().copied())),
        (false, true) if wa.len() <= gioi_han => tam.extend(xa.iter().copied().zip(wa.iter().copied())),
        (ra_rong, rb_rong) => {
            let he = if ra_rong || rb_rong { 1.0 } else { 0.5 };
            tam.extend(xa.iter().zip(wa).chain(xb.iter().zip(wb)).map(|(&x, &w)| (x, w * he)));
            tam.sort_by_key(|p| p.0);
            gop_cung_xuong(tam);
            tam.sort_by(|p, q| q.1.total_cmp(&p.1).then(p.0.cmp(&q.0)));
            tam.truncate(gioi_han);
            let tong: f64 = tam.iter().map(|p| p.1 as f64).sum();
            if tong > 0.0 {
                tam.iter_mut().for_each(|p| p.1 = (p.1 as f64 / tong) as f32);
            }
        }
    }
    ra.xuong.extend(tam.iter().map(|p| p.0));
    ra.trong_so.extend(tam.iter().map(|p| p.1));
    ra.con_tro.push(ra.xuong.len() as u32);
}

/// Cộng trọng số các ô cùng xương (đã sắp theo xương).
fn gop_cung_xuong(tam: &mut Vec<(u32, f32)>) {
    let mut j = 0;
    for i in 0..tam.len() {
        if j > 0 && tam[j - 1].0 == tam[i].0 {
            tam[j - 1].1 += tam[i].1;
        } else {
            tam[j] = tam[i];
            j += 1;
        }
    }
    tam.truncate(j);
}
