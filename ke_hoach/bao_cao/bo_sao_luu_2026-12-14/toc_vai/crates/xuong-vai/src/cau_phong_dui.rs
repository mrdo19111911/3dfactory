//! Cầu "phồng" dọc đùi cho lò xo váy (VAI-3.4 vòng 3). Thêm vào nhóm collider chân, mỗi đùi (viên nang của
//! LeftUpperLeg/RightUpperLeg) `SO_CAU` cầu đặt dọc trục xương ở t = k/`SO_CAU` (k = 1..), bán kính
//! = min(r đùi + `PHONG_MAX`, khoảng hở LÚC NGHỈ từ tâm cầu tới đoạn chuỗi (mẫu `mau_doan`) − r_chạm khớp − hở).
//!
//! Vì sao: đo trên thân giả, squat 100° — chuỗi nằm trên đùi ở thế cân bằng không bền, trượt NGANG khỏi đỉnh
//! đùi; chuỗi kề trượt vào khe giữa hai chân; da nội suy 50/50 giữa hai chuỗi tách nhau cắt gốc đùi 19 mm.
//! Phồng đều 5 cm (cũ) gỡ được trên thân giả nhưng chạm váy lúc nghỉ ở gốc đùi (váy thật lệch 145–320 mm).
//! Cầu ở đây chặn theo khoảng hở lúc nghỉ → không cầu nào chạm chuỗi lúc nghỉ (váy nghỉ giữ dáng); chỉ phồng
//! được ở thân đùi, nơi váy loe xa đùi; khi đùi gập lên, các cầu này nâng cả mảng váy cách xa đùi thật.
//!
//! TRẠNG THÁI: CHƯA nối vào `vay_lo_xo` (thử nghiệm, 2026-12-12). Đo thân giả, vượt thân neo max (mm) 12/16
//! chuỗi squat/ngồi: gốc 19,0/18,8 · 45,7/33,5; + cầu 18,0/29,9 · 0/28,8; + cầu, bỏ kéo chuỗi về đùi
//! 13,3/11,1 · 0/20,3. Chưa đạt 5 mm vì vùng hỏng ở GỐC đùi, nơi khoảng hở lúc nghỉ ≈ 0 nên cầu không phồng
//! được; thêm cầu cũng phá kiểm "4 viên nang chân" của test.

use crate::kieu::{ThanMac, Vec3};
use xuong_kieu::kieu::{BoVaCham, Cau, ChuoiLoXo, HinhVaCham, TenVrm};
use xuong_toc::ban_kinh_luoi::{doan_khop, mau_doan};

/// Phồng tối đa so với bán kính đùi (m).
pub const PHONG_MAX: f32 = 0.05;
/// Số cầu mỗi đùi.
pub const SO_CAU: usize = 4;
/// Bỏ cầu phồng dưới mức này (m): không đáng một collider.
const PHONG_TOI_THIEU: f32 = 0.002;

/// Thêm cầu phồng vào `bo` (nhóm 0, nếu có). `lx[i]` ứng với `diem[i]` (`diem_nghi`). Trả số cầu thêm.
pub fn them_cau_phong(bo: &mut BoVaCham, than: &ThanMac, lx: &[ChuoiLoXo], diem: &[(Vec3, Vec<Vec3>)], ho: f32) -> u32 {
    let dui: Vec<usize> = [TenVrm::LeftUpperLeg, TenVrm::RightUpperLeg].iter().filter_map(|&v| than.khung.vrm_xuong(v)).collect();
    let mut moi = Vec::new();
    for h in &bo.hinh {
        let HinhVaCham::VienNang(v) = h else { continue };
        if !dui.contains(&(v.xuong as usize)) {
            continue;
        }
        let nghi = than.khung.xuong[v.xuong as usize].nghi;
        for k in 1..=SO_CAU {
            let tam = v.a + (v.b - v.a) * (k as f32 / SO_CAU as f32);
            let c = nghi.transform_point3(tam);
            let r = ho_nghi(c, lx, diem, ho).min(v.r + PHONG_MAX);
            if r >= v.r + PHONG_TOI_THIEU {
                moi.push(HinhVaCham::Cau(Cau { xuong: v.xuong, tam, r }));
            }
        }
    }
    let so = moi.len() as u32;
    let dau = bo.hinh.len() as u32;
    bo.hinh.extend(moi);
    if let Some(n) = bo.nhom.first_mut() {
        n.1.extend(dau..dau + so);
    }
    so
}

/// Khoảng hở lúc nghỉ từ điểm `c` tới mọi cầu chạm của chuỗi (mẫu dọc đoạn khớp), trừ `ho`.
fn ho_nghi(c: Vec3, lx: &[ChuoiLoXo], diem: &[(Vec3, Vec<Vec3>)], ho: f32) -> f32 {
    let mut g = f32::INFINITY;
    for (ch, d) in lx.iter().zip(diem) {
        for (j, k) in ch.khop.iter().enumerate().take(d.1.len()) {
            let (a, b) = doan_khop(d, j);
            for p in mau_doan(a, b) {
                g = g.min(p.distance(c) - k.r_cham - ho);
            }
        }
    }
    g
}
