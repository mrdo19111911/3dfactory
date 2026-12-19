//! Thẻ Công cụ (chặng C2): nạp plugin ngoài, chạy một lệnh trên nhân vật đang xem ở luồng nền, nhận kết quả mỗi khung.
//! - `nap`: tìm plugin trong thư mục, lọc lệnh hiện được (D27);
//! - `luot`: một lượt chạy nền (xuất GLB → `chay_huy` → đọc lưới ra).
//! `CongCu` giữ bản `XemCongCu` gốc; mỗi khung chép sang `xem.cong_cu` nếu khác (vì `doi_nguon` dựng lại `xem`).
mod luot;
pub mod muon_mau;
mod nap;

use crate::kieu::LoiApp;
use crate::ung_dung::UngDungXuong;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::mpsc::TryRecvError;
use std::time::{Duration, Instant};
use xuong_bang::kieu::{KetQuaCongCuXem, XemCongCu};

/// Hạn chờ luồng nền báo về khi huỷ lúc thoát (để kịp giết cây tiến trình con).
pub const HAN_HUY_KHI_THOAT: Duration = Duration::from_secs(3);

/// Dòng mở đầu `van_ban` khi có lưới về nhưng nhân vật đã đổi trong lúc chờ.
pub const DA_DOI_NHAN_VAT: &str = "Nhân vật đã đổi trong lúc công cụ chạy nên không tự thay. Mở tệp kết quả bằng Mở tệp.";

/// Các plugin đã nạp + lần chạy đang dở. `Default` = không plugin nào (test).
#[derive(Default)]
pub struct CongCu {
    /// Lệnh hiện được (xếp theo `dung`), kèm plugin của nó.
    lenh: Vec<nap::MucLenh>,
    /// `<gốc dự án>/xuong/xuong_ra/cong_cu/` (test: thư mục tạm).
    thu_muc_ra: PathBuf,
    /// Lỗi nạp plugin chưa ghi nhật ký (ghi MỘT dòng ở lần `nhan_cong_cu` đầu).
    loi_nap: Option<(PathBuf, String)>,
    /// Bản gốc của `xem.cong_cu`.
    xem: XemCongCu,
    /// Lượt đang chạy (một lúc một lượt).
    luot: Option<luot::Luot>,
}

impl CongCu {
    /// Nạp plugin; `bien` = giá trị `XUONG_PLUGINS` (chỉ `dung_app` gọi). Không có thư mục ⇒ rỗng, không lỗi.
    pub fn mo(bien: Option<PathBuf>) -> Self {
        let bien = bien.map(|p| p.to_string_lossy().into_owned());
        let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from));
        let hien_tai = std::env::current_dir().unwrap_or_default();
        let thu_muc = xuong_tien_trinh::tim_plugins(None, bien.as_deref(), exe.as_deref(), &hien_tai);
        Self::mo_tai(&thu_muc, crate::ghep::goc_du_an().join("xuong").join("xuong_ra").join("cong_cu"))
    }

    /// Nạp plugin từ đúng `thu_muc_plugin`, tệp ra ghi vào `thu_muc_ra` (test dùng thư mục tạm).
    pub fn mo_tai(thu_muc_plugin: &Path, thu_muc_ra: PathBuf) -> Self {
        let (lenh, loi) = nap::nap(thu_muc_plugin);
        let ds = lenh.iter().map(|m| m.xem.clone()).collect();
        CongCu { lenh, thu_muc_ra, loi_nap: loi.map(|t| (thu_muc_plugin.to_path_buf(), t)), xem: XemCongCu { ds, ..Default::default() }, luot: None }
    }

    /// Đang có lượt chạy.
    pub fn dang_chay(&self) -> bool {
        self.luot.is_some()
    }

    /// `doi_nguon` gọi: lượt đang chạy (nếu có) sẽ không tự thay nhân vật khi xong. `pub` để test gọi được.
    pub fn nguon_da_doi(&mut self) {
        if let Some(l) = &mut self.luot {
            l.nguon_doi = true;
        }
    }

    /// Thoát app: huỷ lượt đang chạy rồi chờ luồng nền báo về tối đa `han` (luồng nền giết cây tiến trình con).
    pub fn huy_va_cho(&mut self, han: Duration) {
        if let Some(l) = self.luot.take() {
            l.huy.store(true, Ordering::Relaxed);
            let _ = l.nhan.recv_timeout(han);
        }
    }
}

