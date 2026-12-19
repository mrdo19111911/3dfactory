//! Luồng nền tính tầng (GD-2.2): UI gửi (dự án, thế hệ, tầng bẩn) rồi đi tiếp NGAY; luồng nền tính lần lượt từng
//! tầng bằng các `MayTang`, gửi `KetQuaTang` về; UI lấy kết quả bằng `nhan` (không chặn). Chỉ `std::thread` + `mpsc`.
//!
//! Huỷ theo thế hệ (người dùng kéo tiếp):
//! - Trước và sau MỖI tầng, luồng nền rút hết việc đang chờ: lấy dự án + thế hệ MỚI NHẤT, HỢP tập tầng bẩn
//!   (việc cũ chưa tính xong không bị mất tầng nào). Tầng vừa tính mà lại bị bẩn trong lúc tính → bỏ kết quả.
//!   Một tầng đang tính dở không bị ngắt giữa chừng (huỷ ở mức tầng).
//! - Kết quả mang `the_he` = thế hệ của dự án đã dùng để tính, `tang = Some(t)`.
//! - `nhan` chỉ trả kết quả còn hiệu lực: `kq.the_he >=` thế hệ gần nhất đã gửi có tầng đó (kết quả cũ hơn lần
//!   đánh dấu bẩn cuối của tầng bị bỏ). UI gỡ cờ bằng `DoThiTang::xong_the_he(t, kq.the_he)`.
//! - `tang` gửi đi phải là tập bẩn ĐÃ LAN (vd `DoThiTang::ban()`); thợ không tự lan.
//! - Tầng lỗi (Err hoặc panic qua `loi::chay_an_toan`): bỏ tầng đó + mọi tầng sau nó trong lượt; lỗi lấy bằng
//!   `lay_loi`. Tầng không có máy (vd `Ve`): bỏ qua, không gửi gì.
//! - Lưới trong kết quả được kiểm bất biến ở ĐÚNG chỗ này (`canh_luoi::loc_luoi_hong`): lưới hỏng bị bỏ khỏi kết
//!   quả, mỗi lưới hỏng một `LoiApp::DinhDang` qua `lay_loi` (tầng vẫn tính là xong với các lưới tốt còn lại).
//! - Tóc, áo (`RIENG`) chậm và không tầng nào đọc: mỗi tầng một luồng riêng, thân không phải chờ chúng. Thợ chính chỉ
//!   chuyển việc kèm kết quả các tầng trước; luồng riêng tính xong một việc thì lấy ngay việc MỚI NHẤT. Kết quả của nó mà
//!   đã có lượt mới hơn gửi đi là kết quả GIỮA CHỪNG: `nhan` không trả, lấy bằng `lay_giua` (để tóc/áo đi theo thân trong
//!   lúc kéo); tầng vẫn bẩn tới khi `nhan` trả kết quả của lượt cuối.
//! - Bỏ `Tho` không chờ luồng nền: kênh đóng, luồng tự thoát sau tầng đang tính.
use crate::kieu::{DuAn, KetQuaTang, LoiApp, MayTang, TangId};
use crate::loi::chay_an_toan;
use crate::tang::{bao_dong_xuoi, tinh_mot, truoc};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::Arc;
use std::time::Instant;

/// Tầng tính ở luồng riêng.
pub const RIENG: [TangId; 2] = [TangId::Toc, TangId::Vai];

/// Một việc UI gửi xuống.
struct Viec {
    du_an: Arc<DuAn>,
    the_he: u64,
    tang: Vec<TangId>,
}

/// Việc thợ chính chuyển cho một tầng `RIENG`: dự án, thế hệ, kết quả các tầng nó đọc.
type ViecRieng = (Arc<DuAn>, u64, BTreeMap<TangId, KetQuaTang>);

/// Tin luồng nền gửi lên.
#[derive(Clone)]
enum Tin {
    Xong(KetQuaTang, Arc<DuAn>),
    Loi { tang: TangId, the_he: u64, loi: LoiApp },
}

pub struct Tho {
    /// `None` nếu không tạo được luồng (khi đó mọi việc bị bỏ, UI vẫn chạy).
    gui_viec: Option<Sender<Viec>>,
    nhan_tin: Receiver<Tin>,
    the_he: u64,
    /// `ban_tu[t as usize]` = thế hệ gần nhất đã gửi có tầng `t`.
    ban_tu: [u64; 9],
    so_may: usize,
    loi: Vec<LoiApp>,
    /// Kết quả giữa chừng mới nhất của từng tầng `RIENG` + dự án đã dùng để tính (xem `lay_giua`).
    giua: BTreeMap<TangId, (KetQuaTang, Arc<DuAn>)>,
}

