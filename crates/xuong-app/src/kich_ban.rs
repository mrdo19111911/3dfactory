//! Kiểm giao diện KHÔNG cửa sổ bằng tệp kịch bản: `XUONG_KICH_BAN=<tệp>` + `XUONG_XEM_AN_CUA_SO=1` → `main` chạy
//! kịch bản thay cho cửa sổ. Với `XUONG_XEM_NGOAI_MAN_HINH=1` thì chạy trên cửa sổ thật ngoài màn hình
//! (`kich_ban_cua_so.rs`); thiếu cả hai cờ → bỏ qua kịch bản. Không bao giờ đụng chuột/phím thật.
//! Thông dịch lệnh ở `kich_ban_buoc.rs`.
//! Mỗi khung: sự kiện giả (PointerMoved/PointerButton/Text) vào `egui::RawInput` → `giao_dien` (đúng đường bấm
//! thật của egui) → `khung` qua bộ vẽ ngoài màn hình (`NgoaiMan`). Nút tìm theo chữ trên cây AccessKit.
//! Lệnh (mỗi dòng một lệnh, `#` = chú thích): bam <chữ> | the <chữ> | bam_tai <x> <y> | keo <tên thanh> <giá trị> |
//! go <chữ> | cuon <số điểm> | cho_xong [giây, mặc định 120] | cho <giây> | chup <tệp.png> | thoat.
use crate::kich_ban_buoc::{chay_dong, May};
use crate::kich_ban_ve::{ap_anh, doc_cay, ghep_anh, Nut};
use crate::ung_dung::UngDungXuong;
use egui::{ColorImage, Event, TextureId};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Instant;
use xuong_ve::kieu::{MayQuay, UngDung};
use xuong_ve::ngoai_man::NgoaiMan;

pub const BIEN: &str = "XUONG_KICH_BAN";
/// Cỡ màn giả (điểm egui = điểm ảnh).
const RONG: f32 = 1280.0;
const CAO: f32 = 800.0;

/// Cỡ màn giả: mặc định 1280×800; `XUONG_KICH_BAN_CO=<rộng>x<cao>` (điểm) để thử cỡ khác.
pub(crate) fn co_man() -> (f32, f32) {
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
        if xuong_ve::cua_so::ngoai_man_hinh() {
            return None; // đường cửa sổ thật ngoài màn hình: `kich_ban_cua_so::tep`
        }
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
        xuong_nhat_ky::buoc!("tep", "chụp ảnh kịch bản → {} ({} byte{})", tep.display(), byte.len(), if tep.is_file() { ", GHI ĐÈ" } else { "" });
        std::fs::write(tep, byte).map_err(|e| format!("không ghi được {}: {e}", tep.display()))
    }
}

/// Máy của đường cửa sổ ẩn: bộ chạy + app.
struct MayAn<'a> {
    c: &'a mut ChayKichBan,
    u: &'a mut UngDungXuong,
}

impl May for MayAn<'_> {
    fn khung(&mut self, sk: Vec<Event>) {
        self.c.khung(self.u, sk, None);
    }
    fn nut(&self) -> &[Nut] {
        &self.c.nut
    }
    fn trang_thai(&self) -> String {
        self.u.xem_de_dung().trang_thai
    }
    fn chup(&mut self, tep: &Path) -> Result<(), String> {
        self.c.chup(self.u, tep)
    }
}

/// Chạy cả kịch bản `van_ban` trên `u` (đường tương đối tính từ `thu_muc`). Trả số dòng lỗi.
pub fn chay_van_ban(u: &mut UngDungXuong, van_ban: &str, thu_muc: &Path) -> usize {
    let mut c = ChayKichBan::moi(van_ban.lines().any(|d| d.trim_start().starts_with("chup")));
    c.khung(u, vec![], None); // khung đầu: egui dựng bố cục, có cây AccessKit
    c.khung(u, vec![], None);
    let dau = c.dau;
    chay_dong(&mut MayAn { c: &mut c, u }, van_ban, thu_muc, dau)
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
