//! Vùng đo lồi/lõm LOẠI đỉnh của CHUỖI ANH EM KỀ (đợt 14, miền DA; luật chung, không tên xương/tư thế trong thuật toán).
//!
//! Vấn đề: ô gốc ngón nhẫn (f_ring.01) ở tư thế nắm tay đo lồi ~3,2 mm > 2 mm, nhưng đỉnh lồi nhất là đỉnh của NGÓN ÚT
//! (trọng số đốt 1 út 0,96) lọt vào vùng R_mỏm (20 mm) quanh gốc nhẫn: út quay cứng quanh tâm riêng của nó nên thước đo
//! "khoảng tới tâm nhẫn" thấy út lồi — đó là cận dưới của thước (không phải da gốc nhẫn phồng). Chẩn đoán:
//! `xuong-phu/SO_SANH_PHU.md` "Gốc 4 ngón khi nắm tay (đợt 14)", `tests/goc_ngon_cd*`.
//!
//! Luật (chỉ đổi TẬP ĐỈNH `VungDo::dinh_mom`, công thức lồi/lõm giữ nguyên): với xương `i` của ô có cha `p`, "chuỗi kề" =
//! cây con của mỗi con `c` của `p` khác `i` mà `c` là xương chuẩn người (có tên VRM — loại xương phụ/sửa treo ở `p`).
//! Đỉnh có ≥ `NGUONG_TROI` tổng trọng số trên các chuỗi kề (chuỗi kề là xương CHỦ của đỉnh) bị bỏ khỏi `dinh_mom`.
//! Đỉnh trộn ít (trọng số kề < ngưỡng; da gốc nhẫn thật, kể cả kẽ nhẫn–út 0,3–0,66 bàn) giữ lại. Không có đỉnh nào còn
//! lại thì giữ tập cũ (như `do_o::chuan_bi` đã làm với R).
//! Ngưỡng RIÊNG theo ô (cơ chế giữ): gốc nhẫn 0,5 (xương chủ). Da kẽ cái–trỏ trộn liên tục (bàn ~0,45–0,55 + cái
//! 0,2–0,55) — số liệu ở báo cáo trên.
//! Gốc trỏ đã thử (ngưỡng 0,1) rồi RÚT LẠI vì thành vùng mù (loại 43 % đỉnh, số đo kẽ không bắt gì): `ke_hoach/bao_cao/da_nen_v6e.md`.
//! Ô áp dụng khai ở bảng cổng (`nen_o::O_VUNG_KE`), mọi ô khác từng bit như cũ. `voi_thuoc_ke_cu(f)` tắt riêng luật này;
//! `tam_cha::voi_thuoc_cu` (thước cũ hoàn toàn) cũng tắt nó. Phân bố trọng số kề để chọn ngưỡng: `tests/vung_ke.rs`.

use super::do_o::VungDo;
use crate::kieu::VungKhop;
use xuong_kieu::kieu::*;

/// Trọng số kề tối thiểu (cộng f64) để coi đỉnh thuộc chuỗi kề. 0,5 = "xương chủ"; căn cứ số ở `tests/vung_ke.rs`
/// (đỉnh đầu ngón út ≥ 0,95; đỉnh trộn gốc nhẫn/kẽ nhẫn–út ≤ 0,66 bàn; vùng 0,2–0,5 bỏ trống rộng hay không in ở test).
pub const NGUONG_TROI: f64 = 0.5;

thread_local! {
    static TAT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Chạy `f` với luật vùng kề TẮT (thước cũ) trong luồng hiện tại.
pub fn voi_thuoc_ke_cu<R>(f: impl FnOnce() -> R) -> R {
    let cu = TAT.with(|c| c.replace(true));
    let ra = f();
    TAT.with(|c| c.set(cu));
    ra
}

/// Luật đang tắt (bọc `voi_thuoc_ke_cu` hoặc `tam_cha::voi_thuoc_cu`)?
pub fn dang_tat() -> bool {
    TAT.with(|c| c.get())
}

/// Mặt nạ xương thuộc các chuỗi kề của `i` (rỗng nếu `i` không có cha / không có anh em chuẩn người).
pub fn mat_na_ke(k: &BoKhung, i: usize) -> Vec<bool> {
    let mut m = vec![false; k.so_xuong()];
    let Some(p) = k.xuong.get(i).and_then(|x| x.cha) else { return m };
    let goc: Vec<bool> = (0..k.so_xuong()).map(|c| c != i && k.xuong[c].cha == Some(p) && k.vrm_cua(c).is_some()).collect();
    for j in 0..k.so_xuong() {
        m[j] = goc[j] || (j != i && k.xuong[j].cha.is_some_and(|c| m[c]));
    }
    m
}

/// Trọng số của đỉnh `v` trên mặt nạ `m` (cộng f64); đỉnh ngoài da → 0.
pub fn trong_so_ke(da: &Da, v: usize, m: &[bool]) -> f64 {
    if v >= da.so_dinh() {
        return 0.0;
    }
    let (xs, ws) = da.hang(v);
    xs.iter().zip(ws).filter(|(x, _)| m.get(**x as usize) == Some(&true)).map(|(_, w)| *w as f64).sum()
}

/// Bỏ khỏi `vd.dinh_mom` đỉnh có trọng số kề ≥ `nguong` (ngưỡng RIÊNG theo ô: `nen_o::nguong_ke`; xem đầu file).
/// Luật tắt / không da / loại hết → không đổi.
pub fn loc_voi(nv: &NhanVat, vd: &mut VungDo, nguong: f64) {
    let Some(da) = nv.da.as_ref().filter(|_| !dang_tat()) else { return };
    let m = mat_na_ke(&nv.khung, vd.vung.xuong);
    if !m.iter().any(|&b| b) {
        return;
    }
    let giu: Vec<u32> = vd.dinh_mom.iter().copied().filter(|&v| trong_so_ke(da, v as usize, &m) < nguong).collect();
    if !giu.is_empty() {
        vd.dinh_mom = giu;
    }
}

/// `loc_voi` với ngưỡng trội chung `NGUONG_TROI` (0,5; hai ô gốc nhẫn).
pub fn loc(nv: &NhanVat, vd: &mut VungDo) {
    loc_voi(nv, vd, NGUONG_TROI);
}

/// `do_o::chuan_bi` cho ô (tư thế `tu_the`, vùng `v`) + luật vung_ke nếu ô thuộc `nen_o::O_VUNG_KE`.
pub fn chuan_bi_ke(nv: &NhanVat, v: &VungKhop, tu_the: &str) -> VungDo {
    let mut vd = super::do_o::chuan_bi(nv, v);
    let vrm = nv.khung.vrm_cua(v.xuong).map(|t| t.ten()).unwrap_or("");
    if let Some(t) = crate::nen_o::nguong_ke(tu_the, vrm) {
        loc_voi(nv, &mut vd, t);
    }
    vd
}
