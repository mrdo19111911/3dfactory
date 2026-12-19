//! KIEM-1.10 — phân tích dòng lệnh `xuong-kiem <lệnh con> …` và gọi module tương ứng.
//! Lệnh con mà module còn trả `LoiKiem::ChuaLam` → in "chưa làm (ID)" ra stderr, mã thoát 2.
//! Mã thoát: 0 đạt, 1 trượt, 2 tham số sai / chưa làm / lỗi đọc.

use std::path::{Path, PathBuf};

use crate::kieu::{LocCong, LoiKiem, TuyChonChup};
use crate::lenh_bb::{lenh_bien_ban, lenh_doi_chieu};
use crate::{bang, chup, co_file, cong, dap_an, do_hn};

/// Trợ giúp in khi không có tham số hoặc `-h`/`--help`.
pub const TRO_GIUP: &str = "\
xuong-kiem — chạy cổng đạt/trượt và các bộ kiểm của xưởng

Dùng: xuong-kiem <lệnh> [tuỳ chọn]   (tuỳ chọn chung: --goc <thư mục xuong>, mặc định XUONG_GOC hoặc .)
  cong [--mien M] [--muc ID] [--tang nhanh|cham|tat-ca] [--json]   chạy cổng trong kiem/cong/*.toml (KIEM-1.9; tầng: KIEM-4.2)
  anh <chuẩn> <mới>                     so thư mục ảnh mới với ảnh chuẩn (KIEM-1.6)
  chup <glb> <ra.png>                   chụp ảnh GLB bằng xuong-xem.exe (KIEM-1.6)
  do <tệp bài đo>                       đo hiệu năng (KIEM-1.7)
  co [thư mục]                          kiểm cỡ file/hàm, mặc định crates (KIEM-1.8)
  vang-cu                               liệt kê golden có file nguồn đã đổi (KIEM-1.4)
  bien-ban [--gon]                      bảng ID ↔ kết luận + nhóm xong/đang/chưa từ kiem/bien_ban (KIEM-1.10)
  doi-chieu [--chi-cong]                mỗi ID trong ke_hoach/CHECKLIST.md có cổng và/hoặc biên bản; thiếu → mã 1
Mã thoát: 0 đạt, 1 trượt, 2 tham số sai hoặc chưa làm.
";

/// Tham số đã tách: vị trí, cờ có giá trị (`--k v`), cờ bật (`--json`).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ThamSo {
    pub vi_tri: Vec<String>,
    pub co: Vec<(String, String)>,
    pub bat: Vec<String>,
}

impl ThamSo {
    /// Giá trị cuối của cờ `--ten`.
    pub fn lay(&self, ten: &str) -> Option<&str> {
        self.co.iter().rev().find(|(k, _)| k == ten).map(|(_, v)| v.as_str())
    }
    /// Cờ bật có mặt.
    pub fn co_bat(&self, ten: &str) -> bool {
        self.bat.iter().any(|b| b == ten)
    }
}

/// Cờ không mang giá trị.
const CO_BAT: [&str; 3] = ["json", "gon", "chi-cong"];

/// Tách tham số (sau tên lệnh con). Cờ thiếu giá trị → `LoiKiem::ThamSo`.
pub fn tach(args: &[String]) -> Result<ThamSo, LoiKiem> {
    let mut ts = ThamSo::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].strip_prefix("--") {
            Some(k) if CO_BAT.contains(&k) => ts.bat.push(k.to_string()),
            Some(k) => {
                let v = args.get(i + 1).ok_or_else(|| LoiKiem::ThamSo(format!("--{k} thiếu giá trị")))?;
                ts.co.push((k.to_string(), v.clone()));
                i += 1;
            }
            None => ts.vi_tri.push(args[i].clone()),
        }
        i += 1;
    }
    Ok(ts)
}

/// Gốc `xuong/`: `--goc`, rồi biến `XUONG_GOC`, rồi `.`.
fn goc(ts: &ThamSo) -> PathBuf {
    ts.lay("goc").map(PathBuf::from).or_else(|| std::env::var_os("XUONG_GOC").map(PathBuf::from)).unwrap_or_else(|| ".".into())
}

/// Đổi lỗi thành mã thoát (in stderr).
fn bao_loi(e: LoiKiem) -> i32 {
    eprintln!("xuong-kiem: {e}");
    2
}

/// Điểm vào của bin: `args` không gồm tên chương trình. Trả mã thoát.
pub fn chay(args: Vec<String>) -> i32 {
    let Some((lenh, con_lai)) = args.split_first() else {
        print!("{TRO_GIUP}");
        return 2;
    };
    if lenh == "-h" || lenh == "--help" {
        print!("{TRO_GIUP}");
        return 0;
    }
    let ts = match tach(con_lai) {
        Ok(t) => t,
        Err(e) => return bao_loi(e),
    };
    let g = goc(&ts);
    let kq = match lenh.as_str() {
        "cong" => lenh_cong(&ts, &g),
        "anh" => lenh_anh(&ts),
        "chup" => lenh_chup(&ts),
        "do" => lenh_do(&ts, &g),
        "co" => lenh_co(&ts, &g),
        "vang-cu" => dap_an::vang_cu(&g).map(|ds| {
            print!("{}", dap_an::in_ca_cu(&ds));
            i32::from(!ds.is_empty())
        }),
        "bien-ban" => lenh_bien_ban(&ts, &g),
        "doi-chieu" => lenh_doi_chieu(&ts, &g),
        khac => Err(LoiKiem::ThamSo(format!("lệnh lạ '{khac}' (xem xuong-kiem --help)"))),
    };
    kq.unwrap_or_else(bao_loi)
}

fn lenh_cong(ts: &ThamSo, g: &Path) -> Result<i32, LoiKiem> {
    let tep = cong::loc_tang(cong::doc_thu_muc(&g.join("kiem").join("cong"))?, ts.lay("tang").unwrap_or("tat-ca"))?;
    let loc = LocCong { mien: ts.lay("mien").map(String::from), muc: ts.lay("muc").map(String::from) };
    let kq = cong::chay_tat_ca(&tep, &loc, g);
    if ts.co_bat("json") {
        println!("{}", bang::json(&kq));
    } else {
        print!("{}", bang::in_bang(&kq));
    }
    Ok(bang::ma_thoat(&kq))
}

fn hai_vi_tri<'a>(ts: &'a ThamSo, lenh: &str) -> Result<(&'a str, &'a str), LoiKiem> {
    match ts.vi_tri.as_slice() {
        [a, b] => Ok((a, b)),
        _ => Err(LoiKiem::ThamSo(format!("{lenh} cần đúng 2 tham số vị trí"))),
    }
}

fn lenh_anh(ts: &ThamSo) -> Result<i32, LoiKiem> {
    let (chuan, moi) = hai_vi_tri(ts, "anh")?;
    let kq = chup::so_thu_muc(Path::new(chuan), Path::new(moi))?;
    for a in &kq {
        println!("{}  lệch {:.4}%  PSNR {:.2} dB  {}", a.ten, a.ti_le_lech * 100.0, a.psnr_db, if a.dat { "ĐẠT" } else { "TRƯỢT" });
    }
    Ok(i32::from(kq.iter().any(|a| !a.dat)))
}

fn lenh_chup(ts: &ThamSo) -> Result<i32, LoiKiem> {
    let (glb, ra) = hai_vi_tri(ts, "chup")?;
    chup::chup(Path::new(glb), Path::new(ra), &TuyChonChup::default())?;
    Ok(0)
}

fn lenh_do(ts: &ThamSo, g: &Path) -> Result<i32, LoiKiem> {
    let tep = ts.vi_tri.first().ok_or_else(|| LoiKiem::ThamSo("do cần đường dẫn tệp bài đo".into()))?;
    let mut truot = false;
    for bai in do_hn::doc_tep(Path::new(tep))? {
        let kq = do_hn::do_lenh(&bai, g)?;
        println!("{}", do_hn::json(&bai.ten, &kq));
        truot |= !kq.dat;
    }
    Ok(i32::from(truot))
}

fn lenh_co(ts: &ThamSo, g: &Path) -> Result<i32, LoiKiem> {
    let thu_muc = ts.vi_tri.first().map(PathBuf::from).unwrap_or_else(|| g.join("crates"));
    let ds = co_file::quet(&thu_muc)?;
    print!("{}", co_file::in_loi(&ds));
    Ok(i32::from(ds.iter().any(|l| l.muc == crate::kieu::MucCo::Loi)))
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn tach_tham_so() {
        let a: Vec<String> = ["x", "--mien", "kiem", "--json", "y"].iter().map(|s| s.to_string()).collect();
        let ts = tach(&a).unwrap();
        assert_eq!(ts.vi_tri, ["x", "y"]);
        assert_eq!(ts.lay("mien"), Some("kiem"));
        assert!(ts.co_bat("json"));
        assert!(tach(&["--muc".to_string()]).is_err());
    }

    #[test]
    fn lenh_la_va_rong_ma_2() {
        assert_eq!(chay(vec![]), 2);
        assert_eq!(chay(vec!["khong-co".into()]), 2);
        assert_eq!(chay(vec!["--help".into()]), 0);
    }
}
