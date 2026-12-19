//! Đọc `plugin.toml` (serde + toml) và KIỂM ngay khi nạp: tên, lệnh trùng, chỗ thế.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use xuong_loi::{Cong, MoTaLenh};

use crate::the::{phan_tich, ChoThe, Mau};

/// Dạng thô của `plugin.toml`, đúng từng trường trong `plugins/README.md`. Trường lạ là lỗi (bắt lỗi gõ nhầm).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TepPlugin {
    ten: String,
    #[serde(default)]
    mo_ta: String,
    chuong_trinh: String,
    #[serde(default = "qua_gio_mac_dinh")]
    qua_gio_giay: u64,
    #[serde(default = "thu_muc_chay_mac_dinh")]
    thu_muc_chay: String,
    #[serde(default)]
    moi_truong: BTreeMap<String, String>,
    #[serde(default)]
    lenh: Vec<TepLenh>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TepLenh {
    ten: String,
    #[serde(default)]
    mo_ta: String,
    #[serde(default)]
    doi_so: Vec<DoiSoTho>,
    #[serde(default)]
    vao: Vec<Cong>,
    #[serde(default)]
    ra: Vec<Cong>,
    #[serde(default)]
    van_ban_ra: String,
    #[serde(default)]
    tham_so: BTreeMap<String, String>,
}

/// Một phần tử của `doi_so`: chuỗi, hoặc mảng chuỗi (nhóm).
#[derive(Deserialize)]
#[serde(untagged)]
enum DoiSoTho {
    Don(String),
    Nhom(Vec<String>),
}

fn qua_gio_mac_dinh() -> u64 {
    120
}

fn thu_muc_chay_mac_dinh() -> String {
    "${lam_viec}".into()
}

pub(crate) enum DoiSo {
    Don(Mau),
    Nhom(Vec<Mau>),
}

/// Một lệnh đã nạp: mô tả công khai + đối số đã phân tích.
pub(crate) struct LenhNap {
    pub mo_ta: MoTaLenh,
    pub doi_so: Vec<DoiSo>,
    /// tên cổng ra nhận stdout
    pub van_ban_ra: Option<String>,
}

/// Phần thân của một plugin đã nạp và đã kiểm.
pub(crate) struct NoiDung {
    pub ten: String,
    pub mo_ta: String,
    /// thư mục chứa `plugin.toml` (tuyệt đối)
    pub thu_muc: PathBuf,
    pub chuong_trinh: Mau,
    pub thu_muc_chay: Mau,
    pub moi_truong: Vec<(String, Mau)>,
    pub qua_gio_giay: u64,
    pub lenh: Vec<LenhNap>,
}

