//! Mỗi kiểu tóc nhớ mức "Chân tóc" riêng (P-3). `DuAn::toc_nang_mm` là mức của kiểu ĐANG đội; mức của các kiểu khác
//! (khác 0) nằm ở `DuAn::toc_nang_nho`. Đổi kiểu ở MỘT chỗ duy nhất: `lenh::ap` nhánh `ChonToc` → hàm này.
//! Phép đổi là đối xứng: đổi A→B rồi B→A trả dự án về đúng như trước (hoàn tác bằng lệnh đảo vẫn đúng từng bit).
use crate::kieu::DuAn;

/// Đổi sang kiểu `moi` (`None` = không tóc, nhớ dưới khoá ""): cất mức hiện tại dưới kiểu cũ (mức 0 thì không để rác),
/// rồi lấy mức đã nhớ của kiểu mới (không có = 0) ra `toc_nang_mm`. Kiểu mới trùng kiểu cũ: không đổi gì.
pub fn doi_kieu(du_an: &mut DuAn, moi: Option<String>) {
    if du_an.toc == moi {
        return;
    }
    let khoa = |k: &Option<String>| k.clone().unwrap_or_default();
    let (ca, cm) = (khoa(&du_an.toc), khoa(&moi));
    if du_an.toc_nang_mm == 0.0 {
        du_an.toc_nang_nho.remove(&ca);
    } else {
        du_an.toc_nang_nho.insert(ca, du_an.toc_nang_mm);
    }
    du_an.toc_nang_mm = du_an.toc_nang_nho.remove(&cm).unwrap_or(0.0);
    du_an.toc = moi;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(x: &str) -> Option<String> {
        Some(x.into())
    }

    #[test]
    fn nho_theo_kieu() {
        let mut d = DuAn { toc: s("a"), toc_nang_mm: 12.0, ..DuAn::default() };
        doi_kieu(&mut d, s("b"));
        assert_eq!((d.toc.clone(), d.toc_nang_mm), (s("b"), 0.0));
        d.toc_nang_mm = -8.0;
        doi_kieu(&mut d, s("a"));
        assert_eq!(d.toc_nang_mm, 12.0);
        doi_kieu(&mut d, s("b"));
        assert_eq!(d.toc_nang_mm, -8.0);
        assert_eq!(d.toc_nang_nho.len(), 1); // chỉ còn "a"
    }

    #[test]
    fn muc_khong_khong_de_rac() {
        let mut d = DuAn { toc: s("a"), ..DuAn::default() };
        doi_kieu(&mut d, s("b"));
        doi_kieu(&mut d, None);
        assert!(d.toc_nang_nho.is_empty());
        d.toc_nang_mm = 5.0;
        doi_kieu(&mut d, s("a"));
        doi_kieu(&mut d, None);
        assert_eq!(d.toc_nang_mm, 5.0);
        d.toc_nang_mm = 0.0;
        doi_kieu(&mut d, s("a"));
        assert!(d.toc_nang_nho.is_empty());
    }

    #[test]
    fn doi_dung_kieu_cu_khong_doi() {
        let mut d = DuAn { toc: s("a"), toc_nang_mm: 7.0, ..DuAn::default() };
        let truoc = d.clone();
        doi_kieu(&mut d, s("a"));
        assert_eq!(d, truoc);
    }

    #[test]
    fn tep_cu_va_khu_hoi() {
        // tệp cũ chỉ có toc_nang_mm: thuộc kiểu ghi trong tệp
        let mut v = serde_json::to_value(DuAn::default()).unwrap();
        v["toc"] = "a".into();
        v["toc_nang_mm"] = 12.0.into();
        let d: DuAn = serde_json::from_value(v).unwrap();
        assert_eq!((d.toc_nang_mm, d.toc_nang_nho.is_empty()), (12.0, true));
        // không có mức nhớ ⇒ không ghi khoá mới (trùng byte cách ghi cũ)
        assert!(!serde_json::to_string(&d).unwrap().contains("toc_nang_nho"));
        let mut e = d.clone();
        doi_kieu(&mut e, s("b"));
        let j = serde_json::to_string(&e).unwrap();
        assert!(j.contains("toc_nang_nho"));
        assert_eq!(serde_json::from_str::<DuAn>(&j).unwrap(), e);
    }
}
