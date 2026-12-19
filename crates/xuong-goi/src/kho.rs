//! Thân của `Kho<T>`: giữ dữ liệu đang dùng, trạng thái từng tệp đĩa, và dò đĩa mỗi nhịp.
use crate::tham_so::{doc_goi, GoiThamSo};
use crate::{ma_hop_le, DauTep, Doc, ThayDoi, TEN_TEP, TOI_DA_BYTE};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// Dữ liệu đang dùng của một mã; `tu_dia` = lấy từ tệp đĩa (không phải bản nhúng).
/// `tham_so` đi cùng `du_lieu` (cùng một lần đọc): bản tốt gần nhất luôn kèm đúng tham số của nó.
struct Muc<T> {
    du_lieu: T,
    tham_so: Option<GoiThamSo>,
    tu_dia: bool,
}

impl<T> Muc<T> {
    fn moi((du_lieu, tham_so): (T, Option<GoiThamSo>), tu_dia: bool) -> Muc<T> {
        Muc { du_lieu, tham_so, tu_dia }
    }
}

/// Số phận của lần đọc gần nhất của một tệp đĩa.
enum Tt {
    Tot,
    /// Đọc hỏng nhưng chưa báo; mang lý do để báo ở nhịp sau nếu dấu tệp vẫn thế.
    NghiHong(String),
    DaBao,
}

/// Dấu tệp đã thấy lần trước + số phận lần đọc đó.
struct TrangThai {
    dau: DauTep,
    tt: Tt,
    /// Lần dò trước không thấy tệp; vắng thêm một nhịp nữa mới coi là xoá.
    vang: bool,
}

pub struct Kho<T> {
    pub(crate) doc: Doc<T>,
    /// `<goc>/<loai>`; `None` = không có đĩa.
    thu_muc: Option<PathBuf>,
    /// Nội dung nhúng (bản sao sở hữu) để dựng lại khi gói đĩa bị xoá.
    nhung: BTreeMap<String, String>,
    dang_dung: BTreeMap<String, Muc<T>>,
    dia: BTreeMap<String, TrangThai>,
    /// Tên thư mục sai đã báo (quên khi thư mục biến mất).
    ten_sai: BTreeSet<String>,
}

/// Đọc một tệp gói: kiểm cỡ, đọc, kiểm UTF-8, rồi đưa cho hàm đọc của loại gói.
fn doc_tep<T>(doc: Doc<T>, ma: &str, tep: &Path, co: u64) -> Result<(T, Option<GoiThamSo>), String> {
    if co > TOI_DA_BYTE {
        return Err(format!("tệp lớn hơn {TOI_DA_BYTE} byte"));
    }
    let byte = fs::read(tep).map_err(|e| format!("không đọc được tệp: {e}"))?;
    let chu = String::from_utf8(byte).map_err(|_| "nội dung không phải UTF-8".to_string())?;
    doc_goi(doc, ma, &chu)
}

impl<T> Kho<T> {
    pub fn mo(loai: &str, mac_dinh: &[(&str, &str)], goc: Option<&Path>, doc: Doc<T>) -> (Kho<T>, Vec<ThayDoi>) {
        let mut kho = Kho::rong(doc, goc.map(|g| g.join(loai)));
        let mut ra = Vec::new();
        for (ma, nd) in mac_dinh {
            match doc_goi(doc, ma, nd) {
                Ok(d) => {
                    kho.dang_dung.insert(ma.to_string(), Muc::moi(d, false));
                    kho.nhung.insert(ma.to_string(), nd.to_string());
                }
                Err(noi_dung) => {
                    let duong = Path::new("<nhúng>").join(loai).join(ma).join(TEN_TEP);
                    ra.push(ThayDoi::Loi { duong, noi_dung });
                }
            }
        }
        ra.extend(kho.nhip(true).into_iter().filter(|t| matches!(t, ThayDoi::Loi { .. })));
        (kho, ra)
    }

    pub fn tu_noi_dung(ds: &[(&str, &str)], doc: Doc<T>) -> Kho<T> {
        let mut kho = Kho::rong(doc, None);
        for (ma, nd) in ds {
            if let Ok(d) = doc_goi(doc, ma, nd) {
                kho.dang_dung.insert(ma.to_string(), Muc::moi(d, false));
            }
        }
        kho
    }

    fn rong(doc: Doc<T>, thu_muc: Option<PathBuf>) -> Kho<T> {
        Kho { doc, thu_muc, nhung: BTreeMap::new(), dang_dung: BTreeMap::new(), dia: BTreeMap::new(), ten_sai: BTreeSet::new() }
    }

    pub fn xem_lai(&mut self) -> Vec<ThayDoi> {
        self.nhip(false)
    }

    pub fn lay(&self, ma: &str) -> Option<&T> {
        self.dang_dung.get(ma).map(|m| &m.du_lieu)
    }

    /// Bản đang dùng của `ma` kèm phần tham số (nếu gói khai `[[tham_so]]`).
    pub(crate) fn muc(&self, ma: &str) -> Option<(&T, Option<&GoiThamSo>)> {
        self.dang_dung.get(ma).map(|m| (&m.du_lieu, m.tham_so.as_ref()))
    }

