//! Lõi KHÔNG toàn cục: định dạng dòng, đẩy từng dòng, gộp dòng lặp, sang tệp kế khi đầy.
use std::collections::BTreeMap;
use std::io::Write;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// Ngưỡng mặc định của một tệp log (20 MB).
pub const NGUONG_MAC_DINH: u64 = 20 * 1024 * 1024;

/// Hàm mở phần kế: nhận số phần (2, 3, …) → (nơi ghi mới, tên để ghi vào dòng "đầy").
pub type TaoTiep<W> = Box<dyn FnMut(u32) -> std::io::Result<(W, String)> + Send>;

/// Sổ ghi trên một `Write` bất kỳ. Mỗi dòng: `<epoch>.<mili> +<giây từ lúc mở> [<nhóm>] <nội dung>`.
pub struct SoGhi<W: Write> {
    ghi: W,
    ten: String,
    bat_dau: Instant,
    so_byte: u64,
    nguong: u64,
    phan: u32,
    tao_tiep: Option<TaoTiep<W>>,
    /// Dòng vừa ghi (nhóm, nội dung) và số lần nó lặp lại sau đó (chưa ghi ra).
    truoc: Option<(String, String)>,
    so_lap: u64,
    /// Luồng gọn: tên luồng → (khoá, số lần bị nén, nhóm, nội dung lần cuối).
    gon: BTreeMap<String, (String, u64, String, String)>,
}

impl<W: Write> SoGhi<W> {
    /// Sổ mới trên `ghi` (tên `ten`), ghi ngay dòng đầu có ngày giờ UTC đọc được.
    /// `tao_tiep = None` → không bao giờ sang tệp kế (ghi tiếp vào `ghi` dù quá ngưỡng).
    pub fn moi(ghi: W, ten: impl Into<String>, nguong: u64, tao_tiep: Option<TaoTiep<W>>) -> Self {
        let mut so = SoGhi {
            ghi,
            ten: ten.into(),
            bat_dau: Instant::now(),
            so_byte: 0,
            nguong,
            phan: 1,
            tao_tiep,
            truoc: None,
            so_lap: 0,
            gon: BTreeMap::new(),
        };
        let nd = format!("mở nhật ký {} (UTC {})", so.ten, ngay_gio_utc(bay_gio().0));
        so.ghi_tho("nhat_ky", &nd);
        so
    }

    /// Tên nơi đang ghi (đổi khi sang tệp kế).
    pub fn ten(&self) -> &str {
        &self.ten
    }

    /// Ghi một dòng. Trùng y hệt dòng trước (cùng nhóm + nội dung) → chỉ đếm; dòng khác tới thì ghi `… lặp lại ×N` trước.
    pub fn ghi(&mut self, nhom: &str, noi_dung: &str) {
        let nd = noi_dung.replace('\r', "\\r").replace('\n', "\\n");
        if let Some((n, c)) = &self.truoc {
            if n == nhom && *c == nd {
                self.so_lap += 1;
                return;
            }
        }
        self.xa_lap();
        self.ghi_tho(nhom, &nd);
        self.truoc = Some((nhom.to_string(), nd));
    }

    /// Ghi GỌN cho việc phát liên tục (kéo thanh, mỗi lượt tính khi phát clip…): trong luồng `luong`, dòng có cùng `khoa`
    /// với dòng trước của luồng đó chỉ được đếm + nhớ nội dung; khi khoá đổi (hoặc `xa_lap`) ghi một dòng
    /// `… ×N lần nữa như trên, lần cuối: <nội dung>` rồi mới ghi dòng mới. Dòng đầu của mỗi khoá luôn ghi.
    pub fn ghi_gon(&mut self, luong: &str, nhom: &str, khoa: &str, noi_dung: &str) {
        if let Some(g) = self.gon.get_mut(luong) {
            if g.0 == khoa {
                g.1 += 1;
                g.3 = noi_dung.to_string();
                return;
            }
        }
        if let Some((_, n, nh, cuoi)) = self.gon.remove(luong) {
            self.xa_gon(n, &nh, &cuoi);
        }
        self.ghi(nhom, noi_dung);
        self.gon.insert(luong.to_string(), (khoa.to_string(), 0, nhom.to_string(), String::new()));
    }

