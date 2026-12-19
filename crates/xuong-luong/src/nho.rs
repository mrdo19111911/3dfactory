//! Băm FNV-1a 64 bit và bộ nhớ đệm của từng bước (`khoa.txt` + `van_ban.txt` trong thư mục nháp của bước).

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use xuong_loi::Loi;

const TEP_KHOA: &str = "khoa.txt";
const TEP_VAN_BAN: &str = "van_ban.txt";

/// Bộ băm FNV-1a 64 bit.
pub(crate) struct Bam(u64);

impl Bam {
    pub(crate) fn moi() -> Self {
        Bam(0xcbf2_9ce4_8422_2325)
    }

    pub(crate) fn them(&mut self, du_lieu: &[u8]) {
        for &b in du_lieu {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    /// Thêm một mục chữ kèm độ dài, để ("ab","c") khác ("a","bc").
    pub(crate) fn muc(&mut self, chu: &str) {
        self.them(&(chu.len() as u64).to_le_bytes());
        self.them(chu.as_bytes());
    }

    pub(crate) fn so(&self) -> u64 {
        self.0
    }
}

/// Băm NỘI DUNG một file (đọc từng khối, không nạp cả file vào RAM).
pub(crate) fn bam_tep(tep: &Path) -> Result<u64, Loi> {
    let loi = |e: std::io::Error| Loi::Dia(format!("đọc {}: {e}", tep.display()));
    let mut f = fs::File::open(tep).map_err(loi)?;
    let mut bam = Bam::moi();
    let mut khoi = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut khoi).map_err(loi)?;
        if n == 0 {
            return Ok(bam.so());
        }
        bam.them(&khoi[..n]);
    }
}

/// Những thứ quyết định kết quả của một bước.
pub(crate) struct DauVaoKhoa<'a> {
    pub dung: &'a str,
    /// tham số đã thế biến (kể cả giá trị mặc định của lệnh)
    pub tham_so: &'a BTreeMap<String, String>,
    /// cổng vào → file vào (băm theo nội dung)
    pub vao: &'a BTreeMap<String, PathBuf>,
    /// cổng ra → tên file ra (tương đối so với thư mục kết quả)
    pub ten_ra: &'a BTreeMap<String, String>,
}

/// Khoá của bước, dạng 16 chữ số hex.
pub(crate) fn tinh_khoa(dv: &DauVaoKhoa) -> Result<String, Loi> {
    let mut bam = Bam::moi();
    bam.muc(dv.dung);
    bam.muc("tham_so");
    for (k, v) in dv.tham_so {
        bam.muc(k);
        bam.muc(v);
    }
    bam.muc("vao");
    for (cong, tep) in dv.vao {
        bam.muc(cong);
        bam.them(&bam_tep(tep)?.to_le_bytes());
    }
    bam.muc("ra");
    for (cong, ten) in dv.ten_ra {
        bam.muc(cong);
        bam.muc(ten);
    }
    Ok(format!("{:016x}", bam.so()))
}

/// Nếu khoá đã lưu trùng `khoa` và mọi file ra còn đó thì trả văn bản đã lưu; không thì `None`.
pub(crate) fn doc_nho(nhap: &Path, khoa: &str, ra: &BTreeMap<String, PathBuf>) -> Option<String> {
    let cu = fs::read_to_string(nhap.join(TEP_KHOA)).ok()?;
    if cu.trim() != khoa || !ra.values().all(|p| p.is_file()) {
        return None;
    }
    fs::read_to_string(nhap.join(TEP_VAN_BAN)).ok()
}

/// Bỏ khoá cũ TRƯỚC khi chạy lại, để một lần chạy hỏng giữa chừng không bị coi là còn dùng được.
pub(crate) fn bo_khoa(nhap: &Path) -> Result<(), Loi> {
    match fs::remove_file(nhap.join(TEP_KHOA)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(Loi::Dia(format!("xoá khoá cũ trong {}: {e}", nhap.display()))),
    }
}

/// Ghi văn bản rồi mới ghi khoá (khoá có mặt nghĩa là mọi thứ đã ghi xong).
pub(crate) fn ghi_nho(nhap: &Path, khoa: &str, van_ban: &str) -> Result<(), Loi> {
    let loi = |e: std::io::Error| Loi::Dia(format!("ghi bộ nhớ đệm vào {}: {e}", nhap.display()));
    fs::write(nhap.join(TEP_VAN_BAN), van_ban).map_err(loi)?;
    fs::write(nhap.join(TEP_KHOA), khoa).map_err(loi)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn fnv_dung_gia_tri_chuan() {
        let bam = |s: &str| {
            let mut b = Bam::moi();
            b.them(s.as_bytes());
            b.so()
        };
        assert_eq!(bam(""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(bam("a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(bam("foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn muc_co_do_dai() {
        let hai = |a: &str, b: &str| {
            let mut x = Bam::moi();
            x.muc(a);
            x.muc(b);
            x.so()
        };
        assert_ne!(hai("ab", "c"), hai("a", "bc"));
    }
}
