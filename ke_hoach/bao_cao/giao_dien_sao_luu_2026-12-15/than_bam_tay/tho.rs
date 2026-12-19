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
//! - Tóc, áo (`RIENG`) nặng hàng giây và không tầng nào đọc: mỗi tầng một luồng riêng, thân không phải chờ chúng. Thợ
//!   chính chỉ chuyển việc kèm kết quả các tầng trước; luồng riêng chờ tay kéo yên (`YEN`, chỉ khi tầng chậm) rồi tính việc MỚI NHẤT; tầng nhanh (`NHANH`) app vẫn chờ như tầng thường.
//! - Bỏ `Tho` không chờ luồng nền: kênh đóng, luồng tự thoát sau tầng đang tính.
use crate::kieu::{DuAn, KetQuaTang, LoiApp, MayTang, TangId};
use crate::loi::chay_an_toan;
use crate::tang::{bao_dong_xuoi, tinh_mot, truoc};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Tầng tính ở luồng riêng.
pub const RIENG: [TangId; 2] = [TangId::Toc, TangId::Vai];
/// Tầng riêng chờ tối đa bấy lâu không có việc mới rồi mới tính (và không chờ lâu hơn lần tính trước của nó).
const YEN: Duration = Duration::from_millis(250);

/// Tầng riêng tính nhanh hơn mức này (lần tính trước) là tầng NHANH: không chờ gom, và app chờ nó về như tầng thường
/// (`Tho::cham`). Chờ gom làm kết quả về muộn hơn các tầng của thợ chính, bị `nhan` bỏ vì đã có lượt mới gửi: hình đồ
/// lót/áo nhẹ bị đứng suốt lúc kéo (đo trên Antonia: 0 mẫu trong lúc kéo, trễ p50 ~0,9 s so với 50 ms khi không tách);
/// tóc thật (~130 ms) cũng vậy. Chỉ tầng nặng cỡ giây mới đáng tách.
const NHANH: Duration = Duration::from_millis(600);

/// Một việc UI gửi xuống.
struct Viec {
    du_an: DuAn,
    the_he: u64,
    tang: Vec<TangId>,
}

/// Việc thợ chính chuyển cho một tầng `RIENG`: dự án, thế hệ, kết quả các tầng nó đọc.
type ViecRieng = (DuAn, u64, BTreeMap<TangId, KetQuaTang>);

/// Tin luồng nền gửi lên.
#[derive(Clone)]
enum Tin {
    Xong(KetQuaTang),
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
    /// Lần tính trước của từng tầng `RIENG` (µs); 0 = chưa tính lần nào (coi là nhanh: tầng chậm bị chờ gom sẽ không bao giờ tính xong để đổi lại).
    lan_tinh: Arc<[AtomicU64; 9]>,
}

