//! Kiểm giao diện KHÔNG cửa sổ bằng tệp kịch bản: `XUONG_KICH_BAN=<tệp>` + `XUONG_XEM_AN_CUA_SO=1` → `main` chạy
//! kịch bản thay cho cửa sổ (thiếu cờ ẩn → bỏ qua kịch bản, KHÔNG bao giờ tự bấm trên cửa sổ thật).
//! Mỗi khung: sự kiện giả (PointerMoved/PointerButton/Text) vào `egui::RawInput` → `giao_dien` (đúng đường bấm
//! thật của egui) → `khung` qua bộ vẽ ngoài màn hình (`NgoaiMan`). Nút tìm theo chữ trên cây AccessKit.
//! Lệnh (mỗi dòng một lệnh, `#` = chú thích): bam <chữ> | the <chữ> | bam_tai <x> <y> | keo <tên thanh> <giá trị> |
//! go <chữ> | cuon <số điểm> | cho_xong [giây, mặc định 120] | cho <giây> | chup <tệp.png> | thoat.
use crate::kich_ban_ve::{ap_anh, doc_cay, ghep_anh, tim, Nut};
use crate::ung_dung::UngDungXuong;
use egui::{accesskit::Role, ColorImage, Event, Modifiers, PointerButton, Pos2, Rect, TextureId};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use xuong_ve::kieu::{MayQuay, UngDung};
use xuong_ve::ngoai_man::NgoaiMan;

pub const BIEN: &str = "XUONG_KICH_BAN";
/// Cỡ màn giả (điểm egui = điểm ảnh).
const RONG: f32 = 1280.0;
const CAO: f32 = 800.0;

/// Cỡ màn giả: mặc định 1280×800; `XUONG_KICH_BAN_CO=<rộng>x<cao>` (điểm) để thử cỡ khác.
fn co_man() -> (f32, f32) {
    let t = std::env::var("XUONG_KICH_BAN_CO").unwrap_or_default();
    let ok = t.split_once('x').and_then(|(a, b)| Some((a.parse::<f32>().ok()?, b.parse::<f32>().ok()?)));
    ok.filter(|(a, b)| *a >= 320.0 && *b >= 240.0).unwrap_or((RONG, CAO))
}

/// Một lệnh kịch bản.
#[derive(Clone, Debug, PartialEq)]
pub enum Buoc {
    Bam(String),
    BamTai(f32, f32),
    Keo(String, f64),
    Go(String),
    Cuon(f32),
    ChoXong(f32),
    Cho(f32),
    Chup(PathBuf),
    Thoat,
}

/// Tệp kịch bản nếu được bật VÀ cửa sổ ẩn; bật mà cửa sổ không ẩn → cảnh báo, None.
pub fn tep_kich_ban() -> Option<PathBuf> {
    let t = std::env::var_os(BIEN).filter(|s| !s.is_empty())?;
    if !xuong_ve::tat_dinh::cau_hinh().an_cua_so {
        eprintln!("kich_ban: BỎ QUA {} — chỉ chạy khi XUONG_XEM_AN_CUA_SO=1", PathBuf::from(&t).display());
        return None;
    }
    Some(PathBuf::from(t))
}

