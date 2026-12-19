//! Nạp golden: tìm thư mục gốc, bỏ qua khi thiếu file, kiểm `_dinh_dang` / `_phien_ban` / `_truc`.
//!
//! Thư mục gốc = biến môi trường `XUONG_VANG` nếu có, không thì `xuong/vang` (tính từ crate này).
//! File: `<gốc>/<mien>/<ca>.npz`. Thiếu file → `Ok(None)` + một dòng stderr `BỎ QUA: thiếu golden …`;
//! nếu `XUONG_VANG_BAT_BUOC=1` thì thiếu file → `Err(LoiVang::ThieuFile)`.

use std::path::{Path, PathBuf};

use xuong_npz::npz::Npz;

use crate::kieu::{LoiVang, Vang};

/// Giá trị `_dinh_dang` hợp lệ.
pub const DINH_DANG: &str = "xuong.vang";
/// Giá trị `_phien_ban` hợp lệ.
pub const PHIEN_BAN: i64 = 1;
/// Giá trị `_truc` hợp lệ.
pub const TRUC_HOP_LE: [&str; 2] = ["gltf", "py"];

/// Thư mục gốc golden: `$XUONG_VANG`, không thì `<xuong-vang>/../../vang` (tức `xuong/vang`).
pub fn thu_muc_goc() -> PathBuf {
    match std::env::var_os("XUONG_VANG") {
        Some(p) if !p.is_empty() => PathBuf::from(p),
        _ => Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("vang"),
    }
}

/// `XUONG_VANG_BAT_BUOC=1` (đọc biến môi trường).
pub fn bat_buoc_tu_moi_truong() -> bool {
    std::env::var("XUONG_VANG_BAT_BUOC").is_ok_and(|v| v.trim() == "1")
}

/// Đường dẫn `<goc>/<mien>/<ca>.npz`.
pub fn duong_dan(goc: &Path, mien: &str, ca: &str) -> PathBuf {
    goc.join(mien).join(format!("{ca}.npz"))
}

/// Nạp `<thu_muc_goc()>/<mien>/<ca>.npz`; thiếu file → `None` (hoặc lỗi nếu bắt buộc theo biến môi trường).
pub fn nap(mien: &str, ca: &str) -> Result<Option<Vang>, LoiVang> {
    nap_voi(&thu_muc_goc(), mien, ca, bat_buoc_tu_moi_truong())
}

/// Như [`nap`] nhưng gốc do người gọi đưa (vẫn đọc `XUONG_VANG_BAT_BUOC`).
pub fn nap_tu(goc: &Path, mien: &str, ca: &str) -> Result<Option<Vang>, LoiVang> {
    nap_voi(goc, mien, ca, bat_buoc_tu_moi_truong())
}

/// Bản thuần tham số (không đọc biến môi trường) — dùng trong test chạy song song.
pub fn nap_voi(goc: &Path, mien: &str, ca: &str, bat_buoc: bool) -> Result<Option<Vang>, LoiVang> {
    let p = duong_dan(goc, mien, ca);
    if !p.is_file() {
        if bat_buoc {
            return Err(LoiVang::ThieuFile(p));
        }
        eprintln!("BỎ QUA: thiếu golden {mien}/{ca} ({})", p.display());
        return Ok(None);
    }
    Vang::mo(&p).map(Some)
}

impl Vang {
    /// Mở một file golden theo đường dẫn (thiếu file → lỗi, không bỏ qua).
    pub fn mo(p: &Path) -> Result<Self, LoiVang> {
        let b = std::fs::read(p)
            .map_err(|e| LoiVang::Npz(p.display().to_string(), xuong_npz::kieu::LoiNpz::Io(p.display().to_string(), e)))?;
        Self::tu_bytes(b).map_err(|e| match e {
            LoiVang::Npz(ng, l) => LoiVang::Npz(format!("{} ({ng})", p.display()), l),
            LoiVang::DinhDang(m) => LoiVang::DinhDang(format!("{}: {m}", p.display())),
            khac => khac,
        })
    }

    /// Nạp golden từ byte npz (giải mã mọi khoá ngay), kiểm định dạng.
    pub fn tu_bytes(b: Vec<u8>) -> Result<Self, LoiVang> {
        let mut z = Npz::tu_bytes(b).map_err(|e| LoiVang::Npz("mở npz".into(), e))?;
        let mut mang = Vec::new();
        for k in z.khoa() {
            let m = z.doc(&k).map_err(|e| LoiVang::Npz(format!("khoá '{k}'"), e))?;
            mang.push((k, m));
        }
        let mut v = Vang { truc: String::new(), mo_ta: String::new(), mang };
        v.kiem_dau()?;
        Ok(v)
    }

    /// Kiểm 4 khoá đầu file và điền `truc`, `mo_ta`.
    fn kiem_dau(&mut self) -> Result<(), LoiVang> {
        let mot_chuoi = |v: &Vang, k: &str| -> Result<String, LoiVang> {
            let m = v.mang(k).map_err(|_| LoiVang::DinhDang(format!("thiếu khoá '{k}'")))?;
            m.mot_chuoi().map_err(|e| LoiVang::DinhDang(format!("khoá '{k}': {e}")))
        };
        let dd = mot_chuoi(self, "_dinh_dang")?;
        if dd != DINH_DANG {
            return Err(LoiVang::DinhDang(format!("_dinh_dang = '{dd}', cần '{DINH_DANG}'")));
        }
        let pb = self.mang("_phien_ban").map_err(|_| LoiVang::DinhDang("thiếu khoá '_phien_ban'".into()))?;
        match pb.i64().as_deref() {
            Ok([PHIEN_BAN]) => {}
            Ok(v) => return Err(LoiVang::DinhDang(format!("_phien_ban = {v:?}, cần {PHIEN_BAN}"))),
            Err(e) => return Err(LoiVang::DinhDang(format!("_phien_ban: {e}"))),
        }
        let truc = mot_chuoi(self, "_truc")?;
        if !TRUC_HOP_LE.contains(&truc.as_str()) {
            return Err(LoiVang::DinhDang(format!("_truc = '{truc}', cần một trong {TRUC_HOP_LE:?}")));
        }
        self.mo_ta = mot_chuoi(self, "_mo_ta")?;
        self.truc = truc;
        Ok(())
    }
}
