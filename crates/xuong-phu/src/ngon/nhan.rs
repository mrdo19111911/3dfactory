//! Nhận diện khớp ngón theo CẤU TRÚC cây xương (không tên xương, không tên VRM): một xương "bàn" có ≥ `SO_NGON_MIN`
//! con chính mà mỗi con mở đầu một chuỗi THẲNG tới lá (mỗi đốt đúng một con chính) dài ≥ `SO_DOT_MIN` đốt, và mọi đốt
//! ngắn hơn `TI_LE_DAI` × xương cha của "bàn" (cẳng tay). Mỗi đốt cho một khớp bản lề (cha, đốt).
//! Loại trừ tự nhiên: hông (chỉ 2 chuỗi chân thẳng), đầu (mắt/hàm 1 đốt), vai (chuỗi không tới lá thẳng).

use xuong_kieu::kieu::{BoKhung, LopXuong};

use crate::kieu::LuatPhu;

/// Số chuỗi ngón tối thiểu để một xương được coi là bàn tay.
pub const SO_NGON_MIN: usize = 3;
/// Số đốt tối thiểu của một chuỗi ngón.
pub const SO_DOT_MIN: usize = 2;
/// Đốt ngón dài không quá phần này của xương cha của bàn (nếu bàn có cha).
pub const TI_LE_DAI: f32 = 0.5;

fn con_chinh(kh: &BoKhung, i: usize) -> Vec<usize> {
    kh.con(i).filter(|&j| kh.xuong[j].lop == LopXuong::Chinh).collect()
}

/// Chuỗi thẳng từ `c` tới lá (mỗi xương đúng một con chính); rẽ nhánh → None.
fn chuoi_thang(kh: &BoKhung, c: usize) -> Option<Vec<usize>> {
    let mut ra = vec![c];
    loop {
        match con_chinh(kh, *ra.last()?).as_slice() {
            [] => return Some(ra),
            [j] => ra.push(*j),
            _ => return None,
        }
    }
}

/// Các chuỗi ngón (chỉ số xương, gốc → ngọn) của bàn `b`; không phải bàn → rỗng.
pub fn chuoi_ngon(kh: &BoKhung, b: usize) -> Vec<Vec<usize>> {
    let tran = kh.xuong[b].cha.map_or(f32::INFINITY, |c| TI_LE_DAI * kh.xuong[c].dai);
    let ds: Vec<Vec<usize>> = con_chinh(kh, b).into_iter().filter_map(|c| chuoi_thang(kh, c))
        .filter(|ch| ch.len() >= SO_DOT_MIN && ch.iter().all(|&j| kh.xuong[j].dai < tran)).collect();
    if ds.len() >= SO_NGON_MIN { ds } else { Vec::new() }
}

/// Luật "ngon" cho mọi khớp đốt ngón của khung: theo thứ tự xương bàn, rồi chuỗi, gốc → ngọn.
pub fn khop_ngon(kh: &BoKhung) -> Vec<LuatPhu> {
    khop_ngon_voi(kh, true)
}

/// Như `khop_ngon`; `goc` = false bỏ khớp gốc (bàn → đốt 1), chỉ giữ khớp giữa hai đốt.
pub fn khop_ngon_voi(kh: &BoKhung, goc: bool) -> Vec<LuatPhu> {
    let mut ra = Vec::new();
    for b in (0..kh.so_xuong()).filter(|&b| kh.xuong[b].lop == LopXuong::Chinh) {
        for ch in chuoi_ngon(kh, b) {
            let mut tren = b;
            for d in ch {
                if goc || tren != b {
                    ra.push(LuatPhu { loai: "ngon".into(), tren: kh.xuong[tren].ten.clone(),
                                      duoi: Some(kh.xuong[d].ten.clone()) });
                }
                tren = d;
            }
        }
    }
    ra
}