/// Đọc một dòng (đã bỏ khoảng trắng hai đầu, không rỗng, không `#`).
pub fn doc_dong(d: &str) -> Result<Buoc, String> {
    let (lenh, con) = d.split_once(char::is_whitespace).map_or((d, ""), |(a, b)| (a, b.trim()));
    let so = |s: &str| s.parse::<f32>().map_err(|_| format!("không phải số: {s:?}"));
    let can_chu = |b: fn(String) -> Buoc| if con.is_empty() { Err(format!("`{lenh}` thiếu chữ")) } else { Ok(b(con.to_owned())) };
    match lenh {
        "bam" | "the" => can_chu(Buoc::Bam),
        "go" => can_chu(Buoc::Go),
        "cuon" => Ok(Buoc::Cuon(so(con)?)),
        "bam_tai" => match con.split_whitespace().collect::<Vec<_>>()[..] {
            [x, y] => Ok(Buoc::BamTai(so(x)?, so(y)?)),
            _ => Err("bam_tai cần <x> <y>".into()),
        },
        "keo" => match con.rsplit_once(char::is_whitespace) {
            Some((ten, v)) => Ok(Buoc::Keo(ten.trim().to_owned(), so(v)? as f64)),
            None => Err("keo cần <tên thanh> <giá trị>".into()),
        },
        "cho_xong" => Ok(Buoc::ChoXong(if con.is_empty() { 120.0 } else { so(con)? })),
        "cho" => Ok(Buoc::Cho(so(con)?)),
        "chup" if !con.is_empty() => Ok(Buoc::Chup(PathBuf::from(con))),
        "thoat" => Ok(Buoc::Thoat),
        _ => Err(format!("lệnh lạ: {d:?}")),
    }
}

/// Bộ chạy: egui không cửa sổ + bộ vẽ ngoài màn hình (không có GPU → chỉ chụp được giao diện).
pub struct ChayKichBan {
    ctx: egui::Context,
    dau: Instant,
    truoc: Instant,
    anh: HashMap<TextureId, ColorImage>,
    hinh: Vec<egui::epaint::ClippedShape>,
    pub nut: Vec<Nut>,
    nm: Option<NgoaiMan>,
    may: MayQuay,
    bv_gia: xuong_ve::gia::BoVeGia,
}

impl ChayKichBan {
    /// `co_gpu` = có vẽ 3D (cần khi kịch bản có `chup`); false → bộ vẽ giả, không đụng GPU.
    pub fn moi(co_gpu: bool) -> Self {
        let ctx = xuong_bang::chay_thu::ctx_moi();
        ctx.enable_accesskit();
        let gpu = if co_gpu { xuong_ve::ngoai_man::gpu_chung() } else { Err("kịch bản không chụp".into()) };
        let nm = match gpu {
            Ok(g) => {
                let mut nm = NgoaiMan::moi(g);
                nm.tu_don(false); // app tự quản lưới (như cửa sổ)
                Some(nm)
            }
            Err(e) => {
                eprintln!("kich_ban: không vẽ 3D ({e}) — ảnh chụp (nếu có) chỉ có giao diện");
                None
            }
        };
        let bay_gio = Instant::now();
        ChayKichBan { ctx, dau: bay_gio, truoc: bay_gio, anh: HashMap::new(), hinh: Vec::new(), nut: Vec::new(), nm, may: MayQuay::default(), bv_gia: Default::default() }
    }

    /// Một khung với sự kiện `sk`; `co_3d` = cỡ ảnh 3D cần vẽ (None = ảnh nhỏ 8×8 cho rẻ). Trả ảnh 3D (nếu có GPU).
    pub fn khung(&mut self, u: &mut UngDungXuong, sk: Vec<Event>, co_3d: Option<(u32, u32)>) -> Option<xuong_ve::kieu::AnhRgba8> {
        let bay_gio = Instant::now();
        let dt = (bay_gio - self.truoc).as_secs_f32().clamp(1e-3, 0.1);
        self.truoc = bay_gio;
        let vao = xuong_bang::chay_thu::dau_vao(co_man().0, co_man().1, sk, self.dau.elapsed().as_secs_f64());
        let mut ra = self.ctx.run_pass(vao, |c| u.giao_dien(c));
        ap_anh(&mut self.anh, &ra.textures_delta);
        ra.textures_delta.clear();
        if let Some(cay) = &ra.platform_output.accesskit_update {
            self.nut = doc_cay(cay);
        }
        self.hinh = ra.shapes;
        let (w, h) = co_3d.unwrap_or((8, 8));
        match self.nm.as_mut() {
            Some(nm) => nm.ve_tu_dong(u, w.max(1), h.max(1), &mut self.may, dt).map_err(|e| eprintln!("kich_ban: vẽ 3D lỗi: {e}")).ok(),
            None => {
                let _ = u.khung(dt, &mut self.bv_gia);
                None
            }
        }
    }

