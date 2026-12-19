//! Bản lề ngón GIẢM THEO PHẦN HỌ (DA-2.10 vòng 3, tuỳ chọn thử `CauHinhNgon::phan_ho`): như
//! `ban_le::them_sua_khop_voi`, nhưng mức gập e của đỉnh (vị trí trên dải, 0 = theo trên, 1 = theo dưới) nhân thêm
//! PHẦN HỌ f = (w_trên + w_dưới) / tổng trọng số của đỉnh. Lý do (luật chung, theo trọng số): đỉnh kẽ/màng (vd kẽ
//! cái–trỏ dính bàn 0,4 + đốt cái) chỉ thuộc khớp một phần f; cho nó theo trọn phép gập của khớp làm kẽ trượt giữa
//! hai phép xoay khác tâm → lật. Đỉnh thuần ngón f = 1 → y như bản lề.
//! KẾT QUẢ (Antonia, #14, `KHUYEN_DUNG` + `phan_ho`): TỆ HƠN — nắm tay P 17 → 0/30, Σ lật 166 → 510, giãn2 123 →
//! 1195 (đốt xa mất phần gập vì cũng dính xương phụ ngoài họ). Giữ làm tuỳ chọn thử để tái lập, mặc định không dùng.
//! (Biến thể đã thử trước đó — gộp xương ông vào họ trên ở đỉnh dính đốt dưới — cũng tệ hơn: lật 483, lồi 10,9 mm.)

use xuong_kieu::kieu::{BoKhung, LopXuong, NhanVat, Vec3};

use crate::ban_le::{ban_kinh_khop, doc_truc, o_vong, phan_vong, ten_sua, u_doc, KetQuaVong, ThamSoVong};
use crate::kieu::{BoBa, GhiPhu, LoiPhu, LuatPhu};
use crate::trong_so as ts;

/// `them_sua_khop_voi` với e nhân phần họ (xem đầu file).
pub fn them_phan_ho(nv: &NhanVat, ds: &[LuatPhu], k_toi_da: Option<usize>, ts_v: &ThamSoVong)
                    -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
    let (kh, n) = (&nv.khung, nv.dinh.len());
    let mut bb = ts::da_bo_ba(nv.da.as_ref().ok_or(LoiPhu::ThieuDa)?);
    let (mut ten, mut cha, mut nghi, mut dai, mut ghi) = (vec![], vec![], vec![], vec![], vec![]);
    let ho = |i: usize| -> Vec<u32> {
        std::iter::once(i).chain(ts::xuong_phu_con(kh, i, LopXuong::Xoan)).map(|j| j as u32).collect()
    };
    for luat in ds {
        let duoi = luat.duoi.as_deref().ok_or_else(|| LoiPhu::Khac(format!("ngón '{}' thiếu duoi", luat.tren)))?;
        let it = kh.vi_tri(&luat.tren).ok_or_else(|| LoiPhu::KhongCoXuong(luat.tren.clone()))?;
        let idu = kh.vi_tri(duoi).ok_or_else(|| LoiPhu::KhongCoXuong(duoi.into()))?;
        if kh.xuong[idu].cha != Some(it) {
            return Err(LoiPhu::KhongPhaiCon { tren: luat.tren.clone(), duoi: duoi.into() });
        }
        if kh.vi_tri(&ten_sua(duoi, 1)[0]).is_some() {
            return Err(LoiPhu::DaCoXuongPhu(duoi.into()));
        }
        let (ho_t, ho_d) = (ho(it), ho(idu));
        let (w_t, w_d) = (ts::tong_theo_dinh(&bb, &ho_t, n), ts::tong_theo_dinh(&bb, &ho_d, n));
        let nhuong: Vec<f64> = w_t.iter().zip(&w_d).map(|(a, b)| a.min(*b)).collect();
        let m = ts::mui(kh, &nv.dinh, idu);
        let Some(ban_kinh) = ban_kinh_khop(&m.r, &nhuong) else { continue };
        let h = (ts_v.rong * ban_kinh).min(ts_v.tran_dai * kh.xuong[it].dai.min(kh.xuong[idu].dai) as f64);
        let kq = vong(&nv.dinh, kh, &bb, [it, idu], [&ho_t, &ho_d], [&w_t, &w_d], h, kh.so_xuong() + ten.len(),
                      ts_v.so_vong);
        bb = kq.bo_ba;
        let ten_moi = ten_sua(duoi, kq.phan.len());
        ten.extend(ten_moi.iter().cloned());
        cha.extend(std::iter::repeat_n(it, kq.phan.len()));
        dai.extend(std::iter::repeat_n(ban_kinh as f32, kq.phan.len()));
        nghi.extend(kq.nghi);
        ghi.push(GhiPhu { loai: ts_v.loai.into(), tren: luat.tren.clone(), duoi: Some(duoi.into()), ten: ten_moi,
                          he_so: kq.phan, ban_kinh: ban_kinh as f32, rong: h as f32, ..Default::default() });
    }
    let khung = ts::noi_xuong(kh, &ten, &cha, &nghi, &dai, LopXuong::Sua)?;
    let da = ts::bo_ba_thanh_da(&bb, n, k_toi_da);
    let ra = NhanVat { khung, da: Some(da), ..nv.clone() };
    crate::can::can_bang(&ra, &mut ghi, None, ts_v.k_tran)?;
    Ok((ra, ghi))
}

