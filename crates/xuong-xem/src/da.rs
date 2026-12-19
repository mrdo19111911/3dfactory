//! Gắn da bằng CPU: nút gạt → gắn da (CSR, không giới hạn số xương mỗi đỉnh) → pháp tuyến mượt.
//! Không cấp phát mỗi khung: dùng lại `LuoiRa` và `BoDem`. Dữ liệu lệch cỡ / chỉ số sai thì bỏ qua, không panic.
//! Đây là ĐƯỜNG NHANH; bản tham chiếu là `xuong_kieu::lbs` (lệch ≤ 1e-5 m, thử ở `tests/doi_chieu_loi.rs`).
//! Không gọi thẳng lõi vì: lõi panic khi chỉ số sai, và cộng Σ w·(M·p) thay vì trộn ma trận trước → lệch
//! ~5e-7 m, đủ làm đổi vài byte ảnh chuẩn.

use crate::kieu::{Da, LuoiRa, NhanVat, TuThe};
use glam::{Mat4, Vec3, Vec3A};
use std::cell::RefCell;

/// Ma trận da 3×4: ba cột xoay–co giãn và cột dời (hàng cuối của Mat4 luôn là 0 0 0 1 nên bỏ).
type Ma34 = [Vec3A; 4];

/// Bộ nhớ dùng lại giữa các khung hình.
#[derive(Default)]
pub struct BoDem {
    tg: Vec<Mat4>,
    ma: Vec<Ma34>,
}

thread_local! {
    /// Bộ đệm riêng của `gan_da` (mỗi luồng một cái) để hàm không cấp phát lại mỗi khung.
    static BO_DEM: RefCell<BoDem> = RefCell::new(BoDem::default());
}

/// Ma trận thế giới của từng xương ở tư thế `tt`. Xương thiếu trong `tt` lấy tư thế nghỉ.
pub fn the_gioi(nv: &NhanVat, tt: &TuThe) -> Vec<Mat4> {
    let mut ra = Vec::with_capacity(nv.xuong.len());
    the_gioi_vao(nv, tt, &mut ra);
    ra
}

/// Như `the_gioi` nhưng ghi vào bộ nhớ có sẵn. Xương xếp cha trước con nên chỉ cần một lượt.
pub fn the_gioi_vao(nv: &NhanVat, tt: &TuThe, ra: &mut Vec<Mat4>) {
    ra.clear();
    for (i, x) in nv.xuong.iter().enumerate() {
        let cuc_bo = tt.cuc_bo.get(i).unwrap_or(&x.nghi).ma_tran();
        // cha sai thứ tự (≥ i) thì coi như xương gốc
        let m = match x.cha.and_then(|c| ra.get(c).copied()) {
            Some(cha) => cha * cuc_bo,
            None => cuc_bo,
        };
        ra.push(m);
    }
}

/// Lưới ở tư thế `tt`: cộng nút gạt, gắn da, tính lại pháp tuyến. `ra` được dùng lại giữa các khung hình.
pub fn gan_da(nv: &NhanVat, tt: &TuThe, ra: &mut LuoiRa) {
    BO_DEM.with(|b| match b.try_borrow_mut() {
        Ok(mut b) => gan_da_voi(nv, tt, &mut b, ra),
        Err(_) => gan_da_voi(nv, tt, &mut BoDem::default(), ra),
    });
}

/// Như `gan_da` nhưng người gọi tự giữ bộ đệm.
pub fn gan_da_voi(nv: &NhanVat, tt: &TuThe, bd: &mut BoDem, ra: &mut LuoiRa) {
    cong_hinh(nv, tt, &mut ra.dinh);
    if let Some(da) = nv.da.as_ref().filter(|_| !nv.xuong.is_empty()) {
        ma_tran_da(nv, tt, bd);
        gan_xuong(da, &bd.ma, &mut ra.dinh);
    }
    phap_tuyen(&ra.dinh, &nv.tam, &mut ra.phap);
}

/// Bước 1: đỉnh = lưới gốc + Σ giá trị × delta (thưa). Nút gạt bằng 0 hoặc thiếu trong `tt` thì bỏ qua.
pub fn cong_hinh(nv: &NhanVat, tt: &TuThe, dinh: &mut Vec<Vec3>) {
    dinh.clear();
    dinh.extend_from_slice(&nv.dinh);
    for (h, &w) in nv.hinh.iter().zip(&tt.hinh) {
        if w == 0.0 {
            continue;
        }
        for (&i, &d) in h.chi_so.iter().zip(&h.delta) {
            if let Some(p) = dinh.get_mut(i as usize) {
                *p += d * w;
            }
        }
    }
}

/// Tính trước ma trận da = thế_giới × nghịch_gắn cho từng xương, cất dạng 3×4.
fn ma_tran_da(nv: &NhanVat, tt: &TuThe, bd: &mut BoDem) {
    the_gioi_vao(nv, tt, &mut bd.tg);
    bd.ma.clear();
    bd.ma.extend(bd.tg.iter().zip(&nv.xuong).map(|(tg, x)| {
        let m = *tg * x.nghich_gan;
        [Vec3A::from_vec4(m.x_axis), Vec3A::from_vec4(m.y_axis), Vec3A::from_vec4(m.z_axis), Vec3A::from_vec4(m.w_axis)]
    }));
}

/// Bước 2: trộn ma trận theo trọng số rồi nhân một lần cho mỗi đỉnh. Đỉnh không có xương nào giữ nguyên.
fn gan_xuong(da: &Da, ma: &[Ma34], dinh: &mut [Vec3]) {
    let n = dinh.len().min(da.con_tro.len().saturating_sub(1));
    for (p, c) in dinh[..n].iter_mut().zip(da.con_tro.windows(2)) {
        let (a, b) = (c[0] as usize, c[1] as usize);
        if a >= b {
            continue;
        }
        let (Some(xs), Some(ws)) = (da.xuong.get(a..b), da.trong_so.get(a..b)) else { continue };
        let mut m = [Vec3A::ZERO; 4];
        for (&x, &w) in xs.iter().zip(ws) {
            let Some(k) = ma.get(x as usize) else { continue };
            m[0] += k[0] * w;
            m[1] += k[1] * w;
            m[2] += k[2] * w;
            m[3] += k[3] * w;
        }
        *p = Vec3::from(m[0] * p.x + m[1] * p.y + m[2] * p.z + m[3]);
    }
}

/// Bước 3: pháp tuyến mượt theo đỉnh = tổng pháp tuyến mặt (độ dài tích chéo = 2 × diện tích) rồi chuẩn hoá.
/// Đỉnh suy biến (không mặt nào, hoặc tổng bằng 0) nhận Vec3::Y.
pub fn phap_tuyen(dinh: &[Vec3], tam: &[[u32; 3]], phap: &mut Vec<Vec3>) {
    phap.clear();
    phap.resize(dinh.len(), Vec3::ZERO);
    let n = dinh.len();
    for t in tam {
        let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
        if a >= n || b >= n || c >= n {
            continue;
        }
        let pa = Vec3A::from(dinh[a]);
        let m = Vec3::from((Vec3A::from(dinh[b]) - pa).cross(Vec3A::from(dinh[c]) - pa));
        phap[a] += m;
        phap[b] += m;
        phap[c] += m;
    }
    for p in phap.iter_mut() {
        *p = p.try_normalize().unwrap_or(Vec3::Y);
    }
}
