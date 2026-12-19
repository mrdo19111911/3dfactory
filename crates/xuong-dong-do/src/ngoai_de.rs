//! Thước (b) của cổng DONG-8.1: trọng tâm (de Leva, `trong_tam`) chiếu xuống sàn (x, z) so với BAO LỒI các điểm tì
//! ĐANG CHẠM của hai chân. Tách khỏi `than_trong_tam.rs` cho đủ cỡ file.
//!
//! ĐỊNH NGHĨA "ĐANG CHẠM" (cùng định nghĩa với thước trượt `truot.rs`): điểm tì (bên, gót/đế/đầu ngón) ở khung f
//! chỉ tính khi (1) clip KHAI chạm: có `KhoangCham` trong `ra.cham` phủ khung f (cùng luật vắt mối lặp như `truot.rs`
//! `khung_cua`), VÀ (2) cao độ ≤ dung sai chìm của `nguong_thu_tuc().chim_mm` (0,5 mm, `nguong.rs`; điểm đã khai chạm
//! mà nhấc quá dung sai thì không đỡ thật). Điểm không chắc đang tì thì KHÔNG vào đế (khắt khe hơn). Không còn ngưỡng 10 mm.
//! Clip không khai chạm nào (ví dụ `tho`) → chỉ dùng điều kiện (2), để vẫn chấm được; nên để bộ sinh khai chạm.
//!
//! Hai số: `vuot_max_mm` = ra ngoài BAO LỒI 2D (x, z) (đúng mọi hướng thân; chấm `quay_nguoi`, in cho nhóm khác);
//! `vuot_z_max_mm` = chỉ trục z thế giới (chấm dung_nghi/tho/ngoi).
//! HẠN CHẾ ĐÃ BIẾT: thước z không thấy lệch theo bề NGANG (x) — đúng quyết định của điều phối cho dung_nghi/tho/ngoi;
//! sai nữa khi thân đã quay (dùng số 2D).
//! BỀ NGANG ĐẾ: gót/đế/đầu ngón mỗi chân cùng nằm trên một đường (Foot→Toes) ⇒ đế = đoạn thẳng, bề ngang 0 (khắt khe
//! nhất); khung thật không có dữ liệu bề ngang bàn chân nên không bịa.
//! NaN/vô hạn: toạ độ điểm đã khai chạm hoặc trọng tâm không hữu hạn → kết quả NaN (cả hai thước) để cổng không PASS.

use crate::chim::{diem_ti, DiemTi};
use crate::kieu::{theo_ben, Ben, BoKhung, DongTacRa, KhoangCham, TenVrm, M4, V3};
use crate::nguong::nguong_thu_tuc;
use crate::than_trong_tam::{ngoai_bao_loi, NgoaiDe};
use crate::trong_tam::trong_tam_the_gioi;

/// Khung f (0 ≤ f < so_khung) có nằm trong khoảng chạm `c` không (luật như `truot::khung_cua`).
fn phu(c: &KhoangCham, f: usize, so_khung: usize, lap: bool) -> bool {
    if so_khung == 0 || c.tu >= so_khung {
        return false;
    }
    let den = c.den.min(so_khung - 1);
    if c.tu <= den {
        f >= c.tu && f <= den
    } else {
        lap && (f >= c.tu || f <= den)
    }
}

/// Các điểm tì của hai chân, kèm bên (để tra khoảng chạm).
fn diem_tuc(k: &BoKhung) -> Vec<(Ben, DiemTi)> {
    [Ben::Trai, Ben::Phai].into_iter().flat_map(|b| diem_ti(k, b).into_iter().map(move |d| (b, d))).collect()
}

/// Đế bàn chân thật (TUỲ CHỌN): 4 điểm mỗi chân (gót trong/ngoài, mũi trong/ngoài), hệ CỤC BỘ xương Foot ở tư thế nghỉ, mét.
/// Chỉ MỞ RỘNG đế của chân ĐÃ được tính là chạm (luật chạm không đổi, không so độ cao 4 điểm này với ngưỡng chạm):
/// chiếu 4 điểm xuống sàn (x, z) rồi mới dựng bao lồi. Không phụ thuộc `xuong-nguon` (người gọi tự đổi kiểu).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeChan {
    pub trai: [[f64; 3]; 4],
    pub phai: [[f64; 3]; 4],
}

