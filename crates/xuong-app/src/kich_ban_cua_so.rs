//! Kịch bản trên CỬA SỔ THẬT ngoài màn hình (`XUONG_KICH_BAN=<tệp>` + `XUONG_XEM_NGOAI_MAN_HINH=1`): cửa sổ wgpu
//! thật chạy như thường (luồng chính), kịch bản chạy ở luồng riêng (`kich_ban_buoc`). Sự kiện GIẢ đi vào
//! `egui::RawInput` qua `input_hook` của một plugin egui (không đụng chuột/phím của hệ điều hành); cây AccessKit
//! của khung đó trả về qua `output_hook`. `chup` bị bỏ qua (in một dòng). Kịch bản xong (`thoat` hoặc hết tệp) →
//! luồng chính in số khung, chạy `thoat()` của app rồi kết thúc tiến trình; `XUONG_XEM_THOAT_SAU` chỉ là hạn chót.
use crate::kich_ban_buoc::{chay_dong, May};
use crate::kich_ban_ve::{doc_cay, Nut};
use crate::ung_dung::UngDungXuong;
use egui::{Event, FullOutput, RawInput};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use xuong_ve::kieu::{BoVe, Canh, SuKienChuot, Tia, UngDung};

/// Tệp kịch bản nếu bật VÀ đang ở đường cửa sổ thật ngoài màn hình (không ẩn).
pub fn tep() -> Option<PathBuf> {
    let t = std::env::var_os(crate::kich_ban::BIEN).filter(|s| !s.is_empty())?;
    (xuong_ve::cua_so::ngoai_man_hinh() && !xuong_ve::tat_dinh::cau_hinh().an_cua_so).then(|| PathBuf::from(t))
}

/// Dữ liệu chung giữa luồng chính và luồng kịch bản.
#[derive(Default)]
struct DuLieuChung {
    /// Trạng thái app, ghi chú giờ clip — app ghi mỗi khung.
    tt: String,
    ghi: String,
    /// Số dòng lỗi khi kịch bản đã xong.
    xong: Option<usize>,
}
type Chung = Arc<Mutex<DuLieuChung>>;

/// Plugin egui: nhét sự kiện giả của luồng kịch bản vào khung, trả cây AccessKit của đúng khung đó.
struct CamGia {
    vao: Mutex<Receiver<Vec<Event>>>,
    ra: Sender<Option<Vec<Nut>>>,
    cho: bool,
}

impl egui::Plugin for CamGia {
    fn debug_name(&self) -> &'static str {
        "kich_ban_cua_so"
    }
    fn setup(&mut self, ctx: &egui::Context) {
        ctx.enable_accesskit();
    }
    fn input_hook(&mut self, _ctx: &egui::Context, input: &mut RawInput) {
        if let Ok(sk) = self.vao.lock().map_err(|_| ()).and_then(|r| r.try_recv().map_err(|_| ())) {
            input.events.extend(sk);
            self.cho = true;
        }
    }
    fn output_hook(&mut self, _ctx: &egui::Context, out: &mut FullOutput) {
        if std::mem::take(&mut self.cho) {
            let _ = self.ra.send(out.platform_output.accesskit_update.as_ref().map(doc_cay));
        }
    }
}

/// Vỏ app: cài plugin ở khung đầu, ghi trạng thái cho luồng kịch bản sau mỗi lượt giao diện.
struct VoKichBan {
    u: UngDungXuong,
    cam: Option<CamGia>,
    chung: Chung,
    dau: Instant,
}

