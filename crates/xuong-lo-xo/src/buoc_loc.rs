//! Bước lò xo có PHA RỘNG: mỗi khớp chỉ thử các collider trong TẦM VỚI của nó — phần của TOC-2.7/3.6
//! (thân thật cho tóc có ~45–100 hình; mỗi khớp vét cả bộ thì chậm gấp nhiều lần).
//!
//! Tầm với: đuôi khớp j luôn cách đầu xương gốc của chuỗi ≤ T_j = Σ_{k≤j} l0_k (các đốt nối tiếp, mỗi đốt
//! dài đúng l0), và mọi điểm mà va chạm khớp j xét (mặt cầu bán kính l0_j quanh đầu khớp j) cũng vậy. Hình
//! có (khoảng cách từ đầu gốc tới lõi − R) > T_j + r_cham_j + `LE_TAM` không thể chạm khớp j → bỏ. Mỗi chuỗi
//! đo khoảng cách gốc → hình MỘT lần, rồi lọc theo T_j tăng dần; giữ thứ tự hình gốc. Chi phí lọc
//! (số chuỗi × số hình) phép đo + (số khớp × số hình) phép so sánh, thay cho (số khớp × số hình) phép đo.
//! Kết quả trùng `buoc` trừ ca hiếm khi lượt đẩy trung gian của `day_ra_dem` đi ra ngoài tầm với (sai khác
//! nhỏ, vẫn hợp lệ). Không cấp phát sau khung đầu.

use crate::buoc::{buoc_chuoi, L0_TOI_THIEU};
use crate::hinh_hoc::loi_gan;
use crate::loc_gan::LocGan;
use crate::kieu::{BoKhung, ChuoiLoXo, DemBuoc, LocVaCham, Mat4, TrangThaiLoXo, TuThe, VaChamTheGioi};

/// Lề thêm của tầm với (m).
pub const LE_TAM: f64 = 1e-3;

/// Chỉ số nhóm 0..64 để trỏ `&[j]` (khớp thứ ≥ 64 dùng nhóm 63 — tầm với lớn nhất đã tính tới đó).
const CHI_SO: [u32; 64] = {
    let mut a = [0u32; 64];
    let mut i = 0;
    while i < 64 {
        a[i] = i as u32;
        i += 1;
    }
    a
};

/// Như `buoc::buoc` nhưng mỗi khớp chỉ thử các hình trong tầm với (xem đầu tệp). `loc` giữ bộ nhớ tạm và
/// cộng dồn thống kê `so_hinh_thu` / `so_hinh_goc` / `so_khop`.
#[allow(clippy::too_many_arguments)]
pub fn buoc_loc(
    c: &[ChuoiLoXo],
    tt: &mut [TrangThaiLoXo],
    khung: &BoKhung,
    tu_the: &mut TuThe,
    mt: &mut [Mat4],
    vc: &VaChamTheGioi,
    loc: &mut LocVaCham,
    dt: f32,
) -> DemBuoc {
    let mut dem = DemBuoc::default();
    if !(dt.is_finite() && dt > 0.0) {
        dem.dt_sai = true;
        return dem;
    }
    let so = khung.so_xuong().min(mt.len()).min(tu_the.cuc_bo.len());
    loc.vc.hinh.clear();
    loc.vc.hinh.extend_from_slice(&vc.hinh);
    if loc.vc.nhom.len() < CHI_SO.len() {
        loc.vc.nhom.resize(CHI_SO.len(), Vec::new());
    }
    let mut gan = LocGan::moi();
    let mut gioi = [0.0f64; CHI_SO.len()];
    for (ch, st) in c.iter().zip(tt.iter_mut()) {
        let n = ch.khop.len().min(CHI_SO.len());
        loc.kc.clear();
        gan.bat_dau();
        let goc = st.nghi.first().filter(|g| g.xuong < so && g.cha.is_none_or(|p| p < so));
        if let Some(g) = goc {
            let m_cha = g.cha.map_or(Mat4::IDENTITY, |p| mt[p]);
            let dau = m_cha.as_dmat4().transform_point3(tu_the.cuc_bo[g.xuong].t.as_dvec3());
            for &gr in &ch.nhom_va_cham {
                for &i in vc.nhom.get(gr as usize).map(|v| v.as_slice()).unwrap_or(&[]) {
                    let Some(h) = vc.hinh.get(i as usize) else { continue };
                    let (q, r) = loi_gan(dau, h);
                    // NaN → giữ hình (không bỏ sót): khoảng cách −∞.
                    let d = (dau - q).length() - r;
                    let d = if d.is_nan() { f64::NEG_INFINITY } else { d };
                    loc.kc.push((i, d));
                }
            }
        }
        let mut tam = 0.0f64;
        for j in 0..n {
            let l0 = st.nghi.get(j).map_or(0.0, |g| g.l0);
            tam += if l0 >= L0_TOI_THIEU { l0 } else { 0.0 };
            let gioi_han = tam + ch.khop[j].r_cham as f64 + LE_TAM;
            gioi[j] = gioi_han;
            let ds = &mut loc.vc.nhom[j];
            ds.clear();
            ds.extend(loc.kc.iter().filter(|x| !(x.1 > gioi_han)).map(|x| x.0));
            loc.so_hinh_thu += ds.len() as u64;
            loc.so_hinh_goc += loc.kc.len() as u64;
        }
        loc.so_khop += n as u64;
        // Ứng viên lọc gần: hình qua được lọc tầm với của ít nhất một khớp (giới hạn tăng theo j), kèm
        // khoảng cách gốc để áp lại lọc tầm với từng khớp.
        let gioi_max = gioi[..n].iter().fold(f64::NEG_INFINITY, |a, &b| if b.is_nan() { f64::INFINITY } else { a.max(b) });
        for &(i, d) in loc.kc.iter().filter(|x| !(x.1 > gioi_max)) {
            gan.them(i, d, &vc.hinh[i as usize]);
        }
        let vc_loc = &loc.vc;
        let nhom = |j: usize| {
            let j = j.min(CHI_SO.len() - 1);
            (&CHI_SO[j..j + 1], gioi[j])
        };
        buoc_chuoi(ch, st, nhom, vc_loc, (dt as f64, loc.doan.into()), so, tu_the, mt, &mut dem, &mut gan);
    }
    dem
}