/// `trong_so_vong` (dải hai phía) với e nhân phần họ f = tt / tổng hàng.
fn trong_so(w_t: &[f64], w_d: &[f64], tong: &[f64], t: &[f64], h: f64, so_vong: usize) -> Vec<f64> {
    let e: Vec<f64> = (0..t.len()).map(|v| {
        let tt = w_t[v] + w_d[v];
        let s = w_d[v] / if tt > 0.0 { tt } else { 1.0 };
        let (u, doc) = u_doc(t[v], h);
        let f = if tong[v] > 0.0 { (tt / tong[v]).min(1.0) } else { 1.0 };
        (u * doc + (1.0 - u) * s) * f
    }).collect();
    let mut w = ts::mu(&e, so_vong + 2);
    for (hang, v) in w.chunks_mut(so_vong + 2).zip(0..) {
        let tt = w_t[v] + w_d[v];
        hang.iter_mut().for_each(|x| *x *= tt);
    }
    w
}

/// `them_vong_voi` (dải hai phía) với `trong_so` ở trên.
#[allow(clippy::too_many_arguments)]
fn vong(dinh: &[Vec3], kh: &BoKhung, bb: &BoBa, [it, idu]: [usize; 2], [ho_t, ho_d]: [&[u32]; 2],
        [w_t, w_d]: [&[f64]; 2], h: f64, dau: usize, so_vong: usize) -> KetQuaVong {
    let c = so_vong + 2;
    let mut tong = vec![0.0; dinh.len()];
    bb.hang.iter().zip(&bb.gt).for_each(|(&v, &g)| tong[v as usize] += g);
    let w = trong_so(w_t, w_d, &tong, &doc_truc(kh, dinh, idu), h, so_vong);
    let m = ts::mui(kh, dinh, idu);
    let ti_le = |w_ho: &[f64], cot: usize| -> Vec<f64> {
        w_ho.iter().enumerate().map(|(v, &x)| if x > 0.0 { w[v * c + cot] / x } else { 0.0 }).collect()
    };
    let (ve_t, ve_d) = (ti_le(w_t, 0), ti_le(w_d, c - 1));
    let mut ra = bb.clone();
    for ((&v, &cot), g) in bb.hang.iter().zip(&bb.cot).zip(ra.gt.iter_mut()) {
        if ho_t.contains(&cot) {
            *g *= ve_t[v as usize];
        }
        if ho_d.contains(&cot) {
            *g *= ve_d[v as usize];
        }
    }
    let moi = o_vong(&w, so_vong, &m.w, dau as u32);
    ra.hang.extend(moi.hang);
    ra.cot.extend(moi.cot);
    ra.gt.extend(moi.gt);
    for (w_ho, cot, i) in [(w_t, 0, it), (w_d, c - 1, idu)] {
        for (v, &x) in w_ho.iter().enumerate() {
            let le = if x > 0.0 { 0.0 } else { w[v * c + cot] };
            if le != 0.0 {
                ra.hang.push(v as u32);
                ra.cot.push(i as u32);
                ra.gt.push(le);
            }
        }
    }
    let nghi = (0..so_vong).flat_map(|_| m.nghi.iter().copied()).collect();
    KetQuaVong { bo_ba: ra, nghi, phan: phan_vong(so_vong) }
}
