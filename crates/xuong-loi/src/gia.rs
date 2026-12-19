//! Plugin GIẢ để các phần khác chạy và thử độc lập, không cần chương trình ngoài nào.
//!
//! - `gia.tao`: không cổng vào; ghi `tham_so.noi_dung` ra cổng `tep`.
//! - `gia.noi`: cổng vào `a` (bắt buộc), `b` (tuỳ chọn); ghi nội dung a + b + `tham_so.duoi` ra cổng `tep`.
//! - `gia.hong`: luôn lỗi (để thử đường lỗi).
//!
//! `PluginGia::so_lan()` đếm số lần `chay` thành công — dùng để thử bộ nhớ đệm của luồng.

use std::collections::BTreeMap;
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use crate::kieu::{Cong, KetQua, Loi, MoTaLenh, YeuCau};
use crate::plugin::Plugin;

#[derive(Default)]
pub struct PluginGia {
    dem: AtomicUsize,
}

impl PluginGia {
    pub fn moi() -> Self {
        Self::default()
    }

    pub fn so_lan(&self) -> usize {
        self.dem.load(Ordering::SeqCst)
    }
}

fn cong(ten: &str, tuy_chon: bool) -> Cong {
    Cong { ten: ten.into(), loai: "txt".into(), tuy_chon }
}

fn ts(cap: &[(&str, &str)]) -> BTreeMap<String, String> {
    cap.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

impl Plugin for PluginGia {
    fn ten(&self) -> &str {
        "gia"
    }

    fn mo_ta(&self) -> &str {
        "plugin giả: tạo và nối file chữ, để thử xưởng"
    }

    fn lenh(&self) -> Vec<MoTaLenh> {
        vec![
            MoTaLenh { ten: "tao".into(), mo_ta: "ghi một file chữ".into(), vao: vec![], ra: vec![cong("tep", false)],
                       tham_so: ts(&[("noi_dung", "")]) },
            MoTaLenh { ten: "noi".into(), mo_ta: "nối a + b + đuôi".into(), vao: vec![cong("a", false), cong("b", true)],
                       ra: vec![cong("tep", false)], tham_so: ts(&[("duoi", "!")]) },
            MoTaLenh { ten: "hong".into(), mo_ta: "luôn lỗi".into(), vao: vec![], ra: vec![], tham_so: ts(&[]) },
        ]
    }

    fn chay(&self, lenh: &str, yc: &YeuCau) -> Result<KetQua, Loi> {
        let t0 = Instant::now();
        let tham_so = self.tim_lenh(lenh)?.kiem("gia", yc)?;
        let noi_dung = match lenh {
            "tao" => tham_so["noi_dung"].clone(),
            "noi" => {
                let mut s = fs::read_to_string(&yc.vao["a"])?;
                if let Some(b) = yc.vao.get("b") {
                    s.push_str(&fs::read_to_string(b)?);
                }
                s + &tham_so["duoi"]
            }
            _ => return Err(Loi::ChayLoi("gia.hong: lệnh này luôn lỗi".into())),
        };
        fs::write(&yc.ra["tep"], &noi_dung)?;
        self.dem.fetch_add(1, Ordering::SeqCst);
        Ok(KetQua { ra: yc.ra.clone(), van_ban: format!("{} byte", noi_dung.len()), thoi_gian_ms: t0.elapsed().as_millis() })
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::plugin::KhoPlugin;

    fn nhap(ten: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("xuong_gia_{ten}_{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn tao_roi_noi() {
        let d = nhap("noi");
        let mut kho = KhoPlugin::moi();
        kho.dang_ky(Box::new(PluginGia::moi())).unwrap();
        let mut yc = YeuCau { thu_muc_lam_viec: d.clone(), ..Default::default() };
        yc.ra.insert("tep".into(), d.join("a.txt"));
        yc.tham_so.insert("noi_dung".into(), "xin".into());
        kho.chay("gia.tao", &yc).unwrap();
        let mut yc2 = YeuCau { thu_muc_lam_viec: d.clone(), ..Default::default() };
        yc2.vao.insert("a".into(), d.join("a.txt"));
        yc2.ra.insert("tep".into(), d.join("b.txt"));
        kho.chay("gia.noi", &yc2).unwrap();
        assert_eq!(fs::read_to_string(d.join("b.txt")).unwrap(), "xin!");
    }

    #[test]
    fn bao_loi_ro() {
        let d = nhap("loi");
        let mut kho = KhoPlugin::moi();
        kho.dang_ky(Box::new(PluginGia::moi())).unwrap();
        assert!(kho.dang_ky(Box::new(PluginGia::moi())).is_err());
        let yc = YeuCau { thu_muc_lam_viec: d, ..Default::default() };
        assert!(matches!(kho.chay("gia.tao", &yc), Err(Loi::YeuCauSai(_))));
        assert!(matches!(kho.chay("khong_co.x", &yc), Err(Loi::KhongThay(_))));
        assert!(matches!(kho.chay("gia.hong", &yc), Err(Loi::ChayLoi(_))));
        assert!(matches!(kho.chay("sai_dang", &yc), Err(Loi::YeuCauSai(_))));
    }
}