impl Drop for CongCu {
    fn drop(&mut self) {
        self.huy_va_cho(HAN_HUY_KHI_THOAT);
    }
}

impl UngDungXuong {
    /// Bấm "Chạy" (`LenhXem::ChayCongCu`): đang có công cụ chạy thì bỏ qua.
    pub(crate) fn chay_cong_cu(&mut self, dung: &str, tham_so: &[(String, String)]) {
        if self.cong_cu.luot.is_some() {
            xuong_nhat_ky::buoc!("cong_cu", "bấm Chạy {dung}: BỎ QUA vì đang có công cụ chạy");
            return;
        }
        let kq = self.bat_dau_cong_cu(dung, tham_so);
        if let Err((loi, _)) = &kq {
            xuong_nhat_ky::buoc!("cong_cu", "bấm Chạy {dung} tham số {tham_so:?}: KHÔNG bắt đầu được: {loi}");
        }
        let cc = &mut self.cong_cu;
        match kq {
            Ok(l) => {
                cc.xem.dang_chay = Some(dung.to_string());
                cc.xem.ket_qua = None;
                cc.luot = Some(l);
            }
            Err((loi, ghi)) => {
                if ghi {
                    self.nhat_ky.ghi(&LoiApp::Tep { duong: format!("công cụ {dung}"), noi_dung: loi.clone() });
                }
                self.cong_cu.xem.ket_qua = Some(KetQuaCongCuXem { dung: dung.into(), loi: Some(loi), ..Default::default() });
            }
        }
        self.dong_bo_xem_cong_cu();
    }

    /// Kiểm (lệnh, tham số, nhân vật) rồi khởi động luồng nền. Lỗi: (lời báo, có ghi nhật ký không).
    fn bat_dau_cong_cu(&self, dung: &str, tham_so: &[(String, String)]) -> Result<luot::Luot, (String, bool)> {
        let m = self.cong_cu.lenh.iter().find(|m| m.xem.dung == dung).ok_or_else(|| (format!("không tìm thấy công cụ `{dung}`"), false))?;
        let ts = luot::kiem_tham_so(m, tham_so).map_err(|t| (t, false))?;
        let (nv, _, _) = self.du_lieu_xuat_kem().map_err(|t| (format!("chưa có nhân vật để chạy công cụ: {t}"), false))?;
        let yc = luot::lap_yeu_cau(m, ts, &self.cong_cu.thu_muc_ra).map_err(|t| (t, true))?;
        luot::bat_dau(m, yc, nv, self.du_an.clone()).map_err(|t| (t, true))
    }

    /// Bấm "Huỷ" (`LenhXem::HuyCongCu`): bật cờ huỷ của lượt đang chạy (không có lượt nào ⇒ không làm gì).
    pub(crate) fn huy_cong_cu(&mut self) {
        if let Some(l) = &self.cong_cu.luot {
            xuong_nhat_ky::buoc!("cong_cu", "bấm Huỷ {}", l.dung);
            l.huy.store(true, Ordering::Relaxed);
        }
    }

    /// Mỗi khung: nhận kết quả từ luồng nền (lưới ⇒ thay nhân vật; luôn đổ `xem.cong_cu`).
    pub(crate) fn nhan_cong_cu(&mut self) {
        if let Some((duong, noi_dung)) = self.cong_cu.loi_nap.take() {
            self.nhat_ky.ghi(&LoiApp::Tep { duong: duong.display().to_string(), noi_dung });
        }
        if let Some(l) = &self.cong_cu.luot {
            let kq = match l.nhan.try_recv() {
                Ok(kq) => kq,
                Err(TryRecvError::Empty) => return self.dong_bo_xem_cong_cu(),
                Err(TryRecvError::Disconnected) => luot::KqLuot::loi("luồng công cụ dừng đột ngột".into()),
            };
            let l = self.cong_cu.luot.take().expect("vừa có lượt");
            self.cong_cu.xem.dang_chay = None;
            self.nhan_ket_qua_cong_cu(l, kq);
        }
        self.dong_bo_xem_cong_cu();
    }

