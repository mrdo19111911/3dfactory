//! Hậu xử lý sau nhập: dò khoảng chạm + bám sàn (`xuong_dong_ik::bam_san`) + kẹp giới hạn khớp.
//!
//! Thứ tự: (1) kẹp mọi xương theo `bang` (mocap/gán có thể vượt); (2) `bam_san` tự dò khoảng chạm, khoá điểm tì,
//! chống chìm bằng IK chân; (3) IK chân giữ hướng thế giới của bàn chân nên cổ chân có thể lại vượt giới hạn:
//! lặp ≤ `VONG` lần "kẹp → bám sàn" (kẹp xoay bàn quanh cổ chân, bám sàn dời cả bàn về điểm tì; gót, đầu ngón dò
//! lại vì bàn phải lăn quanh đế — `ghep_cham`) tới khi vượt ≤ `DUNG`; (4) kẹp cuối bảo đảm 0 khung vượt (phần dư nhỏ có thể làm điểm tì nhích nhẹ).

use crate::kieu::{
    bam_san, do_khoang_cham, kep_chuyen_dong, kiem_chuyen_dong, BoKhung, ChuyenDong, GioiHanKhop, KhoangCham, DIEM_DE,
};

/// Số vòng (kẹp → bám sàn) tối đa trước lần kẹp cuối.
pub const VONG: usize = 12;
/// Vượt dưới mức này (độ) thì thôi lặp; lần kẹp cuối lo phần còn lại (nhỏ ⇒ điểm tì gần như không nhích).
pub const DUNG: f64 = 0.01;

/// Khoảng chạm cho vòng lặp: đế (dưới khớp ngón — điểm xoay của bàn chân) giữ theo lần dò đầu; gót và đầu ngón
/// lấy theo lần dò mới — kẹp cổ chân (gập mu quá giới hạn) thì bàn chân phải lăn quanh đế: gót nhấc, đầu ngón
/// chúc; khoá cả ba điểm của một bàn cứng đang lăn thì trung bình độ dời làm đế trượt (đo: 3,2 mm).
fn ghep_cham(dau: &[KhoangCham], moi: &[KhoangCham]) -> Vec<KhoangCham> {
    let mut ra: Vec<KhoangCham> = dau.iter().filter(|c| c.diem == DIEM_DE).cloned().collect();
    ra.extend(moi.iter().filter(|c| c.diem != DIEM_DE).cloned());
    ra
}

/// Sửa `cd` tại chỗ; trả khoảng chạm đã dùng. `bang` rỗng → chỉ bám sàn.
pub fn sau_nhap(k: &BoKhung, cd: &mut ChuyenDong, bang: &[GioiHanKhop]) -> Vec<KhoangCham> {
    kep_chuyen_dong(k, cd, bang);
    let dau = bam_san(k, cd, None);
    let mut cham = dau.clone();
    for _ in 0..VONG {
        if kiem_chuyen_dong(k, cd, bang).iter().all(|v| v.do_vuot <= DUNG) {
            break;
        }
        kep_chuyen_dong(k, cd, bang);
        cham = ghep_cham(&dau, &do_khoang_cham(k, cd));
        bam_san(k, cd, Some(&cham));
    }
    kep_chuyen_dong(k, cd, bang);
    cham
}