    fn xa_gon(&mut self, n: u64, nhom: &str, cuoi: &str) {
        if n > 0 {
            self.ghi(nhom, &format!("… ×{n} lần nữa như trên, lần cuối: {cuoi}"));
        }
    }

    /// Dòng thường của app (`buoc`): trước hết xả mọi luồng gọn đang đếm (dòng đếm đứng đúng chỗ theo thời gian),
    /// rồi `ghi`.
    pub fn ghi_moc(&mut self, nhom: &str, noi_dung: &str) {
        for (_, (_, n, nh, cuoi)) in std::mem::take(&mut self.gon) {
            self.xa_gon(n, &nh, &cuoi);
        }
        self.ghi(nhom, noi_dung);
    }

    /// Ghi ra mọi số đếm đang chờ (lặp y hệt + luồng gọn). Gọi trước khi đóng app để không mất số đếm.
    pub fn xa_het(&mut self) {
        for (_, (_, n, nh, cuoi)) in std::mem::take(&mut self.gon) {
            self.xa_gon(n, &nh, &cuoi);
        }
        self.xa_lap();
    }

    /// Ghi ra dòng đếm lặp đang chờ (nếu có).
    pub fn xa_lap(&mut self) {
        if self.so_lap > 0 {
            let n = self.truoc.as_ref().map(|t| t.0.clone()).unwrap_or_default();
            let dem = format!("… lặp lại ×{}", self.so_lap);
            self.so_lap = 0;
            self.ghi_tho(&n, &dem);
        }
    }

    /// Ghi thẳng một dòng (đã sạch xuống dòng), đẩy xuống ngay; đầy thì sang tệp kế trước.
    fn ghi_tho(&mut self, nhom: &str, nd: &str) {
        if self.so_byte >= self.nguong && self.tao_tiep.is_some() {
            self.sang_tep_ke();
        }
        let dong = self.dinh_dang(nhom, nd);
        if self.ghi.write_all(dong.as_bytes()).is_ok() {
            let _ = self.ghi.flush();
        }
        self.so_byte += dong.len() as u64;
    }

    /// Ghi dòng "đầy" vào tệp hiện tại rồi chuyển sang phần kế. Mở phần kế lỗi → ghi tiếp tệp cũ (không ngừng ghi).
    fn sang_tep_ke(&mut self) {
        let phan = self.phan + 1;
        let Some(tao) = self.tao_tiep.as_mut() else { return };
        match tao(phan) {
            Ok((moi, ten_moi)) => {
                let dong = self.dinh_dang("nhat_ky", &format!("đầy, ghi tiếp ở {ten_moi}"));
                let _ = self.ghi.write_all(dong.as_bytes());
                let _ = self.ghi.flush();
                let ten_cu = std::mem::replace(&mut self.ten, ten_moi);
                self.ghi = moi;
                self.phan = phan;
                self.so_byte = 0;
                let dong = self.dinh_dang("nhat_ky", &format!("phần {phan}, tiếp từ {ten_cu}"));
                let _ = self.ghi.write_all(dong.as_bytes());
                let _ = self.ghi.flush();
                self.so_byte = dong.len() as u64;
            }
            Err(_) => self.nguong = u64::MAX,
        }
    }

    fn dinh_dang(&self, nhom: &str, nd: &str) -> String {
        let (giay, mili) = bay_gio();
        let tu_luc = self.bat_dau.elapsed().as_secs_f64();
        format!("{giay}.{mili:03} +{tu_luc:.3} [{nhom}] {nd}\n")
    }
}

/// Khoá gọn mặc định: bỏ chữ số (giá trị đổi khi kéo → cùng khoá; tên thanh / tên lệnh khác → khoá khác).
pub fn bo_so(s: &str) -> String {
    s.chars().filter(|c| !c.is_ascii_digit()).collect()
}

/// (giây unix, mili-giây) của lúc này.
fn bay_gio() -> (u64, u32) {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    (t.as_secs(), t.subsec_millis())
}

/// `YYYY-MM-DD hh:mm:ss` UTC tính tay từ giây unix (thuật toán days-from-civil ngược của H. Hinnant).
pub fn ngay_gio_utc(giay: u64) -> String {
    let ngay = (giay / 86_400) as i64;
    let s = giay % 86_400;
    let z = ngay + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}
