//! Mở tệp bất kỳ từ giao diện (G1): nút "Mở…" (`LenhXem::MoTep`), kéo thả tệp vào cửa sổ; định tuyến theo đuôi
//! (`.xuong.json` → `mo`; `.npz` → `ghep::nguon_tu_tep` nền; `.glb/.vrm` → `ghep::nguon_glb::nguon_tu_glb` nền) và
//! thay nguồn của app (`doi_nguon`). Việc nặng chạy ở luồng riêng, kết quả nhận ở `nhan_mo_nen` (mỗi khung, không chặn).
use crate::ghep::{self, nguon_glb};
use crate::hop_thoai::{self, HopTep};
use crate::kieu::{LoiApp, TangId};
use crate::kieu_ghep::NguonGhep;
use crate::lich_su::LichSu;
use crate::tho::Tho;
use crate::ung_dung::UngDungXuong;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

type KqHop = Result<Option<PathBuf>, String>;
type KqNap = (PathBuf, Result<NguonGhep, String>);

/// Việc mở tệp đang chạy nền (hộp thoại / nạp nguồn). App dựng bằng `Default`.
#[derive(Default)]
pub struct MoNen {
    hop: Option<Receiver<KqHop>>,
    nap: Option<Receiver<KqNap>>,
}

impl MoNen {
    /// Còn việc mở tệp đang chạy (hộp thoại đang hiện hoặc đang nạp nguồn).
    pub fn dang_ban(&self) -> bool {
        self.hop.is_some() || self.nap.is_some()
    }
}

impl UngDungXuong {
    fn bao_loi_mo(&mut self, tep: &Path, noi_dung: String) {
        xuong_nhat_ky::buoc!("tep", "mở {} KHÔNG được: {noi_dung}", tep.display());
        self.nhat_ky.ghi(&LoiApp::Tep { duong: tep.display().to_string(), noi_dung });
    }

    /// Nút "Mở…": hỏi tệp bằng `hop_thoai::hoi(HopTep::Mo)` khi `hoi_duong`; không thì lỗi dễ hiểu.
    pub fn bam_mo(&mut self) {
        if !self.hoi_duong {
            self.bao_loi_mo(Path::new("Mở…"), "Chế độ này không bật hộp chọn tệp; hãy kéo thả tệp vào cửa sổ.".into());
        } else if self.mo_nen.hop.is_none() {
            xuong_nhat_ky::buoc!("tep", "Mở…: mở hộp chọn tệp");
            self.mo_nen.hop = Some(hop_thoai::hoi(HopTep::Mo));
        }
    }

    /// Mở `tep` theo đuôi (nạp nguồn ở luồng nền; kết quả nhận ở `nhan_mo_nen`).
    pub fn mo_tep_bat_ky(&mut self, tep: &Path) {
        let ten = tep.file_name().map(|t| t.to_string_lossy().to_lowercase()).unwrap_or_default();
        if nguon_glb::ten_bi_chan(tep) {
            return self.bao_loi_mo(tep, "Không mở tệp này: tên tệp nằm trong danh sách bị chặn.".into());
        }
        if self.mo_nen.nap.is_some() {
            return self.bao_loi_mo(tep, "Đang mở một tệp khác, chờ xong rồi thử lại.".into());
        }
        if ten.ends_with(crate::tep::DUOI) {
            let _ = self.mo(tep); // lỗi đã vào bảng lỗi
            return;
        }
        let la_npz = ten.ends_with(".npz");
        if !la_npz && !ten.ends_with(".glb") && !ten.ends_with(".vrm") {
            return self.bao_loi_mo(tep, "Chỉ mở được tệp .npz, .xuong.json, .glb hoặc .vrm.".into());
        }
        xuong_nhat_ky::buoc!("tep", "mở nguồn {} ({} byte, {}) ở luồng nền", tep.display(), crate::nhat_ky_app::co_tep(tep), if la_npz { "npz" } else { "glb/vrm" });
        let (tx, rx) = channel();
        let p = tep.to_path_buf();
        let mo = std::thread::Builder::new().name("xuong-mo-tep".into()).spawn(move || {
            let t0 = std::time::Instant::now();
            let kq = if la_npz { ghep::nguon_tu_tep(&p) } else { nguon_glb::nguon_tu_glb(&p, &ghep::goc_du_an()) };
            xuong_nhat_ky::buoc!("tep", "nạp nguồn {}: {:.0} ms, {}", p.display(), t0.elapsed().as_secs_f64() * 1e3, kq.as_ref().map_or_else(|e| format!("LỖI: {e}"), |_| "xong".into()));
            let _ = tx.send((p, kq));
        });
        match mo {
            Ok(_) => self.mo_nen.nap = Some(rx),
            Err(e) => self.bao_loi_mo(tep, format!("Không tạo được luồng mở tệp: {e}")),
        }
    }

