//! XUAT-5.3 — gỡ xương mặt khỏi khung + da, và áp bảng chỉ số cũ→mới lên chuyển động.
//! Pass (07 mục 5): trọng số dồn về tổ tiên còn giữ; tư thế nghỉ lệch 0; số xương ≤ thân + phụ + 4.
//! Thuật toán O(số xương + số ô da): một lượt cha-trước-con tính "xương giữ gần nhất" cho mọi xương.

use crate::kieu::LoiXuat;
use xuong_kieu::kieu::{BoKhung, ChuyenDong, Da, LopXuong, NhanVat, Xuong};

/// Chỉ số các xương lớp `LopXuong::Mat` của khung (tăng dần) — đầu vào mặc định cho `go`.
pub fn xuong_mat_theo_lop(k: &BoKhung) -> Vec<usize> {
    (0..k.so_xuong()).filter(|&i| k.xuong[i].lop == LopXuong::Mat).collect()
}

/// Gỡ các xương `xuong_mat` (chỉ số trong `nv.khung`, không cần sắp, trùng được) khỏi nhân vật.
/// - Trọng số da của xương bị gỡ dồn về tổ tiên GẦN NHẤT còn giữ (gộp ô trùng, giữ Σw = 1, sắp giảm dần).
/// - Khung mới giữ thứ tự cha trước con; con còn giữ của xương bị gỡ nối vào tổ tiên giữ gần nhất,
///   ma trận nghỉ THẾ GIỚI không đổi. `ten_vrm` trỏ xương bị gỡ (vd Jaw) thì bỏ cặp đó.
/// - `nghich_gan` (IBM) nếu có: giữ đúng ma trận của các xương còn lại (đánh lại chỉ số).
/// - Đỉnh, tam, uv, pháp, nhóm, nút gạt giữ nguyên (tư thế nghỉ lệch 0).
///
/// Trả (nhân vật mới, bảng dài = số xương cũ: `Some(chỉ số mới)` hoặc `None` nếu bị gỡ).
/// Lỗi: chỉ số ngoài khung, gỡ xương gốc không có tổ tiên giữ lại → `DauVaoSai`.
pub fn go(nv: &NhanVat, xuong_mat: &[usize]) -> Result<(NhanVat, Vec<Option<usize>>), LoiXuat> {
    let k = &nv.khung;
    let n = k.so_xuong();
    let mut bo = vec![false; n];
    for &b in xuong_mat {
        if b >= n {
            return Err(LoiXuat::DauVaoSai(format!("xương gỡ {b} ngoài khung ({n} xương)")));
        }
        bo[b] = true;
    }
    // Bảng cũ → mới (theo thứ tự cũ nên vẫn cha trước con) và "xương giữ gần nhất" (chính nó hoặc tổ tiên).
    let mut bang = vec![None; n];
    let mut giu: Vec<usize> = Vec::with_capacity(n);
    for b in 0..n {
        if !bo[b] {
            bang[b] = Some(giu.len());
            giu.push(b);
        }
    }
    let mut gan: Vec<usize> = Vec::with_capacity(n); // chỉ số MỚI của xương giữ gần nhất
    for (b, x) in k.xuong.iter().enumerate() {
        let g = match (bang[b], x.cha) {
            (Some(m), _) => m,
            (None, Some(c)) if c < b => gan[c],
            _ => return Err(LoiXuat::DauVaoSai(format!("gỡ xương '{}' không có tổ tiên nào được giữ", x.ten))),
        };
        gan.push(g);
    }
    let xuong: Vec<Xuong> = giu
        .iter()
        .map(|&b| {
            let x = &k.xuong[b];
            Xuong { cha: x.cha.map(|c| gan[c]), ..x.clone() }
        })
        .collect();
    let vrm = k.ten_vrm.iter().filter_map(|&(t, i)| bang.get(i).copied().flatten().map(|m| (t, m))).collect();
    let mut khung = BoKhung::moi(xuong, vrm)?;
    if let Some(ng) = &k.nghich_gan {
        let moi = giu.iter().map(|&b| ng.get(b).copied()).collect::<Option<Vec<_>>>();
        let moi = moi.ok_or_else(|| LoiXuat::DauVaoSai("nghich_gan ngắn hơn số xương".into()))?;
        khung.dat_nghich_gan(Some(moi))?;
    }
    let da = match &nv.da {
        Some(d) => Some(don_da(d, &gan)?),
        None => None,
    };
    Ok((NhanVat { khung, da, ..nv.clone() }, bang))
}

