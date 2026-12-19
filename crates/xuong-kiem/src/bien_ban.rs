//! KIEM-1.10 — tổng hợp biên bản kiểm `xuong/kiem/bien_ban/<ID>.toml`.
//! Tiêu chuẩn pass KIEM-1.10: `xuong-kiem bien-ban` liệt kê ID xong/đang/chưa từ `kiem/bien_ban/*.toml`.
//! Phân tích một biên bản ở [`crate::doc_toml::bien_ban`] (đọc khoan dung: trường lạ bỏ qua, id thiếu lấy tên file).
//! Đối chiếu với bảng checklist nằm ở [`crate::doi_chieu`].

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::doc_toml;
use crate::kieu::{BienBan, DocBienBan, KetLuan, LoiKiem, TepCong, TomTatBienBan};

/// Đọc mọi `*.toml` trong thư mục (bỏ file bắt đầu bằng `_`, vd `_mau.toml`), sắp theo tên file.
/// Thư mục không có → rỗng. File không đọc được / sai TOML / `ket_luan` lạ → vào `hong` kèm tên file, KHÔNG dừng.
/// Chỉ lỗi đọc chính thư mục mới trả `Err`.
pub fn doc_tat_ca(thu_muc: &Path) -> Result<DocBienBan, LoiKiem> {
    let mut ra = DocBienBan::default();
    if !thu_muc.is_dir() {
        return Ok(ra);
    }
    let io = |loi| LoiKiem::Io { duong: thu_muc.to_path_buf(), loi };
    let mut ten_tep = Vec::new();
    for muc in std::fs::read_dir(thu_muc).map_err(io)? {
        let p = muc.map_err(io)?.path();
        let ten = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let la_toml = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("toml"));
        if la_toml && !ten.starts_with('_') && p.is_file() {
            ten_tep.push(ten);
        }
    }
    ten_tep.sort();
    for ten in ten_tep {
        ra.so_tep += 1;
        let chuoi = match std::fs::read(thu_muc.join(&ten)) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(e) => {
                ra.hong.push((ten, format!("không đọc được: {e}")));
                continue;
            }
        };
        match doc_toml::bien_ban(&chuoi, &ten) {
            Ok(bb) => ra.ds.push(bb),
            Err(LoiKiem::DinhDang { mo_ta, .. }) => ra.hong.push((ten, mo_ta)),
            Err(e) => ra.hong.push((ten, e.to_string())),
        }
    }
    Ok(ra)
}

/// Như [`doc_tat_ca`] nhưng chỉ lấy biên bản đọc được, sắp theo `id` (file hỏng bị bỏ — dùng `doc_tat_ca` để biết tên).
pub fn doc_thu_muc(thu_muc: &Path) -> Result<Vec<BienBan>, LoiKiem> {
    let mut ds = doc_tat_ca(thu_muc)?.ds;
    ds.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(ds)
}

/// KIEM-1.10: xếp ID: có biên bản `dat` → `xong`; có biên bản nhưng không cái nào `dat` (`truot`/`khong_dat`) → `dang`;
/// ID có cổng (trong `cong`) mà chưa có biên bản → `chua`. Mỗi danh sách sắp tăng, không trùng.
pub fn tom_tat(ds: &[BienBan], cong: &[TepCong]) -> TomTatBienBan {
    let mut co_dat: BTreeMap<&str, bool> = BTreeMap::new();
    for b in ds {
        let d = co_dat.entry(b.id.as_str()).or_insert(false);
        *d |= b.ket_luan == KetLuan::Dat;
    }
    let mut tt = TomTatBienBan::default();
    for (id, dat) in &co_dat {
        if *dat { tt.xong.push(id.to_string()) } else { tt.dang.push(id.to_string()) }
    }
    let chua: BTreeSet<&str> =
        cong.iter().flat_map(|t| t.cong.iter().map(|c| c.id.as_str())).filter(|id| !co_dat.contains_key(id)).collect();
    tt.chua = chua.into_iter().map(String::from).collect();
    tt
}