impl Tho {
    /// Thợ với bộ tầng `may` (mỗi `TangId` nhiều nhất một máy); mở một luồng nền giữ các máy + mỗi tầng `RIENG` một luồng.
    pub fn moi(may: Vec<Box<dyn MayTang>>) -> Self {
        let so_may = may.len();
        let (gui_viec, vao) = channel();
        let (ra, nhan_tin) = channel();
        let (tach, may): (Vec<_>, Vec<_>) = may.into_iter().partition(|m| RIENG.contains(&m.tang()));
        let (mut rieng, lan_tinh) = (BTreeMap::new(), Arc::new([const { AtomicU64::new(0) }; 9]));
        for m in tach {
            let (t, ra, (gui, vao), do_lau) = (m.tang(), ra.clone(), channel(), lan_tinh.clone());
            if std::thread::Builder::new().name(format!("xuong-tho-tang-{t:?}")).spawn(move || chay_rieng(m, vao, ra, do_lau)).is_ok() {
                rieng.insert(t, gui);
            }
        }
        let nen = LuongNen { may, rieng, kho: BTreeMap::new(), ban: BTreeSet::new(), du_an: DuAn::default(), the_he: 0 };
        let mo = std::thread::Builder::new().name("xuong-tho-tang".into()).spawn(move || nen.chay(vao, ra));
        Tho { gui_viec: mo.ok().map(|_| gui_viec), nhan_tin, the_he: 0, ban_tu: [0; 9], so_may, loi: Vec::new(), lan_tinh }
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
            let _ = s.send(Viec { du_an, the_he: g, tang }); // luồng nền đã chết: bỏ việc, UI không sập
        }
        g
    }

    /// Lấy các kết quả đã xong và còn hiệu lực (không chặn), theo thứ tự tính. Lỗi còn hiệu lực gom vào `lay_loi`.
    pub fn nhan(&mut self) -> Vec<KetQuaTang> {
        let mut ra = Vec::new();
        while let Ok(tin) = self.nhan_tin.try_recv() {
            match tin {
                Tin::Xong(kq) => {
                    if kq.tang.is_some_and(|t| kq.the_he >= self.ban_tu[t as usize]) {
                        ra.push(kq);
                    }
                }
                Tin::Loi { tang, the_he, loi } => {
                    if the_he >= self.ban_tu[tang as usize] {
                        self.loi.push(loi);
                    }
                }
            }
        }
        ra
    }

    /// Lấy (và xoá) các lỗi còn hiệu lực đã nhận qua `nhan`.
    pub fn lay_loi(&mut self) -> Vec<LoiApp> {
        std::mem::take(&mut self.loi)
    }

    /// Thế hệ mới nhất đã gửi.
    pub fn the_he(&self) -> u64 {
        self.the_he
    }

    /// Tầng `RIENG` `t` đang CHẬM (lần tính trước ≥ `NHANH`): app không chờ nó. Tầng khác: false.
    pub fn cham(&self, t: TangId) -> bool {
        RIENG.contains(&t) && self.lan_tinh[t as usize].load(Ordering::Relaxed) >= NHANH.as_micros() as u64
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
    du_an: DuAn,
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
            let g = self.the_he;
            if let Some(s) = self.rieng.get(&t) {
                let vao = truoc(t).iter().filter_map(|p| Some((*p, self.kho.get(p)?.clone()))).collect();
                let _ = s.send((self.du_an.clone(), g, vao));
                continue;
            }
            let (may, du_an, kho) = (&mut self.may, &self.du_an, &self.kho);
            let kq = tinh_do(may, t, du_an, kho);
            if !self.rut(&vao) {
                return;
            }
            if self.ban.contains(&t) {
                continue; // tầng bẩn lại trong lúc tính: kết quả đã cũ
            }
            match gui_tin(t, g, kq, &ra) {
                Some(Tin::Xong(kq)) => drop(self.kho.insert(t, kq)),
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

/// `tinh_mot` chặn panic + đo ms (`do_khung`).
fn tinh_do(may: &mut [Box<dyn MayTang>], t: TangId, du_an: &DuAn, kho: &BTreeMap<TangId, KetQuaTang>) -> Result<Option<KetQuaTang>, LoiApp> {
    let t0 = Instant::now();
    let kq = chay_an_toan(t, || tinh_mot(may, t, du_an, kho).transpose());
    xuong_ve::do_khung::cong(t as usize, t0);
    kq
}

/// Gửi kết quả / lỗi của tầng lên UI; trả lại bản đã gửi (`None` = tầng không có máy, hoặc UI đã bỏ thợ).
/// MỘT chỗ kiểm bất biến lưới của tầng (ngoài luồng UI): lưới hỏng bị bỏ, báo lỗi vào nhật ký; tầng sau và cảnh chỉ thấy
/// lưới tốt nên không bao giờ đọc tràn / panic ở `khung()`.
fn gui_tin(tang: TangId, the_he: u64, kq: Result<Option<KetQuaTang>, LoiApp>, ra: &Sender<Tin>) -> Option<Tin> {
    let tin = match kq {
        Ok(None) => return None,
        Ok(Some(mut kq)) => {
            (kq.tang, kq.the_he) = (Some(tang), the_he);
            for e in crate::canh_luoi::loc_luoi_hong(tang, &mut kq.luoi) {
                ra.send(Tin::Loi { tang, the_he, loi: LoiApp::DinhDang(e) }).ok()?;
            }
            Tin::Xong(kq)
        }
        Err(loi) => Tin::Loi { tang, the_he, loi },
    };
    ra.send(tin.clone()).ok()?;
    Some(tin)
}

/// Vòng của một tầng `RIENG`: lấy việc mới nhất, chờ yên (chỉ tầng chậm), tính, gửi. Kết quả đã cũ do `Tho::nhan` bỏ.
fn chay_rieng(m: Box<dyn MayTang>, vao: Receiver<ViecRieng>, ra: Sender<Tin>, do_lau: Arc<[AtomicU64; 9]>) {
    let (t, mut may, mut lau, mut lan) = (m.tang(), [m], Duration::ZERO, 0);
    while let Ok(mut viec) = vao.recv() {
        while let Ok(moi) = vao.recv_timeout(if lau < NHANH { Duration::ZERO } else { YEN.min(lau) }) {
            viec = moi;
        }
        let t0 = Instant::now();
        let kq = tinh_do(&mut may, t, &viec.0, &viec.2);
        // lần đầu còn nguội (nạp bộ nhớ đệm): không tính, kẻo coi tầng nhẹ là chậm rồi kẹt ở chờ gom, không tính lại để sửa
        if lan > 0 {
            lau = t0.elapsed();
            do_lau[t as usize].store(lau.as_micros() as u64, Ordering::Relaxed);
        }
        lan += 1;
        gui_tin(t, viec.1, kq, &ra);
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::tang_gia_cho;

    /// Áo tính 400 ms: kéo thân 5 lượt vẫn nhận đủ 5 kết quả thân, áo chỉ ra MỘT lần, đúng thế hệ cuối.
    #[test]
    fn than_khong_cho_ao() {
        let (than, vai) = (tang_gia_cho(TangId::Than, 0), tang_gia_cho(TangId::Vai, 400));
        let mut tho = Tho::moi(vec![Box::new(than), Box::new(vai.clone())]);
        let (dau, mut ra) = (Instant::now(), Vec::new());
        for _ in 0..5 {
            let g = tho.gui(DuAn::default(), vec![TangId::Than, TangId::Vai]);
            while ra.last() != Some(&(TangId::Than, g)) {
                assert!(dau.elapsed() < Duration::from_secs(5), "thân phải về dù áo đang tính: {ra:?}");
                ra.extend(tho.nhan().iter().map(|k| (k.tang.unwrap(), k.the_he)));
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        assert!(ra.iter().all(|x| x.0 == TangId::Than), "áo về trước khi kéo xong: {ra:?}");
        while ra.last() != Some(&(TangId::Vai, 5)) {
            assert!(dau.elapsed() < Duration::from_secs(10), "áo của thế hệ cuối phải về: {ra:?}");
            ra.extend(tho.nhan().iter().map(|k| (k.tang.unwrap(), k.the_he)));
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(ra.len(), 6);
        assert!(vai.so_lan() <= 2, "áo tính {} lần", vai.so_lan());
    }
}
