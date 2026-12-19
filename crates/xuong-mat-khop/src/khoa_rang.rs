//! Khoá xương răng khi khớp L3 (MAT-6.1, điều phối chốt): răng trên cố định theo sọ, răng dưới chỉ đi theo xương
//! hàm qua cây cha–con của rig (núm há/lệch hàm). Bộ giải KHÔNG dời/xoay xương răng (gốc tên `teeth`, luật
//! `xuong_mat_xuong::rang_cung::la_xuong_rang`) — chọn theo gốc tên, không theo chỉ số. Lưới răng đã cứng bằng cấu trúc
//! (mỗi đỉnh răng chỉ nghe một xương răng), nên khoá xương răng ⇒ khối răng đứng yên ở mọi núm L3.

use xuong_mat_xuong::rang_cung::la_xuong_rang;

/// Mặt nạ `duoc_doi` từ tên xương: `None` (xương thân, xương vùng khác) → false; xương răng → false; còn lại → true.
pub fn duoc_doi_khoa_rang<'a>(ten: impl IntoIterator<Item = Option<&'a str>>) -> Vec<bool> {
    ten.into_iter().map(|t| t.is_some_and(|t| !la_xuong_rang(t))).collect()
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn khoa_theo_goc_ten() {
        let m = duoc_doi_khoa_rang([None, Some("teeth.T"), Some("teeth.B"), Some("jaw"), Some("tongue"), Some("lip.B.L"), Some("teethx")]);
        assert_eq!(m, vec![false, false, false, true, true, true, true]);
    }
}
