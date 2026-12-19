//! Cây cha–con xương mặt, suy từ TÊN rigify. Nguồn quy ước: metarig người chuẩn của rigify
//! (`rigify/metarigs/human.py`, bản kèm Blender 5.3 — đọc như văn bản, không chạy Blender). Metarig riêng của
//! Antonia (`CM/metarig.blend`) CHƯA đọc được: mọi luật dưới đây "suy, chờ xác nhận bằng metarig.blend".
//!
//! Hai quan hệ TÁCH RIÊNG (MAT-4.1 mở lại 2026-12-11, codex_tu_van.md A1):
//! - XƯƠNG NỐI (`cha_noi`, `noi_voi`): xương lấy đầu = đuôi xương nào (suy vị trí, `use_connect` của metarig):
//!   1. bảng `DAU_CHUOI` (xương đầu chuỗi nối với xương khác chuỗi, vd `lid.B.L` ← `lid.T.L.003`);
//!   2. chuỗi số: `X.00k` ← `X.00(k−1)`, `X.001` ← `X`;
//!   3. còn lại không nối: môi dưới, răng dưới, lưỡi → `jaw` (mục 2 của 04_mat.md), khác → `head`.
//! - CHA BIẾN ĐỔI (`cha_theo_ten`, trường `XuongMat::cha`): xương mang chuyển động. Bằng xương nối, trừ khi xương
//!   nối và xương con khác phía hàm (`theo_ham`): con theo hàm mà xương nối theo đầu → cha `jaw`; con theo đầu mà
//!   xương nối theo hàm → cha `head`. Nhóm theo hàm: `jaw`, `DUOI_HAM`, `NHOM_HAM` (cằm/hàm dưới/má dưới), xương nối
//!   thẳng vào `jaw`, và con chuỗi số của xương theo hàm (trừ con của `NHOM_HAM`). Vd `jaw.L.001` nối đuôi `jaw.L`
//!   (theo `temple`) nhưng cha biến đổi là `jaw`; `cheek.B.L.001` nối đuôi `cheek.B.L` (theo hàm) nhưng cha biến đổi
//!   là `head` (má trên, chạy tới dưới mắt).
//!
//! `face` không nằm trong 83 xương; nó là con trực tiếp của `head`, nên cha `face` được thay bằng `head`.
//! Trong danh sách xương, cha `head` = `KHONG_CHA` (gắn dưới `head` của thân khi ghép) trừ khi danh sách có xương `head`.
//! Vị trí nghỉ không phụ thuộc cha biến đổi: đầu/đuôi là `KhopDinh` tuyệt đối trên lưới, nên đổi cha không đổi dáng
//! nghỉ (ma trận nghỉ của mỗi xương suy từ đầu/đuôi của chính nó).

use crate::kieu::{LoiMat, XuongMat, KHONG_CHA};

/// Tên gốc của cây xương mặt.
pub const CHA_GOC: &str = "head";
/// Xương hàm (rigify).
pub const HAM: &str = "jaw";

/// (con, cha, nối liền?) — `*` thay bằng `L` / `R`. Nối liền = đầu con trùng đuôi cha (`use_connect` của metarig).
const DAU_CHUOI: [(&str, &str, bool); 9] = [
    ("lid.B.*", "lid.T.*.003", true),
    ("nose.*", "cheek.T.*.001", true),
    ("jaw.*", "temple.*", true),
    ("chin.*", "jaw.*.001", true),
    ("cheek.B.*", "chin.*", true),
    ("brow.T.*", "cheek.B.*.001", true),
    ("chin", "jaw", true),
    ("temple.*", "forehead.*.002", false),
    // pupil không có trong metarig chuẩn (CharMorph thêm): đặt dưới nhãn cầu, có đầu riêng.
    ("pupil.*", "eye.*", false),
];

/// Xương metarig đặt dưới `face` nhưng phải đi theo hàm.
const DUOI_HAM: [&str; 4] = ["lip.B.L", "lip.B.R", "teeth.B", "tongue"];

/// Nhóm cằm/hàm dưới/má dưới đi theo hàm (04_mat.md MAT-4.1; `*` = `L` / `R`, khớp đúng tên; con chuỗi số KHÔNG đi theo).
const NHOM_HAM: [&str; 3] = ["chin.*", "jaw.*.001", "cheek.B.*"];

/// Chuỗi số nhưng KHÔNG nối liền (metarig: `use_connect = False`).
const CHUOI_ROI: [&str; 2] = ["forehead.L", "forehead.R"];

/// Tách `X.00k` → (X, k) với k ≥ 1.
fn tach_so(ten: &str) -> Option<(&str, u32)> {
    let (goc, duoi) = ten.rsplit_once('.')?;
    if duoi.len() != 3 || !duoi.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let k: u32 = duoi.parse().ok()?;
    (k >= 1).then_some((goc, k))
}

/// `ten` khớp mẫu (`*` = `L` / `R`, không thì trùng hẳn).
fn khop_mau(mau: &str, ten: &str) -> bool {
    if mau.contains('*') {
        ["L", "R"].iter().any(|b| mau.replace('*', b) == ten)
    } else {
        mau == ten
    }
}

/// Cha theo bảng `DAU_CHUOI` (đã thay `*` theo bên của `ten`).
fn tra_dau_chuoi(ten: &str) -> Option<(String, bool)> {
    DAU_CHUOI.iter().find_map(|&(con, cha, noi)| {
        if !con.contains('*') {
            return (con == ten).then(|| (cha.to_string(), noi));
        }
        ["L", "R"].iter().find(|b| con.replace('*', b) == ten).map(|b| (cha.replace('*', b), noi))
    })
}