impl Tho {
    /// Thợ với bộ tầng `may` (mỗi `TangId` nhiều nhất một máy); mở một luồng nền giữ các máy + mỗi tầng `RIENG` một luồng.
    pub fn moi(may: Vec<Box<dyn MayTang>>) -> Self {
        let so_may = may.len();
        let (gui_viec, vao) = channel();
        let (ra, nhan_tin) = channel();
        let (tach, may): (Vec<_>, Vec<_>) = may.into_iter().partition(|m| RIENG.contains(&m.tang()));
        let mut rieng = BTreeMap::new();
        for m in tach {
            let (t, ra, (gui, vao)) = (m.tang(), ra.clone(), channel());
            if std::thread::Builder::new().name(format!("xuong-tho-tang-{t:?}")).spawn(move || chay_rieng(m, vao, ra)).is_ok() {
                rieng.insert(t, gui);
            }
        }
        let nen = LuongNen { may, rieng, kho: BTreeMap::new(), ban: BTreeSet::new(), du_an: Arc::default(), the_he: 0 };
        let mo = std::thread::Builder::new().name("xuong-tho-tang".into()).spawn(move || nen.chay(vao, ra));
        Tho { gui_viec: mo.ok().map(|_| gui_viec), nhan_tin, the_he: 0, ban_tu: [0; 9], so_may, loi: Vec::new(), giua: BTreeMap::new() }
    }

    /// Gửi việc với thế hệ mới (= thế hệ cũ + 1). Trả thế hệ mới. Không chặn.
    pub fn gui(&mut self, du_an: DuAn, tang: Vec<TangId>) -> u64 {
        let g = self.the_he + 1;
        self.gui_the_he(du_an, tang, g)
    }

    /// Gửi việc với thế hệ do nơi gọi đặt (vd `DoThiTang::the_he()` để `xong_the_he` khớp). Thế hệ nhỏ hơn
    /// thế hệ đã gửi được nâng lên bằng nó. `tang` rỗng: không gửi. Trả thế hệ đã dùng. Không chặn.
    pub fn gui_the_he(&mut self, du_an: DuAn, tang: Vec<TangId>, the_he: u64) -> u64 {
        let g = the_he.max(self.the_he);
        self.the_he = g;
        if tang.is_empty() {
            return g;
        }
        for &t in &tang {
            self.ban_tu[t as usize] = g;
        }
        if let Some(s) = &self.gui_viec {
            let _ = s.send(Viec { du_an: Arc::new(du_an), the_he: g, tang }); // luồng nền đã chết: bỏ việc, UI không sập
        }
        g
    }

    /// Lấy các kết quả đã xong và còn hiệu lực (không chặn), theo thứ tự tính. Lỗi còn hiệu lực gom vào `lay_loi`.
    pub fn nhan(&mut self) -> Vec<KetQuaTang> {
        let mut ra = Vec::new();
        while let Ok(tin) = self.nhan_tin.try_recv() {
            match tin {
                Tin::Xong(kq, du_an) => match kq.tang {
                    Some(t) if kq.the_he >= self.ban_tu[t as usize] => {
                        self.giua.remove(&t);
                        ra.push(kq);
                    }
                    Some(t) if RIENG.contains(&t) => drop(self.giua.insert(t, (kq, du_an))),
                    _ => {}
                },
                Tin::Loi { tang, the_he, loi } => {
                    if the_he >= self.ban_tu[tang as usize] {
                        self.loi.push(loi);
                    }
                }
            }
        }
        ra
    }

    /// Lấy (và xoá) kết quả giữa chừng của tầng `RIENG` đã nhận qua `nhan`: mỗi tầng nhiều nhất một, mới hơn mọi kết quả
    /// đã trả trước đó của tầng (luồng riêng tính theo thứ tự thế hệ). Kèm dự án đã dùng: nơi gọi tự bỏ nếu người dùng đã
    /// đổi tóc/áo.
    pub fn lay_giua(&mut self) -> BTreeMap<TangId, (KetQuaTang, Arc<DuAn>)> {
        std::mem::take(&mut self.giua)
    }

    /// Lấy (và xoá) các lỗi còn hiệu lực đã nhận qua `nhan`.
    pub fn lay_loi(&mut self) -> Vec<LoiApp> {
        std::mem::take(&mut self.loi)
    }

    /// Thế hệ gần nhất đã gửi có tầng `t` (0 = chưa gửi lần nào).
    pub fn da_gui_tang(&self, t: TangId) -> u64 {
        self.ban_tu[t as usize]
    }

    /// Thế hệ mới nhất đã gửi.
    pub fn the_he(&self) -> u64 {
        self.the_he
    }

    /// Số máy tầng đang giữ.
    pub fn so_may(&self) -> usize {
        self.so_may
    }
}

/// Trạng thái của luồng nền.
struct LuongNen {
    may: Vec<Box<dyn MayTang>>,
    rieng: BTreeMap<TangId, Sender<ViecRieng>>,
    /// Kết quả mới nhất của từng tầng (đầu vào cho tầng sau).
    kho: BTreeMap<TangId, KetQuaTang>,
    /// Tầng còn phải tính (hợp các việc chưa xong).
    ban: BTreeSet<TangId>,
    du_an: Arc<DuAn>,
    the_he: u64,
}

