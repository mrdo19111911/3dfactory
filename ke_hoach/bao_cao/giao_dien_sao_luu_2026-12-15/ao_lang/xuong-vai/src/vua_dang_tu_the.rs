//! ĐƯA ÁO VỀ TƯ THẾ THÂN trước khi vừa dáng (VAI-2.3): tệp đồ có tư thế nghỉ khác thân A (tay chữ T ↔ chữ A, đùi
//! dạng khác) → co/nở theo pháp tuyến kéo tay áo vào nhầm thân. Kho không giữ khung xương của áo (bộ đọc GLB đặt
//! lưới da ở tư thế bind, không trả xương) nên không đặt lại tư thế bằng LBS của áo được; thay bằng ước lượng
//! biến đổi CỨNG TỪNG PHẦN theo khung xương THÂN:
//! 1. Mỗi tam giác thân mang xương trội (tổng trọng số da 3 đỉnh). Mỗi đỉnh áo nhận xương của tam giác thân gần
//!    nhất (`ThanBam`, đã hàn).
//! 2. Duyệt xương CHA TRƯỚC CON (thứ tự `BoKhung`). Xương có ≥ `SO_DINH_MIN` đỉnh áo: ICP xoay quanh KHỚP (đầu xương
//!    thân) — cặp (đỉnh áo hiện tại, điểm gần nhất trên tam giác thân CỦA CHÍNH xương đó), Kabsch tâm cố định (phân
//!    cực lặp f64), `VONG_ICP` vòng; góc kẹp ≤ `GOC_MAX`. Phép xoay áp cho mọi đỉnh thuộc cây con của xương (con đi
//!    theo cha).
//! 3. Lượng dời làm trơn có neo trên lưới áo (bán kính `BAN_KINH_TRON`) → không gãy ở ranh giới hai xương.
//! 4. Chấp nhận chỉ khi trung vị |kc| tới thân giảm; không thì giữ nguyên (không bao giờ làm tệ hơn).
//! Thứ tự cố định, không HashMap, không ngẫu nhiên → lặp lại bit.

use crate::bam_mat_than::ThanBam;
use crate::kieu::{ThanMac, TruongKc, Vec3};
use crate::vua_dang_tron::{canh_trung_binh, tham_so_tron, tron_vec, KeDinh};
use xuong_kieu::kieu::{DMat3, DQuat};
use xuong_va_cham::kc_luoi::diem_gan_tam_giac;

/// Số đỉnh áo tối thiểu để một xương có phép xoay riêng.
pub const SO_DINH_MIN: usize = 30;
pub const VONG_ICP: usize = 4;
/// Góc xoay tối đa mỗi xương (độ).
pub const GOC_MAX: f32 = 100.0;
/// Bán kính tìm điểm gần nhất trên phần thân của xương (m).
pub const BAN_KINH_TIM: f32 = 0.6;
pub const BAN_KINH_TRON: f32 = 0.03;

/// Thân chuẩn bị cho bước đặt tư thế: xương trội mỗi tam giác (thân đã hàn), khớp + cha mỗi xương.
pub struct ThanXuong {
    pub tam_xuong: Vec<u32>,
    pub khop: Vec<Vec3>,
    pub cha: Vec<Option<usize>>,
}

