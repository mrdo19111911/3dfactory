//! Thay chỗ thế lúc chạy: biến [`Mau`] thành chuỗi thật theo một [`YeuCau`].

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use xuong_loi::{Loi, YeuCau};

use crate::the::{ChoThe, Manh, Mau};

/// Mọi thứ cần để thay chỗ thế cho MỘT lần chạy.
pub(crate) struct NguCanh<'a> {
    /// "plugin.lenh", để ghi vào thông báo lỗi
    pub noi: &'a str,
    pub yc: &'a YeuCau,
    /// tham số đã điền mặc định (kết quả của `MoTaLenh::kiem`)
    pub tham_so: &'a BTreeMap<String, String>,
    /// thư mục chứa `plugin.toml`
    pub thu_muc_plugin: &'a Path,
}

fn chu(p: &Path) -> String {
    p.display().to_string()
}

fn cha(p: &Path) -> String {
    chu(p.parent().unwrap_or(Path::new("")))
}

impl NguCanh<'_> {
    /// Mẫu có nhắc tới thứ "không có" không (cổng vào không được cấp, tham số rỗng)? Trả tên thứ thiếu.
    /// Trong một nhóm của `doi_so`, có thứ thiếu nghĩa là cả nhóm bị bỏ.
    pub(crate) fn thieu(&self, mau: &Mau) -> Option<String> {
        mau.cho_the().find_map(|c| match c {
            ChoThe::Vao(x) | ChoThe::ChaVao(x) if !self.yc.vao.contains_key(x) => Some(format!("cổng vào `{x}`")),
            ChoThe::Ts(x) | ChoThe::Tep(x) if self.tham_so.get(x).is_none_or(|v| v.is_empty()) => {
                Some(format!("tham số `{x}`"))
            }
            _ => None,
        })
    }

    /// Thay mọi chỗ thế. `${tep:X}` ghi file `<lam_viec>/X.txt` ngay tại đây.
    /// `truong` là tên trường trong plugin.toml (để báo lỗi).
    pub(crate) fn the(&self, mau: &Mau, truong: &str) -> Result<String, Loi> {
        if let Some(t) = self.thieu(mau) {
            return Err(Loi::YeuCauSai(format!(
                "{}: `{truong}` cần {t} nhưng không được cấp (muốn bỏ qua được thì đặt nó trong một nhóm của doi_so)",
                self.noi
            )));
        }
        let mut kq = String::new();
        for m in &mau.manh {
            match m {
                Manh::Chu(s) => kq.push_str(s),
                Manh::The(c) => kq.push_str(&self.mot(c, truong)?),
            }
        }
        Ok(kq)
    }

    fn mot(&self, c: &ChoThe, truong: &str) -> Result<String, Loi> {
        let thieu = |gi: &str, x: &str| Loi::YeuCauSai(format!("{}: `{truong}` cần {gi} `{x}` nhưng không có", self.noi));
        Ok(match c {
            ChoThe::Vao(x) => chu(self.yc.vao.get(x).ok_or_else(|| thieu("cổng vào", x))?),
            ChoThe::Ra(x) => chu(self.yc.ra.get(x).ok_or_else(|| thieu("cổng ra", x))?),
            ChoThe::ChaVao(x) => cha(self.yc.vao.get(x).ok_or_else(|| thieu("cổng vào", x))?),
            ChoThe::ChaRa(x) => cha(self.yc.ra.get(x).ok_or_else(|| thieu("cổng ra", x))?),
            ChoThe::Ts(x) => self.gia_tri(x, truong)?,
            ChoThe::Tep(x) => {
                let noi_dung = self.gia_tri(x, truong)?;
                let tep = self.yc.thu_muc_lam_viec.join(format!("{x}.txt"));
                fs::write(&tep, noi_dung)
                    .map_err(|e| Loi::Dia(format!("{}: không ghi được {}: {e}", self.noi, tep.display())))?;
                chu(&tep)
            }
            ChoThe::LamViec => chu(&self.yc.thu_muc_lam_viec),
            ChoThe::Plugin => chu(self.thu_muc_plugin),
            ChoThe::Env(ten, mac_dinh) => self.env(ten, mac_dinh.as_deref())?,
        })
    }

    fn env(&self, ten: &str, mac_dinh: Option<&str>) -> Result<String, Loi> {
        match std::env::var_os(ten).filter(|v| !v.is_empty()) {
            Some(v) => Ok(v.to_string_lossy().into_owned()),
            None => mac_dinh.map(str::to_string).ok_or_else(|| {
                Loi::KhongThay(format!("{}: thiếu biến môi trường `{ten}` (và `${{env:{ten}}}` không có mặc định)", self.noi))
            }),
        }
    }

    /// Giá trị tham số X, đã thay `{{vao.T}}`, `{{ra.T}}`, `{{lam_viec}}` bằng đường dẫn viết với dấu `/`.
    /// Chuỗi `{{...}}` khác giữ nguyên văn.
    fn gia_tri(&self, x: &str, truong: &str) -> Result<String, Loi> {
        let goc = self.tham_so.get(x).map(String::as_str).unwrap_or("");
        let xuoi = |p: &Path| chu(p).replace('\\', "/");
        let mut kq = String::new();
        let mut con = goc;
        while let Some(i) = con.find("{{") {
            kq.push_str(&con[..i]);
            let sau = &con[i + 2..];
            let ben_trong = sau.find("}}").map(|j| (&sau[..j], j));
            let duong = match ben_trong {
                Some(("lam_viec", _)) => Some(xuoi(&self.yc.thu_muc_lam_viec)),
                Some((t, _)) if t.starts_with("vao.") || t.starts_with("ra.") => {
                    let (bang, loai, ten) = match t.strip_prefix("vao.") {
                        Some(ten) => (&self.yc.vao, "cổng vào", ten),
                        None => (&self.yc.ra, "cổng ra", &t[3..]),
                    };
                    let p = bang.get(ten).ok_or_else(|| {
                        Loi::YeuCauSai(format!(
                            "{}: tham số `{x}` (dùng ở `{truong}`) viết `{{{{{t}}}}}` nhưng {loai} `{ten}` \
                             không có trong lệnh hoặc không được cấp",
                            self.noi
                        ))
                    })?;
                    Some(xuoi(p))
                }
                _ => None,
            };
            match (duong, ben_trong) {
                (Some(d), Some((_, j))) => {
                    kq.push_str(&d);
                    con = &sau[j + 2..];
                }
                _ => {
                    kq.push_str("{{");
                    con = sau;
                }
            }
        }
        kq.push_str(con);
        Ok(kq)
    }
}