impl LuongNen {
    fn chay(mut self, vao: Receiver<Viec>, ra: Sender<Tin>) {
        loop {
            if self.ban.is_empty() {
                match vao.recv() {
                    Ok(v) => self.gop(v),
                    Err(_) => return,
                }
            }
            if !self.rut(&vao) {
                return;
            }
            // Tầng đầu của tập (thứ tự tính) không có tầng trước nào còn bẩn.
            let Some(t) = self.ban.pop_first() else { continue };
            let (g, du_an) = (self.the_he, self.du_an.clone());
            if let Some(s) = self.rieng.get(&t) {
                let vao = truoc(t).iter().filter_map(|p| Some((*p, self.kho.get(p)?.clone()))).collect();
                let _ = s.send((du_an, g, vao));
                continue;
            }
            let kq = tinh_do(&mut self.may, t, g, &du_an, &self.kho);
            if !self.rut(&vao) {
                return;
            }
            if self.ban.contains(&t) {
                continue; // tầng bẩn lại trong lúc tính: kết quả đã cũ
            }
            match gui_tin(t, g, &du_an, kq, &ra) {
                Some(Tin::Xong(kq, _)) => drop(self.kho.insert(t, kq)),
                Some(Tin::Loi { .. }) => {
                    let sau = bao_dong_xuoi(&[t], None);
                    self.ban.retain(|x| !sau.contains(x));
                }
                None => {}
            }
        }
    }

    /// Rút hết việc đang chờ (không chặn). false = UI đã bỏ thợ.
    fn rut(&mut self, vao: &Receiver<Viec>) -> bool {
        loop {
            match vao.try_recv() {
                Ok(v) => self.gop(v),
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => return false,
            }
        }
    }

    /// Gộp việc mới: dự án + thế hệ mới nhất, hợp tập tầng bẩn.
    fn gop(&mut self, v: Viec) {
        self.du_an = v.du_an;
        self.the_he = v.the_he;
        self.ban.extend(v.tang);
    }
}

/// `tinh_mot` chặn panic + đo ms (`do_khung`) + dòng nhật ký nhận kết quả (thế hệ `g`).
fn tinh_do(may: &mut [Box<dyn MayTang>], t: TangId, g: u64, du_an: &DuAn, kho: &BTreeMap<TangId, KetQuaTang>) -> Result<Option<KetQuaTang>, LoiApp> {
    let t0 = Instant::now();
    let kq = chay_an_toan(t, || tinh_mot(may, t, du_an, kho).transpose());
    crate::nhat_ky_app::nhan(t, g, t0.elapsed().as_secs_f64() * 1e3, &kq); // trước `do_khung::cong` (đọc t0)
    xuong_ve::do_khung::cong(t as usize, t0);
    kq
}

/// Gửi kết quả / lỗi của tầng lên UI; trả lại bản đã gửi (`None` = tầng không có máy, hoặc UI đã bỏ thợ).
/// MỘT chỗ kiểm bất biến lưới của tầng (ngoài luồng UI): lưới hỏng bị bỏ, báo lỗi vào nhật ký; tầng sau và cảnh chỉ thấy
/// lưới tốt nên không bao giờ đọc tràn / panic ở `khung()`.
fn gui_tin(tang: TangId, the_he: u64, du_an: &Arc<DuAn>, kq: Result<Option<KetQuaTang>, LoiApp>, ra: &Sender<Tin>) -> Option<Tin> {
    let tin = match kq {
        Ok(None) => return None,
        Ok(Some(mut kq)) => {
            (kq.tang, kq.the_he) = (Some(tang), the_he);
            for e in crate::canh_luoi::loc_luoi_hong(tang, &mut kq.luoi) {
                ra.send(Tin::Loi { tang, the_he, loi: LoiApp::DinhDang(e) }).ok()?;
            }
            Tin::Xong(kq, du_an.clone())
        }
        Err(loi) => Tin::Loi { tang, the_he, loi },
    };
    ra.send(tin.clone()).ok()?;
    Some(tin)
}

/// Vòng của một tầng `RIENG`: lấy việc mới nhất, tính, gửi (`Tho::nhan` phân kết quả cuối / giữa chừng).
fn chay_rieng(m: Box<dyn MayTang>, vao: Receiver<ViecRieng>, ra: Sender<Tin>) {
    let (t, mut may) = (m.tang(), [m]);
    while let Ok(dau) = vao.recv() {
        let (du_an, g, kho) = vao.try_iter().last().unwrap_or(dau);
        let kq = tinh_do(&mut may, t, g, &du_an, &kho);
        gui_tin(t, g, &du_an, kq, &ra);
    }
}

#[cfg(test)]
#[path = "tho_thu.rs"]
mod thu;