    /// Chạy các khung, mỗi phần tử = sự kiện của một khung, rồi 2 khung rỗng (app xử lý + cây mới).
    fn chuoi(&mut self, u: &mut UngDungXuong, cac: Vec<Vec<Event>>) {
        for sk in cac.into_iter().chain([vec![Event::PointerGone], vec![]]) {
            self.khung(u, sk, None);
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn tim(&self, chu: &str, hop: impl Fn(&Nut) -> bool) -> Result<Nut, String> {
        let man = Rect::from_min_max(Pos2::ZERO, Pos2::new(co_man().0, co_man().1));
        tim(&self.nut, chu, man, &hop).cloned().ok_or_else(|| {
            let co: Vec<&str> = self.nut.iter().filter(|n| hop(n) && man.contains(n.o.center()) && !n.chu.is_empty()).map(|n| n.chu.as_str()).take(40).collect();
            format!("không thấy {chu:?} trên màn hình; đang có: {co:?}")
        })
    }

    /// Bấm chuột trái tại `p`: di tới, nhấn, nhả (ba khung).
    fn bam_tai(&mut self, u: &mut UngDungXuong, p: Pos2) {
        let nut = |nhan| vec![Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: nhan, modifiers: Modifiers::NONE }];
        self.chuoi(u, vec![vec![Event::PointerMoved(p)], nut(true), nut(false)]);
    }

    /// Chạy một lệnh; Err = lỗi kịch bản (dòng sau vẫn chạy). `Ok(false)` = thoát.
    pub fn buoc(&mut self, u: &mut UngDungXuong, b: &Buoc, thu_muc: &Path) -> Result<bool, String> {
        match b {
            Buoc::Bam(chu) => {
                let n = self.tim(chu, |n| n.bam_duoc)?;
                self.bam_tai(u, n.o.center());
            }
            Buoc::BamTai(x, y) => self.bam_tai(u, Pos2::new(*x, *y)),
            Buoc::Keo(ten, v) => {
                let n = self.tim(ten, |n| n.vai == Role::Slider)?;
                let (_, min, max) = n.so.ok_or("thanh không có khoảng giá trị")?;
                if !(min..=max).contains(v) {
                    return Err(format!("giá trị {v} ngoài khoảng [{min}, {max}]"));
                }
                let x = n.o.min.x + ((v - min) / (max - min).max(1e-9)) as f32 * n.o.width();
                self.bam_tai(u, Pos2::new(x, n.o.center().y));
            }
            Buoc::Go(chu) => {
                let n = self.tim("", |n| matches!(n.vai, Role::TextInput | Role::SearchInput))?;
                self.bam_tai(u, n.o.center());
                self.chuoi(u, vec![vec![Event::Text(chu.clone())]]);
            }
            Buoc::Cuon(d) => {
                // rê chuột vào cột trái (bảng cuộn), cuộn `d` điểm (dương = xuống), chạy thêm khung cho cuộn mượt xong
                let sk = |e| vec![e];
                let vao = Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, -*d), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown, modifiers: Modifiers::NONE };
                self.chuoi(u, vec![sk(Event::PointerMoved(Pos2::new(150.0, 400.0))), sk(vao)]);
                self.chay_trong(u, 0.4, |_| false);
            }
            Buoc::Cho(giay) => {
                let mut n = 0;
                self.chay_trong(u, *giay, |_| {
                    n += 1;
                    false
                });
                eprintln!("kich_ban: cho {giay} s = {n} khung ({:.1} khung/s)", n as f32 / giay.max(1e-3));
            }
            Buoc::ChoXong(giay) => {
                let mut lien = 0;
                self.chay_trong(u, *giay, |u| {
                    lien = if u.xem_de_dung().trang_thai.starts_with("Sẵn sàng") { lien + 1 } else { 0 };
                    lien >= 5
                });
                if lien < 5 {
                    return Err(format!("quá {giay} s chưa xong: {}", u.xem_de_dung().trang_thai));
                }
            }
            Buoc::Chup(tep) => self.chup(u, &thu_muc.join(tep))?,
            Buoc::Thoat => return Ok(false),
        }
        Ok(true)
    }

    /// Chạy khung tới khi `xong` (sau mỗi khung) hoặc hết `giay`.
    fn chay_trong(&mut self, u: &mut UngDungXuong, giay: f32, mut xong: impl FnMut(&UngDungXuong) -> bool) {
        let het = Instant::now() + Duration::from_secs_f32(giay.max(0.0));
        while Instant::now() < het {
            self.khung(u, vec![], None);
            if xong(u) {
                return;
            }
            std::thread::sleep(Duration::from_millis(15));
        }
    }

    /// Một khung vẽ 3D đúng cỡ vùng 3D, ghép giao diện, ghi PNG.
    pub fn chup(&mut self, u: &mut UngDungXuong, tep: &Path) -> Result<(), String> {
        let v = u.vung_3d;
        let co = (v.is_positive()).then(|| (v.width().round() as u32, v.height().round() as u32));
        let ba = self.khung(u, vec![], co);
        let anh = ghep_anh(co_man().0 as u32, co_man().1 as u32, ba.as_ref().map(|a| (a, u.vung_3d)), &self.ctx, std::mem::take(&mut self.hinh), &self.anh);
        let byte = xuong_anh::png::ghi_png(&anh).map_err(|e| format!("mã hoá PNG lỗi: {e:?}"))?;
        if let Some(cha) = tep.parent() {
            let _ = std::fs::create_dir_all(cha);
        }
        std::fs::write(tep, byte).map_err(|e| format!("không ghi được {}: {e}", tep.display()))
    }
}