pub(crate) fn ten_hop_le(ten: &str) -> bool {
    !ten.is_empty() && ten.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Đọc nội dung một `plugin.toml`. Lỗi trả về là chữ (người gọi thêm đường dẫn file vào trước).
pub(crate) fn doc(noi_dung: &str, thu_muc: &Path) -> Result<NoiDung, String> {
    let tho: TepPlugin = toml::from_str(noi_dung).map_err(|e| format!("sai cú pháp hoặc thiếu trường: {e}"))?;
    let p = &tho.ten;
    if !ten_hop_le(p) {
        return Err(format!("tên plugin `{p}` không hợp lệ (chỉ a-z, 0-9, _)"));
    }
    if tho.qua_gio_giay == 0 {
        return Err(format!("plugin `{p}`: `qua_gio_giay` phải lớn hơn 0"));
    }
    let mau = |truong: &str, s: &str| phan_tich(s).map_err(|e| format!("plugin `{p}`, `{truong}`: {e}"));
    let mut chung = vec![("chuong_trinh".to_string(), mau("chuong_trinh", &tho.chuong_trinh)?)];
    chung.push(("thu_muc_chay".to_string(), mau("thu_muc_chay", &tho.thu_muc_chay)?));
    for (k, v) in &tho.moi_truong {
        if k.is_empty() || k.contains('=') {
            return Err(format!("plugin `{p}`: tên biến môi trường `{k}` không hợp lệ"));
        }
        let truong = format!("moi_truong.{k}");
        chung.push((truong.clone(), mau(&truong, v)?));
    }
    let mut lenh = Vec::new();
    let mut da_co = BTreeSet::new();
    for l in tho.lenh {
        if !da_co.insert(l.ten.clone()) {
            return Err(format!("plugin `{p}`: lệnh `{}` bị khai hai lần", l.ten));
        }
        let ln = doc_lenh(p, l)?;
        // các trường chung (chuong_trinh, thu_muc_chay, moi_truong) dùng cho MỌI lệnh nên kiểm với từng lệnh
        for (truong, m) in &chung {
            kiem_mau(m, &ln.mo_ta).map_err(|e| format!("plugin `{p}`, lệnh `{}`, `{truong}`: {e}", ln.mo_ta.ten))?;
        }
        lenh.push(ln);
    }
    let mut chung = chung.into_iter();
    let (chuong_trinh, thu_muc_chay) = (chung.next().unwrap().1, chung.next().unwrap().1);
    let moi_truong = chung.map(|(k, m)| (k["moi_truong.".len()..].to_string(), m)).collect();
    Ok(NoiDung {
        ten: tho.ten,
        mo_ta: tho.mo_ta,
        thu_muc: thu_muc.to_path_buf(),
        chuong_trinh,
        thu_muc_chay,
        moi_truong,
        qua_gio_giay: tho.qua_gio_giay,
        lenh,
    })
}

/// Kiểm và phân tích một `[[lenh]]`.
fn doc_lenh(p: &str, l: TepLenh) -> Result<LenhNap, String> {
    let noi = format!("plugin `{p}`, lệnh `{}`", l.ten);
    if !ten_hop_le(&l.ten) {
        return Err(format!("{noi}: tên lệnh không hợp lệ (chỉ a-z, 0-9, _)"));
    }
    // tên cổng và `loai` được ghép vào đường dẫn tệp ⇒ cùng luật với tên plugin (không `/`, `\`, `..`, `:`)
    for (loai, ds) in [("vào", &l.vao), ("ra", &l.ra)] {
        let mut ten = BTreeSet::new();
        for c in ds {
            if !ten_hop_le(&c.ten) || !ten_hop_le(&c.loai) {
                return Err(format!("{noi}: cổng {loai} `{}` (loai `{}`): tên hoặc loai không hợp lệ (chỉ a-z, 0-9, _)", c.ten, c.loai));
            }
            if !ten.insert(&c.ten) {
                return Err(format!("{noi}: cổng {loai} `{}` bị khai hai lần", c.ten));
            }
        }
    }
    let van_ban_ra = (!l.van_ban_ra.is_empty()).then(|| l.van_ban_ra.clone());
    if let Some(v) = &van_ban_ra {
        if !l.ra.iter().any(|c| &c.ten == v) {
            return Err(format!("{noi}: `van_ban_ra = \"{v}\"` không phải tên một cổng ra đã khai"));
        }
    }
    let mo_ta = MoTaLenh { ten: l.ten, mo_ta: l.mo_ta, vao: l.vao, ra: l.ra, tham_so: l.tham_so };
    let mau = |s: &String| -> Result<Mau, String> {
        let m = phan_tich(s).map_err(|e| format!("{noi}, `doi_so`: {e}"))?;
        kiem_mau(&m, &mo_ta).map_err(|e| format!("{noi}, `doi_so`: {e}"))?;
        Ok(m)
    };
    let mut doi_so = Vec::new();
    for d in &l.doi_so {
        doi_so.push(match d {
            DoiSoTho::Don(s) => DoiSo::Don(mau(s)?),
            DoiSoTho::Nhom(ds) => DoiSo::Nhom(ds.iter().map(&mau).collect::<Result<_, _>>()?),
        });
    }
    Ok(LenhNap { mo_ta, doi_so, van_ban_ra })
}

/// Mọi chỗ thế trong mẫu phải nhắc đúng cổng / tham số mà lệnh có khai.
fn kiem_mau(mau: &Mau, l: &MoTaLenh) -> Result<(), String> {
    let co = |ds: &Vec<Cong>, x: &str| ds.iter().any(|c| c.ten == x);
    for c in mau.cho_the() {
        let (dung, viet, gi) = match c {
            ChoThe::Vao(x) => (co(&l.vao, x), format!("${{vao.{x}}}"), "cổng vào"),
            ChoThe::ChaVao(x) => (co(&l.vao, x), format!("${{cha:vao.{x}}}"), "cổng vào"),
            ChoThe::Ra(x) => (co(&l.ra, x), format!("${{ra.{x}}}"), "cổng ra"),
            ChoThe::ChaRa(x) => (co(&l.ra, x), format!("${{cha:ra.{x}}}"), "cổng ra"),
            ChoThe::Ts(x) => (l.tham_so.contains_key(x), format!("${{ts.{x}}}"), "tham số"),
            ChoThe::Tep(x) => (l.tham_so.contains_key(x), format!("${{tep:{x}}}"), "tham số"),
            ChoThe::LamViec | ChoThe::Plugin | ChoThe::Env(..) => continue,
        };
        if !dung {
            return Err(format!("chỗ thế `{viet}` nhắc tới {gi} mà lệnh không khai"));
        }
    }
    Ok(())
}