    pub fn ds_xep(&self, thu_tu: fn(&T) -> Option<i32>) -> Vec<(&str, &T)> {
        let mut ds: Vec<(&str, &T)> = self.dang_dung.iter().map(|(m, x)| (m.as_str(), &x.du_lieu)).collect();
        ds.sort_by_key(|(m, t)| {
            let tt = thu_tu(t);
            (tt.is_none(), tt.unwrap_or(0), *m)
        });
        ds
    }

    /// Một lượt dò đĩa. `luc_mo`: tệp hỏng báo ngay thay vì chờ một nhịp.
    fn nhip(&mut self, luc_mo: bool) -> Vec<ThayDoi> {
        let Some(thu_muc) = self.thu_muc.clone() else { return Vec::new() };
        let mut ra: Vec<(String, ThayDoi)> = Vec::new();
        let mut co_tep = BTreeSet::new();
        let mut ten_sai_nay = BTreeSet::new();
        if let Ok(rd) = fs::read_dir(&thu_muc) {
            for e in rd.flatten() {
                if !e.file_type().is_ok_and(|t| t.is_dir()) {
                    continue;
                }
                let ten = e.file_name().to_string_lossy().into_owned();
                if !ma_hop_le(&ten) {
                    if !self.ten_sai.contains(&ten) {
                        let noi_dung = "tên thư mục gói chỉ được gồm a-z, 0-9, _".to_string();
                        ra.push((ten.clone(), ThayDoi::Loi { duong: e.path(), noi_dung }));
                    }
                    ten_sai_nay.insert(ten);
                    continue;
                }
                let tep = e.path().join(TEN_TEP);
                let Some(dau) = DauTep::cua(&tep) else { continue };
                co_tep.insert(ten.clone());
                self.xet(ten, tep, dau, luc_mo, &mut ra);
            }
            // chỉ cập nhật khi đọc được thư mục: vắng một nhịp không làm lỗi tên sai bị báo lại
            self.ten_sai = ten_sai_nay;
        }
        // vắng nhịp đầu: chỉ đánh dấu, giữ bản đang dùng; vắng nhịp thứ hai liền: mới coi là xoá
        let mut mat = Vec::new();
        for (ma, t) in self.dia.iter_mut().filter(|(m, _)| !co_tep.contains(*m)) {
            if t.vang {
                mat.push(ma.clone());
            }
            t.vang = true;
        }
        for ma in mat {
            self.dia.remove(&ma);
            self.khoi_phuc(ma, &mut ra);
        }
        ra.sort_by(|a, b| a.0.cmp(&b.0));
        ra.into_iter().map(|(_, t)| t).collect()
    }

    /// Xét một tệp đang có trên đĩa: so dấu, đọc lại khi cần, áp luật nghi hỏng.
    fn xet(&mut self, ma: String, tep: PathBuf, dau: DauTep, luc_mo: bool, ra: &mut Vec<(String, ThayDoi)>) {
        if let Some(t) = self.dia.get_mut(&ma) {
            t.vang = false;
            if t.dau == dau {
                if let Tt::NghiHong(_) = t.tt {
                    if let Tt::NghiHong(noi_dung) = std::mem::replace(&mut t.tt, Tt::DaBao) {
                        ra.push((ma, ThayDoi::Loi { duong: tep, noi_dung }));
                    }
                }
                return;
            }
        }
        let tt = match doc_tep(self.doc, &ma, &tep, dau.co()) {
            Ok(d) => {
                let truoc = self.dang_dung.insert(ma.clone(), Muc::moi(d, true));
                if !luc_mo {
                    let t = if truoc.is_none() { ThayDoi::Them(ma.clone()) } else { ThayDoi::Sua(ma.clone()) };
                    ra.push((ma.clone(), t));
                }
                Tt::Tot
            }
            Err(noi_dung) if luc_mo => {
                ra.push((ma.clone(), ThayDoi::Loi { duong: tep, noi_dung }));
                Tt::DaBao
            }
            Err(noi_dung) => Tt::NghiHong(noi_dung),
        };
        self.dia.insert(ma, TrangThai { dau, tt, vang: false });
    }

    /// Tệp đĩa của `ma` biến mất (vắng hai nhịp liền): dựng lại bản nhúng nếu có, không thì gỡ mã.
    fn khoi_phuc(&mut self, ma: String, ra: &mut Vec<(String, ThayDoi)>) {
        if !self.dang_dung.get(&ma).is_some_and(|m| m.tu_dia) {
            return;
        }
        match self.nhung.get(&ma).map(|nd| doc_goi(self.doc, &ma, nd)) {
            Some(Ok(d)) => {
                self.dang_dung.insert(ma.clone(), Muc::moi(d, false));
                ra.push((ma.clone(), ThayDoi::Sua(ma)));
            }
            _ => {
                self.dang_dung.remove(&ma);
                ra.push((ma.clone(), ThayDoi::Mat(ma)));
            }
        }
    }
}