/// Chạy cả kịch bản `van_ban` trên `u` (đường tương đối tính từ `thu_muc`). Trả số dòng lỗi.
pub fn chay_van_ban(u: &mut UngDungXuong, van_ban: &str, thu_muc: &Path) -> usize {
    let mut c = ChayKichBan::moi(van_ban.lines().any(|d| d.trim_start().starts_with("chup")));
    c.khung(u, vec![], None); // khung đầu: egui dựng bố cục, có cây AccessKit
    c.khung(u, vec![], None);
    let mut loi = 0;
    for (i, dong) in van_ban.lines().enumerate().map(|(i, d)| (i + 1, d.trim())) {
        if dong.is_empty() || dong.starts_with('#') {
            continue;
        }
        let kq = doc_dong(dong).and_then(|b| c.buoc(u, &b, thu_muc));
        let t = c.dau.elapsed().as_secs_f32();
        match kq {
            Ok(tiep) => {
                eprintln!("kich_ban: OK dòng {i} ({t:.1} s): {dong}");
                if !tiep {
                    break;
                }
            }
            Err(e) => {
                loi += 1;
                eprintln!("kich_ban: LOI dòng {i} ({t:.1} s): {dong} — {e}");
            }
        }
    }
    loi
}

/// Đường của `main`: đọc tệp, chạy, mã thoát 0 = mọi dòng OK, 1 = có dòng lỗi / không đọc được tệp.
pub fn chay(mut u: UngDungXuong, tep: &Path) -> std::process::ExitCode {
    let van_ban = match std::fs::read_to_string(tep) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("kich_ban: LOI không đọc được {}: {e}", tep.display());
            return std::process::ExitCode::from(1);
        }
    };
    let loi = chay_van_ban(&mut u, &van_ban, tep.parent().unwrap_or(Path::new(".")));
    eprintln!("kich_ban: xong, {loi} dòng lỗi");
    std::process::ExitCode::from(u8::from(loi > 0))
}