impl ThanXuong {
    /// `anh_xa` = ánh xạ đỉnh thân gốc → đỉnh đã hàn (`han_dinh`), `tb` dựng từ lưới đã hàn.
    pub fn moi(than: &ThanMac, tb: &ThanBam, anh_xa: &[u32]) -> ThanXuong {
        let so_xuong = than.khung.xuong.len();
        // Đỉnh hàn → một đỉnh gốc đại diện (chỉ số gốc nhỏ nhất).
        let mut dai = vec![u32::MAX; tb.dinh.len()];
        for (i, &k) in anh_xa.iter().enumerate() {
            if (k as usize) < dai.len() && dai[k as usize] == u32::MAX {
                dai[k as usize] = i as u32;
            }
        }
        let mut tong = vec![0.0f32; so_xuong];
        let tam_xuong = tb
            .tam
            .iter()
            .map(|t| {
                tong.fill(0.0);
                for &v in t {
                    let g = dai[v as usize];
                    if g == u32::MAX || g as usize >= than.da.so_dinh() {
                        continue;
                    }
                    let (xs, ws) = than.da.hang(g as usize);
                    xs.iter().zip(ws).filter(|e| (*e.0 as usize) < so_xuong).for_each(|(&x, &w)| tong[x as usize] += w);
                }
                (0..so_xuong).fold(0usize, |b, x| if tong[x] > tong[b] { x } else { b }) as u32
            })
            .collect();
        let khop = than.khung.xuong.iter().map(|x| x.nghi.w_axis.truncate()).collect();
        let cha = than.khung.xuong.iter().map(|x| x.cha).collect();
        ThanXuong { tam_xuong, khop, cha }
    }

    fn la_con(&self, mut x: usize, b: usize) -> bool {
        loop {
            if x == b {
                return true;
            }
            match self.cha[x] {
                Some(c) => x = c,
                None => return false,
            }
        }
    }
}

/// Phép xoay trong phân cực của `h` (lặp Higham, f64); None khi suy biến / phản xạ.
fn xoay_phan_cuc(h: DMat3) -> Option<DMat3> {
    if !(h.determinant() > 1e-18) {
        return None;
    }
    let mut x = h;
    for _ in 0..30 {
        let inv_t = x.inverse().transpose();
        let moi = (x + inv_t) * 0.5;
        let lech = (moi - x).to_cols_array().iter().map(|v| v.abs()).fold(0.0f64, f64::max);
        x = moi;
        if lech < 1e-12 {
            break;
        }
    }
    x.to_cols_array().iter().all(|v| v.is_finite()).then_some(x)
}

/// Kabsch tâm cố định `j`: xoay R tối thiểu Σ|R(p−j) − (q−j)|²; góc kẹp ≤ `GOC_MAX`.
fn kabsch(cap: &[(Vec3, Vec3)], j: Vec3) -> Option<DQuat> {
    let mut h = DMat3::ZERO;
    for &(p, q) in cap {
        let (a, b) = ((p - j).as_dvec3(), (q - j).as_dvec3());
        h += DMat3::from_cols(b * a.x, b * a.y, b * a.z);
    }
    let r = xoay_phan_cuc(h)?;
    let q = DQuat::from_mat3(&r).normalize();
    if goc(q).to_degrees() as f32 <= GOC_MAX { Some(q) } else { None }
}

/// Góc xoay (rad, 0..π) của quaternion đơn vị.
fn goc(q: DQuat) -> f64 {
    2.0 * q.w.abs().min(1.0).acos()
}