/// KIEM-1.10: in ba nhóm `XONG (n): …`, `ĐANG (n): …`, `CHƯA (n): …`.
pub fn in_tom_tat(tt: &TomTatBienBan) -> String {
    let nhom = |ten: &str, v: &[String]| format!("{ten} ({}): {}\n", v.len(), v.join(", "));
    nhom("XONG", &tt.xong) + &nhom("ĐANG", &tt.dang) + &nhom("CHƯA", &tt.chua)
}

fn chu_ket_luan(k: KetLuan) -> &'static str {
    match k {
        KetLuan::Dat => "dat",
        KetLuan::Truot => "truot",
        KetLuan::KhongDat => "khong_dat",
    }
}

/// Bảng `ID | kết luận | ngày | người kiểm` (sắp theo ID, ổn định), rồi danh sách file hỏng `HỎNG <tệp>: <lý do>`.
pub fn in_bang(d: &DocBienBan) -> String {
    let mut hang: Vec<&BienBan> = d.ds.iter().collect();
    hang.sort_by(|a, b| a.id.cmp(&b.id).then_with(|| a.ngay.cmp(&b.ngay)));
    let rong = hang.iter().map(|b| b.id.chars().count()).max().unwrap_or(2).max(2);
    let mut ra = format!("{:<rong$} | kết luận | ngày\n", "ID");
    for b in hang {
        ra.push_str(&format!("{:<rong$} | {:<8} | {}\n", b.id, chu_ket_luan(b.ket_luan), b.ngay));
    }
    ra.push_str(&format!("{} biên bản đọc được, {} file hỏng\n", d.ds.len(), d.hong.len()));
    for (tep, ly_do) in &d.hong {
        ra.push_str(&format!("HỎNG {tep}: {ly_do}\n"));
    }
    ra
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::gia;

    #[test]
    fn tom_tat_gia_xong_dang_chua() {
        let tt = tom_tat(&gia::bien_ban_gia(), &[gia::cong_gia()]);
        assert_eq!(tt.xong, ["GIA-1"]);
        assert_eq!(tt.dang, ["GIA-4"]);
        assert_eq!(tt.chua, ["GIA-2", "GIA-3"]);
        let chu = in_tom_tat(&tt);
        assert!(chu.contains("XONG (1): GIA-1") && chu.contains("CHƯA (2): GIA-2, GIA-3"));
    }

    #[test]
    fn dat_sau_truot_la_xong_va_khong_dat_la_dang() {
        let b = |id: &str, k: KetLuan| BienBan { id: id.into(), ket_luan: k, so_do: String::new(), ly_do: String::new(), ngay: String::new(), nguoi_kiem: String::new() };
        let tt = tom_tat(&[b("A", KetLuan::Truot), b("A", KetLuan::Dat), b("B", KetLuan::KhongDat)], &[]);
        assert_eq!((tt.xong, tt.dang), (vec!["A".to_string()], vec!["B".to_string()]));
    }

    #[test]
    fn thu_muc_khong_co_la_rong() {
        let d = doc_tat_ca(Path::new("khong_co_thu_muc_nay")).unwrap();
        assert_eq!((d.so_tep, d.ds.len(), d.hong.len()), (0, 0, 0));
    }

    #[test]
    fn file_hong_khong_dung_ca_lenh() {
        let dir = std::env::temp_dir().join("xuong_kiem_bb_hong");
        std::fs::create_dir_all(&dir).unwrap();
        let ghi = |t: &str, s: &str| std::fs::write(dir.join(t), s).unwrap();
        ghi("A-1.toml", "id = \"A-1\"\nket_luan = \"dat\"\ntruong_la = [1, 2]\nngay = 2026-12-10\n");
        ghi("A-2.toml", "ket_luan = \"truot\"\n"); // thiếu id → lấy tên file
        ghi("B-hong.toml", "ket_luan = \n");
        ghi("B-la.toml", "id = \"B\"\nket_luan = \"co\"\n");
        ghi("_mau.toml", "rac rac");
        let d = doc_tat_ca(&dir).unwrap();
        assert_eq!(d.so_tep, 4);
        assert_eq!(d.ds.iter().map(|b| b.id.as_str()).collect::<Vec<_>>(), ["A-1", "A-2"]);
        let ten_hong: Vec<&str> = d.hong.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(ten_hong, ["B-hong.toml", "B-la.toml"]);
        assert!(in_bang(&d).contains("HỎNG B-la.toml"));
    }
}