/// Thước (b) trên FK đã tính `tg`. `bo_qua`: các đoạn khung không chấm (tì ghế). Xem doc đầu file.
pub fn trong_tam_ngoai_de(k: &BoKhung, ra: &DongTacRa, tg: &[Vec<M4>], bo_qua: &[(usize, usize)]) -> NgoaiDe {
    trong_tam_ngoai_de_co_de(k, ra, tg, bo_qua, None)
}

/// Như `trong_tam_ngoai_de`, thêm đế thật `de` (None = hành vi cũ, trùng bit).
pub fn trong_tam_ngoai_de_co_de(k: &BoKhung, ra: &DongTacRa, tg: &[Vec<M4>], bo_qua: &[(usize, usize)], de: Option<&DeChan>) -> NgoaiDe {
    let cd = &ra.cd;
    let ds = diem_tuc(k);
    let dung_sai_mm = nguong_thu_tuc().chim_mm.abs();
    // Clip KHÔNG khai chạm nào (vd. `tho`, sinh không có khoảng chạm): dùng cao độ ≤ dung sai làm căn cứ duy nhất, để thước
    // vẫn chấm (không biến cả clip thành "bay" = không chấm).
    let khai = !ra.cham.is_empty();
    let mut r = NgoaiDe::default();
    let mut nan = false;
    for f in 0..cd.so_khung {
        if bo_qua.iter().any(|&(a, b)| f >= a && f <= b) {
            r.so_khung_bo_qua += 1;
            continue;
        }
        let tt = trong_tam_the_gioi(k, &tg[f]);
        nan |= !(tt.x.is_finite() && tt.z.is_finite());
        let mut cham: Vec<[f64; 2]> = Vec::new();
        let mut ben_cham = [false; 2];
        for (ben, d) in &ds {
            if khai && !ra.cham.iter().any(|c| c.ben == *ben && c.diem == d.ten && phu(c, f, cd.so_khung, cd.lap)) {
                continue;
            }
            let p = tg[f][d.xuong].transform_point3(d.cuc_bo);
            if !p.is_finite() {
                nan = true;
            } else if p.y * 1000.0 <= dung_sai_mm {
                cham.push([p.x, p.z]);
                ben_cham[(*ben == Ben::Phai) as usize] = true;
            }
        }
        if let Some(de) = de {
            for (i, ben) in [Ben::Trai, Ben::Phai].into_iter().enumerate() {
                let foot = k.vrm_xuong(theo_ben(ben, TenVrm::LeftFoot));
                if let (true, Some(fi)) = (ben_cham[i], foot) {
                    for q in if i == 0 { &de.trai } else { &de.phai } {
                        let p = tg[f][fi].transform_point3(V3::new(q[0], q[1], q[2]));
                        if p.is_finite() {
                            cham.push([p.x, p.z]);
                        } else {
                            nan = true;
                        }
                    }
                }
            }
        }
        if cham.is_empty() {
            r.so_khung_bay += 1;
            continue;
        }
        if nan {
            continue; // clip hỏng: kết luận NaN ở cuối, khỏi đo tiếp khung hỏng
        }
        let v = ngoai_bao_loi(&cham, [tt.x, tt.z]) * 1000.0;
        r.so_khung_xet += 1;
        let (zs, zt) = cham.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p[1]), a.1.max(p[1])));
        let vz = ((zs - tt.z).max(tt.z - zt).max(0.0)) * 1000.0;
        if vz > 0.0 {
            r.so_khung_ngoai_z += 1;
            r.vuot_z_max_mm = r.vuot_z_max_mm.max(vz);
        }
        if v > 0.0 {
            r.so_khung_ngoai += 1;
            if v > r.vuot_max_mm {
                r.vuot_max_mm = v;
                r.khung_vuot = f;
            }
        }
    }
    if nan {
        r.vuot_z_max_mm = f64::NAN; // clip hỏng: không PASS (cả hai thước)
        r.vuot_max_mm = f64::NAN;
    }
    r
}