/// Đổi mỗi ô da sang xương giữ gần nhất (`gan`, chỉ số mới), gộp ô trùng (cộng ở f64), sắp giảm dần.
fn don_da(d: &Da, gan: &[usize]) -> Result<Da, LoiXuat> {
    let so_dinh = d.so_dinh();
    let mut ra = Da { con_tro: Vec::with_capacity(so_dinh + 1), ..Default::default() };
    ra.con_tro.push(0);
    let mut hang: Vec<(u32, f64)> = Vec::new();
    for i in 0..so_dinh {
        let (a, b) = (d.con_tro[i] as usize, d.con_tro[i + 1] as usize);
        let (Some(xs), Some(ws)) = (d.xuong.get(a..b), d.trong_so.get(a..b)) else {
            return Err(LoiXuat::DauVaoSai(format!("da hỏng ở đỉnh {i}")));
        };
        hang.clear();
        for (&x, &w) in xs.iter().zip(ws) {
            let m = *gan.get(x as usize).ok_or_else(|| LoiXuat::DauVaoSai(format!("da trỏ xương {x} ngoài khung")))?;
            match hang.iter_mut().find(|h| h.0 == m as u32) {
                Some(h) => h.1 += w as f64,
                None => hang.push((m as u32, w as f64)),
            }
        }
        hang.sort_by(|p, q| q.1.total_cmp(&p.1));
        for &(x, w) in &hang {
            ra.xuong.push(x);
            ra.trong_so.push(w as f32);
        }
        ra.con_tro.push(ra.xuong.len() as u32);
    }
    Ok(ra)
}

/// Áp bảng `bang` (kết quả của `go`) lên chuyển động: giữ cột xương còn lại theo chỉ số mới, bỏ cột xương
/// bị gỡ; `so_xuong` mới = số `Some` trong bảng. Kênh nút gạt, số khung, fps, lap, meta giữ nguyên.
/// Lỗi: `cd.so_xuong != bang.len()`, độ dài xoay/tịnh tiến ≠ F·B, hoặc bảng không phải song ánh lên 0..mới
/// → `DauVaoSai`.
pub fn ap_bang(cd: &ChuyenDong, bang: &[Option<usize>]) -> Result<ChuyenDong, LoiXuat> {
    let (f_n, b_n) = (cd.so_khung, cd.so_xuong);
    if b_n != bang.len() {
        return Err(LoiXuat::DauVaoSai(format!("bảng dài {}, chuyển động có {b_n} xương", bang.len())));
    }
    if cd.xoay.len() != f_n * b_n || cd.tinh_tien.len() != f_n * b_n {
        return Err(LoiXuat::DauVaoSai(format!("chuyển động '{}': xoay/tịnh tiến không dài F·B", cd.ten)));
    }
    let m = bang.iter().flatten().count();
    let mut thay = vec![false; m];
    for &j in bang.iter().flatten() {
        if j >= m || std::mem::replace(&mut thay[j], true) {
            return Err(LoiXuat::DauVaoSai(format!("bảng không phải song ánh lên 0..{m} (ở chỉ số {j})")));
        }
    }
    let mut ra = ChuyenDong {
        ten: cd.ten.clone(),
        fps: cd.fps,
        so_khung: f_n,
        so_xuong: m,
        xoay: Vec::with_capacity(f_n * m),
        tinh_tien: Vec::with_capacity(f_n * m),
        hinh: cd.hinh.clone(),
        lap: cd.lap,
        meta: cd.meta.clone(),
    };
    let mut cot: Vec<(usize, usize)> = bang.iter().enumerate().filter_map(|(b, j)| j.map(|j| (j, b))).collect();
    cot.sort_unstable();
    for f in 0..f_n {
        for &(_, b) in &cot {
            ra.xoay.push(cd.xoay[f * b_n + b]);
            ra.tinh_tien.push(cd.tinh_tien[f * b_n + b]);
        }
    }
    Ok(ra)
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::{chuyen_dong_gia, nhan_vat_gia, SO_XUONG_MAT, SO_XUONG_THAN};

    #[test]
    fn go_mat_con_than() {
        let nv = nhan_vat_gia();
        let mat = xuong_mat_theo_lop(&nv.khung);
        assert_eq!(mat.len(), SO_XUONG_MAT);
        let (moi, bang) = go(&nv, &mat).unwrap();
        assert_eq!(moi.khung.so_xuong(), SO_XUONG_THAN);
        let cd = ap_bang(&chuyen_dong_gia(&nv), &bang).unwrap();
        assert_eq!(cd.so_xuong, SO_XUONG_THAN);
    }
}