/// Đặt tư thế áo theo khung thân (luật ở đầu tệp). Trả số xương đã xoay (0 = giữ nguyên).
/// `theo_dao`: mọi đỉnh của một ĐẢO liên thông (theo `ke`) nhận chung một xương = xương GẦN GỐC nhất trong số xương có
/// ≥ `SO_DINH_MIN` đỉnh của đảo (không có thì xương nhiều đỉnh nhất) → đảo xoay cứng theo một khớp (băng tay theo
/// tay, cổ áo theo thân), không bị xé ở ranh giới hai xương.
pub fn dat_tu_the(dinh: &mut [Vec3], ke: &KeDinh, tb: &ThanBam, tx: &ThanXuong, kc: &dyn TruongKc, theo_dao: bool) -> u32 {
    let n = dinh.len();
    let mut xuong: Vec<Option<usize>> = dinh
        .iter()
        .map(|&p| if p.is_finite() { tb.gan_nhat_loc(p, BAN_KINH_TIM, |_| true).map(|x| tx.tam_xuong[x.1 as usize] as usize) } else { None })
        .collect();
    if theo_dao {
        gan_theo_dao(&mut xuong, ke, tx);
    }
    let mut dem = vec![0usize; tx.khop.len()];
    xuong.iter().flatten().for_each(|&b| dem[b] += 1);
    let mut x = dinh.to_vec();
    let mut so_xoay = 0;
    for b in 0..tx.khop.len() {
        if dem[b] < SO_DINH_MIN {
            continue;
        }
        let j = tx.khop[b];
        let mut xoay = false;
        for _ in 0..VONG_ICP {
            let cap: Vec<(Vec3, Vec3)> = (0..n)
                .filter(|&i| xuong[i] == Some(b))
                .filter_map(|i| tb.gan_nhat_loc(x[i], BAN_KINH_TIM, |t| tx.tam_xuong[t as usize] as usize == b).map(|(_, t)| {
                    let [a, bb, c] = tb.tam[t as usize].map(|v| tb.dinh[v as usize]);
                    (x[i], diem_gan_tam_giac(x[i], a, bb, c).0)
                }))
                .collect();
            if cap.len() < SO_DINH_MIN {
                break;
            }
            let Some(q) = kabsch(&cap, j) else { break };
            if goc(q) < 1e-4 {
                break;
            }
            let r = q.as_quat();
            for i in 0..n {
                if xuong[i].is_some_and(|c| tx.la_con(c, b)) {
                    x[i] = j + r * (x[i] - j);
                }
            }
            xoay = true;
        }
        so_xoay += xoay as u32;
    }
    if so_xoay == 0 {
        return 0;
    }
    let u0: Vec<Vec3> = (0..n).map(|i| x[i] - dinh[i]).collect();
    let bac = if n == 0 { 0.0 } else { ke.ke.len() as f32 / n as f32 };
    let (alpha, buoc) = tham_so_tron(canh_trung_binh(dinh, ke), BAN_KINH_TRON, bac, 64);
    let u = tron_vec(&u0, &vec![1.0; n], ke, alpha, buoc);
    let moi: Vec<Vec3> = (0..n).map(|i| if u[i].is_finite() { dinh[i] + u[i] } else { dinh[i] }).collect();
    if trung_vi_abs(&moi, kc) < trung_vi_abs(dinh, kc) {
        dinh.copy_from_slice(&moi);
        so_xoay
    } else {
        0
    }
}

/// Gán xương theo đảo liên thông (BFS trên `ke`), luật ở `dat_tu_the`.
fn gan_theo_dao(xuong: &mut [Option<usize>], ke: &KeDinh, tx: &ThanXuong) {
    let n = xuong.len();
    let mut da = vec![false; n];
    let mut dem = vec![0usize; tx.khop.len()];
    for s in 0..n {
        if da[s] {
            continue;
        }
        let (mut dao, mut i) = (vec![s], 0);
        da[s] = true;
        while i < dao.len() {
            let v = dao[i];
            for &w in &ke.ke[ke.dau[v] as usize..ke.dau[v + 1] as usize] {
                if !std::mem::replace(&mut da[w as usize], true) {
                    dao.push(w as usize);
                }
            }
            i += 1;
        }
        dem.fill(0);
        dao.iter().filter_map(|&v| xuong[v]).for_each(|b| dem[b] += 1);
        let sau = |b: usize| {
            let (mut d, mut x) = (0usize, b);
            while let Some(c) = tx.cha[x] {
                (d, x) = (d + 1, c);
            }
            d
        };
        let chon = (0..dem.len()).filter(|&b| dem[b] >= SO_DINH_MIN).min_by_key(|&b| (sau(b), usize::MAX - dem[b]))
            .or_else(|| (0..dem.len()).filter(|&b| dem[b] > 0).max_by_key(|&b| dem[b]));
        if let Some(b) = chon {
            for &v in &dao {
                if xuong[v].is_some() {
                    xuong[v] = Some(b);
                }
            }
        }
    }
}

fn trung_vi_abs(dinh: &[Vec3], kc: &dyn TruongKc) -> f32 {
    let mut v: Vec<f32> = dinh.iter().filter(|p| p.is_finite()).map(|&p| kc.kc(p).0.abs()).filter(|d| d.is_finite()).collect();
    if v.is_empty() {
        return f32::INFINITY;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2]
}