    /// Đổ kết quả một lượt: lưới mới ⇒ `doi_nguon` (D26) nếu nhân vật không đổi trong lúc chờ; lỗi ⇒ nhật ký (trừ khi bị huỷ).
    /// Lượt đã lấy khỏi `CongCu` nên `nguon_da_doi` trong `doi_nguon` dưới đây không đụng tới nó.
    fn nhan_ket_qua_cong_cu(&mut self, l: luot::Luot, mut kq: luot::KqLuot) {
        if l.huy.load(Ordering::Relaxed) {
            (kq.huy, kq.nguon) = (true, None); // bấm Huỷ sau khi plugin đã thoát: vẫn là huỷ
        }
        let loi = if kq.huy {
            Some(xuong_tien_trinh::DA_HUY.to_string())
        } else if let Some(t) = kq.loi {
            self.nhat_ky.ghi(&LoiApp::Tep { duong: format!("công cụ {}", l.dung), noi_dung: t.clone() });
            Some(t)
        } else {
            None
        };
        let ra = kq.nguon.as_ref().map(|n| n.mo_ta.as_str());
        ghi_ket_thuc(&l.dung, (kq.giay, &kq.tep, &kq.van_ban), ra, loi.as_deref(), l.nguon_doi || l.du_an != self.du_an);
        if let Some(n) = kq.nguon {
            if l.nguon_doi || l.du_an != self.du_an {
                kq.van_ban = format!("{DA_DOI_NHAN_VAT}\n{}", kq.van_ban);
            } else {
                crate::nhat_ky_nguon::dat_ly_do(|| format!("THAY nhân vật bằng kết quả công cụ {} (D26)", l.dung));
                self.doi_nguon(n);
                kq.van_ban = luot::ghep_dong_mau(kq.dong_mau.take(), true, kq.van_ban);
            }
        }
        self.cong_cu.xem.ket_qua = Some(KetQuaCongCuXem { dung: l.dung, loi, tep: kq.tep, van_ban: kq.van_ban, giay: kq.giay });
    }

    /// Chép bản gốc sang `xem.cong_cu` khi khác (chỉ so sánh, không dựng lại).
    fn dong_bo_xem_cong_cu(&mut self) {
        if self.xem.cong_cu != self.cong_cu.xem {
            self.xem.cong_cu = self.cong_cu.xem.clone();
        }
    }

    /// CHỈ cho test: gọi `nhan_cong_cu` tới khi không còn lượt chạy, tối đa `han`. true = đã xong.
    pub fn cho_cong_cu_xong(&mut self, han: Duration) -> bool {
        let het = Instant::now() + han;
        loop {
            self.nhan_cong_cu();
            if !self.cong_cu.dang_chay() {
                return true;
            }
            if Instant::now() >= het {
                return false;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

/// Nhật ký kết thúc một lượt công cụ: giây, kết quả, tệp ra + kích thước, 20 dòng cuối, có thay nhân vật không.
fn ghi_ket_thuc(dung: &str, (giay, tep, van_ban): (f32, &[String], &str), ra: Option<&str>, loi: Option<&str>, da_doi: bool) {
    if !xuong_nhat_ky::dang_bat() {
        return;
    }
    let tep: Vec<String> = tep.iter().map(|t| format!("{t} ({} byte)", crate::nhat_ky_app::co_tep(std::path::Path::new(t)))).collect();
    let thay = match (ra, da_doi) {
        (None, _) => "không có lưới ra → KHÔNG thay nhân vật".to_string(),
        (Some(_), true) => "có lưới ra nhưng nhân vật đã đổi lúc chờ → KHÔNG thay".to_string(),
        (Some(n), false) => format!("có lưới ra → THAY nhân vật bằng {n}"),
    };
    xuong_nhat_ky::buoc!(
        "cong_cu",
        "kết thúc {dung}: {:.2} s, {}; tệp ra {tep:?}; {thay}; 20 dòng cuối: {}",
        giay,
        loi.map_or_else(|| "xong".to_string(), |t| format!("LỖI: {t}")),
        crate::nhat_ky_app::dong_cuoi(van_ban, 20)
    );
}