impl UngDung for VoKichBan {
    fn giao_dien(&mut self, ctx: &egui::Context) {
        if let Some(c) = self.cam.take() {
            ctx.add_plugin(c);
        }
        self.u.giao_dien(ctx);
        let cd = &self.u.xem.chuyen_dong;
        let ghi = format!("clip {:?} {:.2} s, phát={}, khung app {}", cd.dang_chon, cd.giay, cd.dang_phat, self.u.so_khung);
        let xong = match self.chung.lock() {
            Ok(mut c) => {
                (c.tt, c.ghi) = (self.u.xem_de_dung().trang_thai, ghi);
                c.xong
            }
            Err(_) => Some(1),
        };
        if let Some(loi) = xong {
            let t = self.dau.elapsed().as_secs_f64();
            let n = self.u.so_khung;
            eprintln!("kich_ban: cửa sổ thật: {n} khung trong {t:.1} s ({:.1} khung/s), {loi} dòng lỗi — thoát", n as f64 / t.max(1e-3));
            xuong_nhat_ky::buoc!("dong_app", "lý do thoát: kịch bản cửa sổ xong sau {n} khung, {t:.1} s, {loi} dòng lỗi");
            self.u.thoat(); // chờ xuất nền, log trễ, tự lưu (như khi đóng cửa sổ)
            std::process::exit(i32::from(loi > 0));
        }
    }
    fn khung(&mut self, dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        self.u.khung(dt, bv)
    }
    fn tieu_de(&self) -> String {
        self.u.tieu_de()
    }
    fn bieu_tuong(&self) -> Option<(Vec<u8>, u32, u32)> {
        self.u.bieu_tuong()
    }
    fn chuot(&mut self, t: Tia, su_kien: SuKienChuot) -> bool {
        self.u.chuot(t, su_kien)
    }
}

/// Máy của luồng kịch bản: mỗi khung = gửi sự kiện, chờ khung thật vẽ xong.
struct MayCuaSo {
    tx: Sender<Vec<Event>>,
    rx: Receiver<Option<Vec<Nut>>>,
    nut: Vec<Nut>,
    chung: Chung,
}

impl May for MayCuaSo {
    fn khung(&mut self, sk: Vec<Event>) {
        let _ = self.tx.send(sk);
        match self.rx.recv() {
            Ok(Some(n)) => self.nut = n,
            Ok(None) => {}
            Err(_) => std::thread::sleep(Duration::from_millis(100)), // cửa sổ đã đóng
        }
    }
    fn nut(&self) -> &[Nut] {
        &self.nut
    }
    fn trang_thai(&self) -> String {
        self.chung.lock().map(|c| c.tt.clone()).unwrap_or_default()
    }
    fn chup(&mut self, tep: &Path) -> Result<(), String> {
        eprintln!("kich_ban: BỎ QUA chup {} — đường cửa sổ thật chưa chụp ảnh", tep.display());
        Ok(())
    }
    fn ghi_chu(&self) -> String {
        self.chung.lock().map(|c| c.ghi.clone()).unwrap_or_default()
    }
}

/// Đường của `main`: kịch bản ở luồng riêng + cửa sổ thật ở luồng chính. Mã thoát 0 = mọi dòng OK; 1 = có dòng
/// lỗi / cửa sổ đóng (hạn `XUONG_XEM_THOAT_SAU`, lỗi) khi kịch bản chưa xong.
pub fn chay(u: UngDungXuong, tep: &Path) -> std::process::ExitCode {
    let van_ban = match std::fs::read_to_string(tep) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("kich_ban: LOI không đọc được {}: {e}", tep.display());
            return std::process::ExitCode::from(1);
        }
    };
    let ((tx, vao), (ra, rx)) = (channel(), channel());
    let chung: Chung = Arc::default();
    let mut may = MayCuaSo { tx, rx, nut: Vec::new(), chung: chung.clone() };
    let thu_muc = tep.parent().unwrap_or(Path::new(".")).to_path_buf();
    std::thread::spawn(move || {
        let dau = Instant::now();
        may.khung(vec![]); // khung đầu: egui dựng bố cục, có cây AccessKit
        may.khung(vec![]);
        let loi = chay_dong(&mut may, &van_ban, &thu_muc, dau);
        eprintln!("kich_ban: xong, {loi} dòng lỗi");
        if let Ok(mut c) = may.chung.lock() {
            c.xong = Some(loi); // khung sau: luồng chính thoát
        }
    });
    let vo = VoKichBan { u, cam: Some(CamGia { vao: Mutex::new(vao), ra, cho: false }), chung, dau: Instant::now() };
    if let Err(e) = xuong_ve::chay(Box::new(vo)) {
        eprintln!("xuong-app: {e}");
    }
    eprintln!("kich_ban: LOI cửa sổ đã đóng khi kịch bản chưa chạy xong");
    std::process::ExitCode::from(1)
}