    /// Thay nguồn của app (tầng, danh mục, dự án mới, lịch sử mới); thế hệ đồ thị tiếp tục tăng.
    pub fn doi_nguon(&mut self, mut n: NguonGhep) {
        self.cong_cu.nguon_da_doi();
        self.so_lan_mo += 1;
        self.du_an = std::mem::take(&mut n.du_an); // trước `noi_goi`: tóc chép theo ghi đè của dự án MỚI
        self.noi_goi(&n); // kho tóc/đồ của nguồn mới theo kho gói của app (trước khi đọc danh mục)
        let mut xem = ghep::danh_muc(&n);
        if xuong_nhat_ky::dang_bat() {
            let ly = crate::nhat_ky_nguon::lay_ly_do("đổi nguồn");
            crate::nhat_ky_nguon::nguon(&format!("{ly}; bỏ lịch sử hoàn tác ({} bước)", self.lich_su.so_buoc_lui()), &self.xem.thong_tin.tep, &n, &xem);
            crate::nhat_ky_app::ly_do(|| format!("đổi nguồn ({ly})"));
        }
        xem.thu_vien = std::mem::take(&mut self.xem.thu_vien);
        self.thanh_khong_doi_xuong = ghep::than::thanh_khong_doi_xuong(n.may_nguoi.as_ref());
        let may = ghep::tat_ca_voi(n);
        self.co_may = [false; 9];
        may.iter().for_each(|m| self.co_may[m.tang() as usize] = true);
        self.tho = Tho::moi(may); // thợ cũ tự thoát khi hết việc đang chạy
        self.xem = crate::kieu::XemBoCuc { goc_nhin: std::mem::take(&mut self.xem.goc_nhin), ..xem }; // đèn theo kho gói
        self.kho.clear();
        self.cho_ve.clear();
        self.bi_loi.clear();
        self.dang_bay = None;
        self.da_gui = None;
        self.chon_xuong = None;
        self.lich_su = LichSu::moi();
        self.duong_du_an = None;
        if let Some(tl) = &mut self.tu_luu {
            tl.dat_da_luu(&self.du_an);
        }
        self.tham_so_nguon_moi(); // đèn theo dự án mới + đổ lại thanh tham số của `xem` vừa dựng
        self.do_thi.danh_dau_tang(TangId::Than);
        self.gui_tho();
    }

    /// Nhận kết quả hộp thoại / nạp nền (không chặn). Gọi mỗi khung.
    pub fn nhan_mo_nen(&mut self) {
        if let Some(rx) = &self.mo_nen.hop {
            match rx.try_recv() {
                Err(TryRecvError::Empty) => {}
                Ok(Ok(Some(p))) => {
                    self.mo_nen.hop = None;
                    self.mo_tep_bat_ky(&p);
                }
                Ok(Err(e)) => {
                    self.mo_nen.hop = None;
                    self.bao_loi_mo(Path::new("Mở…"), e);
                }
                _ => self.mo_nen.hop = None, // huỷ hoặc luồng đã thoát
            }
        }
        let Some(rx) = &self.mo_nen.nap else { return };
        match rx.try_recv() {
            Err(TryRecvError::Empty) => {}
            Ok((p, Ok(n))) => {
                self.mo_nen.nap = None;
                crate::nhat_ky_nguon::dat_ly_do(|| format!("mở tệp {}", p.display()));
                self.doi_nguon(n);
            }
            Ok((p, Err(e))) => {
                self.mo_nen.nap = None;
                self.bao_loi_mo(&p, e);
            }
            Err(TryRecvError::Disconnected) => {
                self.mo_nen.nap = None;
                self.bao_loi_mo(Path::new("tệp"), "Việc mở tệp bị ngắt giữa chừng.".into());
            }
        }
    }

    /// Tệp kéo thả vào cửa sổ (`raw.dropped_files`) → `mo_tep_bat_ky` (chỉ tệp đầu tiên). Gọi đầu `giao_dien`.
    pub fn nhan_tha_tep(&mut self, ctx: &egui::Context) {
        let tep = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).next());
        if let Some(p) = tep {
            self.mo_tep_bat_ky(&p);
        }
    }
}
