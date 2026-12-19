//! Thu collider cổ/vai/ngực theo TƯ THẾ XẤU NHẤT của gốc chuỗi — phần của TOC-3.6.
//!
//! Gốc chuỗi (và đốt đầu, gần như gắn cứng với Head) đi theo đầu; collider trên xương khác (cổ, vai, ngực)
//! đi theo xương của nó. Khi cúi + quay đầu, collider cổ/vai có thể NUỐT gốc chuỗi vùng gáy → ca "bất khả"
//! mỗi khung. Lúc dựng, quét các tư thế thử (vd bộ 6 tư thế DA-3.13): đưa điểm gốc theo Head vào tư thế,
//! rồi `nhuong_goc` co các hình nuốt nó. Hình trên Head không bị ảnh hưởng (cùng cứng với gốc, đã nhường
//! lúc nghỉ). Thêm: khớp gần gốc (tầm `TAM_CUNG` dọc chuỗi, coi như cứng với Head) có r_cham lớn (lọn tóc dày,
//! đốt ngắn) vẫn "bất khả" khi collider cổ/ngực áp sát dù không nuốt điểm khớp → `cat_r_tu_the` cắt r_cham
//! sao cho mặt cầu l0 quanh đầu khớp còn với ra ngoài hình phồng r_cham. Tất định: thứ tự tư thế rồi hình.

use crate::kieu::{BoKhung, KetQuaToc, Mat4, TenVrm, TuThe, Vec3};
use crate::va_cham_toc::nhuong_goc;
use xuong_kieu::kieu::the_gioi;
use xuong_va_cham::kieu::VaChamTheGioi;
use xuong_va_cham::the_gioi::{kc_hinh, ra_the_gioi};

/// Tầm dọc chuỗi (m, Σ độ dài đốt trước khớp) trong đó khớp coi như gắn cứng với Head.
pub const TAM_CUNG: f32 = 0.03;

/// Điểm gắn cứng với Head cần nhường: đầu xương gốc + giữa đốt đầu của mọi chuỗi (lúc nghỉ, thế giới).
pub fn diem_goc(kq: &KetQuaToc, so_xuong_than: usize) -> Vec<Vec3> {
    let mut ds = Vec::new();
    for c in &kq.chuoi {
        let Some(k) = c.khop.first() else { continue };
        let Some(x) = kq.xuong_moi.get(k.xuong.wrapping_sub(so_xuong_than)) else { continue };
        let dau = x.nghi.w_axis.truncate();
        ds.push(dau);
        ds.push(dau + x.nghi.y_axis.truncate() * (0.5 * x.dai));
    }
    ds
}

/// Với mỗi tư thế thân `tu_the` (TRS cục bộ của `khung_than`), co các collider của `kq` sao cho mọi điểm
/// `diem_goc` (đi theo Head) cách mặt hình ≥ `ho`, rồi `cat_r_tu_the`. Trả tổng số lần co + số khớp bị cắt.
pub fn nhuong_tu_the(kq: &mut KetQuaToc, khung_than: &BoKhung, tu_the: &[TuThe], ho: f32) -> u32 {
    let Some(h) = khung_than.vrm_xuong(TenVrm::Head) else { return 0 };
    let n0 = khung_than.so_xuong();
    let goc = diem_goc(kq, n0);
    let ve_dau = khung_than.xuong[h].nghi.inverse();
    let mut mt: Vec<Mat4> = Vec::new();
    let mut so = 0;
    for tt in tu_the.iter().filter(|t| t.cuc_bo.len() >= n0) {
        the_gioi(khung_than, tt, &mut mt);
        let m = mt[h] * ve_dau;
        let p: Vec<Vec3> = goc.iter().map(|&g| m.transform_point3(g)).collect();
        so += nhuong_goc(&mut kq.va_cham, &mt, &p, ho);
        so += cat_r_tu_the(kq, &ra_the_gioi(&kq.va_cham, &mt), m, n0, ho);
    }
    so
}

/// Khớp trong tầm `TAM_CUNG` của gốc, đầu khớp đưa theo Head bằng `m`: r_cham ≤ max(0, kc(đầu, hình) + l0 −
/// `ho`) với mọi hình trong nhóm va chạm của chuỗi (`vc` ở thế giới, cùng tư thế) → luôn còn chỗ cho đuôi
/// khớp (không "bất khả"). Trả số khớp bị cắt.
pub fn cat_r_tu_the(kq: &mut KetQuaToc, vc: &VaChamTheGioi, m: Mat4, n0: usize, ho: f32) -> u32 {
    let mut so = 0;
    for c in &mut kq.chuoi {
        let mut tam = 0.0f32;
        for k in &mut c.khop {
            let Some(x) = kq.xuong_moi.get(k.xuong.wrapping_sub(n0)) else { break };
            if tam > TAM_CUNG {
                break;
            }
            let p = m.transform_point3(x.nghi.w_axis.truncate());
            for &g in &c.nhom_va_cham {
                for &hi in vc.nhom.get(g as usize).map_or(&[][..], |v| &v[..]) {
                    let tran = (kc_hinh(p, &vc.hinh[hi as usize]).0 + x.dai - ho).max(0.0);
                    if k.r_cham > tran {
                        k.r_cham = tran;
                        so += 1;
                    }
                }
            }
            tam += x.dai;
        }
    }
    so
}