/// Xương đi theo hàm (gồm `jaw`): `DUOI_HAM`, `NHOM_HAM`, xương nối thẳng vào `jaw`, con chuỗi số của xương theo hàm.
pub fn theo_ham(ten: &str) -> bool {
    if ten == HAM || DUOI_HAM.contains(&ten) || NHOM_HAM.iter().any(|m| khop_mau(m, ten)) {
        return true;
    }
    if tra_dau_chuoi(ten).is_some_and(|(c, _)| c == HAM) {
        return true;
    }
    // Con chuỗi số thừa kế, trừ con của `NHOM_HAM` (vd `cheek.B.L.001` chạy lên tới dưới mắt: kéo theo hàm thì
    // da dưới mắt đi theo hàm và chặn bù phân tán vùng mắt — MAT-4.4 tệ nhất 12 % → 29 %).
    match tach_so(ten) {
        Some((goc, k)) if tra_dau_chuoi(ten).is_none() => {
            let cha = if k == 1 { goc.to_string() } else { format!("{goc}.{:03}", k - 1) };
            !NHOM_HAM.iter().any(|m| khop_mau(m, &cha)) && theo_ham(&cha)
        }
        _ => false,
    }
}

/// Xương nối (suy vị trí) theo tên + có nối liền không. `head` → None (gốc).
pub fn cha_noi(ten: &str) -> Option<(String, bool)> {
    if ten == CHA_GOC {
        return None;
    }
    if let Some(c) = tra_dau_chuoi(ten) {
        return Some(c);
    }
    if let Some((goc, k)) = tach_so(ten) {
        let cha = if k == 1 { goc.to_string() } else { format!("{goc}.{:03}", k - 1) };
        return Some((cha, !CHUOI_ROI.contains(&goc)));
    }
    let cha = if DUOI_HAM.contains(&ten) { HAM } else { CHA_GOC };
    Some((cha.to_string(), false))
}

/// Tên cha BIẾN ĐỔI theo luật tên (đầu file); "" = gốc (`head`).
pub fn cha_theo_ten(ten: &str) -> String {
    let Some((c, _)) = cha_noi(ten) else { return String::new() };
    if ten == HAM {
        return c;
    }
    match (theo_ham(ten), theo_ham(&c)) {
        (true, false) => HAM.to_string(),
        (false, true) => CHA_GOC.to_string(),
        _ => c,
    }
}

/// Xương nối liền với cha (đầu = đuôi cha): trả tên cha nối, None nếu xương có đầu rời.
pub fn noi_voi(ten: &str) -> Option<String> {
    cha_noi(ten).and_then(|(c, noi)| noi.then_some(c))
}

/// true nếu đầu xương suy theo chuỗi số (`X.00k` nối `X.00(k−1)`), không qua bảng quy ước.
pub fn la_chuoi_so(ten: &str) -> bool {
    tra_dau_chuoi(ten).is_none() && tach_so(ten).is_some()
}

/// Tên cha của xương i (`KHONG_CHA` → `head`).
pub fn ten_cha(xuong: &[XuongMat], i: usize) -> &str {
    match xuong[i].cha {
        KHONG_CHA => CHA_GOC,
        c => &xuong[c as usize].ten,
    }
}

/// Đặt `cha` theo luật tên rồi sắp lại theo thứ tự tô-pô (cha trước con, giữ thứ tự gốc khi được).
/// Trả hoán vị: phần tử mới k = phần tử cũ `hv[k]`. Thiếu cha trong danh sách hoặc có vòng → `LoiMat`.
pub fn gan_cha(xuong: &mut Vec<XuongMat>) -> Result<Vec<usize>, LoiMat> {
    let n = xuong.len();
    let mut cha_cu = vec![usize::MAX; n];
    for (i, x) in xuong.iter().enumerate() {
        let c = cha_theo_ten(&x.ten);
        if c.is_empty() || (c == CHA_GOC && !xuong.iter().any(|y| y.ten == CHA_GOC)) {
            continue;
        }
        cha_cu[i] = xuong.iter().position(|y| y.ten == c).ok_or_else(|| LoiMat::ThieuDuLieu(format!("cha `{c}` của `{}`", x.ten)))?;
    }
    // Kahn ổn định: lặp lại quét theo thứ tự gốc, lấy xương có cha đã xếp.
    let (mut hv, mut da_xep, mut moi) = (Vec::with_capacity(n), vec![false; n], vec![0usize; n]);
    while hv.len() < n {
        let truoc = hv.len();
        for i in 0..n {
            if !da_xep[i] && (cha_cu[i] == usize::MAX || da_xep[cha_cu[i]]) {
                da_xep[i] = true;
                moi[i] = hv.len();
                hv.push(i);
            }
        }
        if hv.len() == truoc {
            return Err(LoiMat::Khac("cây xương mặt có vòng".into()));
        }
    }
    let cu = std::mem::take(xuong);
    *xuong = hv.iter().map(|&i| cu[i].clone()).collect();
    for (k, &i) in hv.iter().enumerate() {
        xuong[k].cha = if cha_cu[i] == usize::MAX { KHONG_CHA } else { moi[cha_cu[i]] as u16 };
    }
    Ok(hv)
}

/// Kiểm cây: mọi cha đứng trước con (⇒ không vòng), chỉ số trong biên.
pub fn kiem_cay(xuong: &[XuongMat]) -> Result<(), LoiMat> {
    for (i, x) in xuong.iter().enumerate() {
        if x.cha != KHONG_CHA && x.cha as usize >= i {
            return Err(LoiMat::Khac(format!("xương `{}` (#{i}) có cha #{} không đứng trước", x.ten, x.cha)));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "cay_thu.rs"]
mod thu;
