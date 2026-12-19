//! Chia nhỏ tam giác theo độ lệch pháp tuyến ở tầng HIỂN THỊ (`xuong_chia`): lưới da (GanDa lưới 0) và mọi lưới
//! tầng Vai được thay bằng lưới con đã chia. Bật → `canh()` đưa `vat` này thay vật thường; tắt → bỏ hết lưới con.
//! Lập lại bảng khi id nguồn đổi, tham số đổi hoặc vừa bật; vị trí đổi cùng id → chỉ đặt lại đỉnh + `ghi_dinh`.
//! Lập lại cả khi HÌNH NGHỈ đổi (`DauHieuNghi.nghi` khác dấu lúc lập và đã yên `CHIA_NHO_YEN_KHUNG` khung); mặt game
//! về muộn (`co_mat_moi`) cũng tính là đổi (hình môi đổi mà id lưới giữ), nên bảng không phụ thuộc lúc nó về.
//! Mọi lần lập chỉ chạy khi không `hoan()` (đang kéo / giữa một lần chớp mắt / hình mới chưa lên cảnh): cùng nhân vật
//! thì cùng bảng, không phụ thuộc lúc bấm. Hoãn: giữ bảng cũ cùng id (vẫn đặt đỉnh), chưa có bảng thì vẽ lưới gốc.
//! "Hình mới đã lên": khi có sự kiện (dấu nghỉ đổi, đang hoãn, vừa hết hoãn) chốt `cho` = thế hệ gần nhất làm GanDa bẩn;
//! hoãn tới khi GanDa đang hiện có thế hệ ≥ `cho`. Chỉ chốt lúc có sự kiện → phát clip / Nhìn theo làm GanDa bẩn mỗi
//! khung không giữ hoãn mãi (kết quả mới luôn đuổi kịp một số cố định).
use crate::canh_luoi::LuoiDaTai;
use crate::kieu::{LuoiVe, TangId};
use xuong_chia::{lap_bang, BangChia, ThamSo};
use xuong_ve::kieu::{BoVe, IdLuoi, VatVe, Vec3};

/// Lưới thứ `i` của tầng `t` có được chia không: da (GanDa lưới 0, kể cả lưới đơn và phần 0 của thân từ tệp)
/// và mọi lưới tầng Vai. Mắt, răng, móng, lông, tóc… không chia.
pub(crate) fn duoc_chia(t: TangId, i: usize) -> bool {
    t == TangId::Vai || (t == TangId::GanDa && i == 0)
}

/// Số khung liên tiếp dấu nghỉ phải đứng yên mới lập lại bảng (~0,2 s; đếm khung, không dùng đồng hồ tường).
pub const CHIA_NHO_YEN_KHUNG: u32 = 12;

/// Dấu hiệu mỗi khung (`ChiaCanh::dat_dau_hieu`): `nghi` = `chia_nho_dau::dau_nghi` (0 = Tách tắt, không tính);
/// `hoan` = chưa được lập bảng; `cho` = thế hệ gần nhất làm GanDa bẩn (0 = không chờ); `hien` = thế hệ GanDa đang
/// hiện sau khung này. Mặc định = không hoãn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DauHieuNghi {
    pub nghi: u64,
    pub hoan: bool,
    pub cho: u64,
    pub hien: u64,
}

/// Bảng chia + lưới con của một lưới nguồn.
#[derive(Clone, Debug, Default, PartialEq)]
struct Mem {
    nguon: IdLuoi,
    /// Dấu nghỉ lúc lập bảng.
    nghi: u64,
    /// Bản chép vị trí nguồn lúc đặt đỉnh gần nhất.
    vi_tri: Vec<Vec3>,
    bang: BangChia,
    /// None = bảng không chia gì (dùng thẳng lưới nguồn).
    con: Option<LuoiDaTai>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChiaCanh {
    pub bat: bool,
    pub ts: ThamSo,
    /// Vật vẽ khi bật: bản chép `vat` thường, `luoi` đổi sang lưới con ở mục được chia.
    pub vat: Vec<VatVe>,
    /// Theo chỉ số `vat` thường; None = không chia (không thuộc diện chia, hoặc đang ẩn chưa lập).
    mem: Vec<Option<Mem>>,
    /// Tham số lúc lập các bảng đang giữ; None = chưa bật / vừa tắt.
    ts_cu: Option<ThamSo>,
    dau: DauHieuNghi,
    /// Thế hệ GanDa phải hiện mới hết hoãn (chốt lúc có sự kiện, xem đầu tệp).
    cho: u64,
    /// Số khung liên tiếp `dau.nghi` không đổi.
    yen: u32,
    /// Số lần mặt game về (trộn vào `dau.nghi`).
    mat_moi: u32,
}

impl ChiaCanh {
    /// Gọi mỗi khung TRƯỚC `cap_nhat`.
    pub fn dat_dau_hieu(&mut self, mut d: DauHieuNghi) {
        if d.nghi != 0 {
            d.nghi = (d.nghi ^ u64::from(self.mat_moi).wrapping_mul(0x0000_0100_0000_01b3)) | 1; // mặt game về = hình nghỉ đổi
        }
        let doi = d.nghi != self.dau.nghi;
        self.yen = if doi { 0 } else { self.yen.saturating_add(1) };
        if doi || d.hoan || self.dau.hoan {
            self.cho = d.cho;
        } else {
            self.cho = self.cho.min(d.cho); // GanDa lỗi sau lúc chốt (`d.cho` = 0): thôi chờ, không kẹt hoãn
        }
        self.dau = d;
    }

    /// Luồng nền vừa dựng xong mặt game: vùng môi của lưới nghỉ đổi mà id lưới giữ nguyên → tính như dấu nghỉ đổi.
    /// Gọi lúc app làm bẩn `Than` vì việc này (sau đó thế hệ GanDa mới được chốt để chờ hình mới lên cảnh).
    pub fn co_mat_moi(&mut self) {
        self.mat_moi = self.mat_moi.wrapping_add(1);
    }

    /// Khung này đang hoãn lập bảng (kéo / chớp mắt / hình mới chưa lên cảnh): xem trước Tách cũng hoãn theo.
    pub fn hoan(&self) -> bool {
        self.dau.hoan || self.dau.hien < self.cho
    }

    /// Gọi mỗi khung TRƯỚC `lpt.cap_nhat`, với (được chia?, lưới, vật thường) theo thứ tự `vat` thường.
    pub(crate) fn cap_nhat<'a>(&mut self, nguon: impl Iterator<Item = (bool, &'a LuoiDaTai, &'a VatVe)>, bv: &mut dyn BoVe) {
        if !self.bat {
            self.ts_cu = None;
            if !self.mem.is_empty() || !self.vat.is_empty() {
                self.bo_het(bv);
                self.vat = Vec::new();
            }
            return;
        }
        let (nghi, hoan) = (self.dau.nghi, self.hoan());
        let doi_nghi = self.yen >= CHIA_NHO_YEN_KHUNG;
        if self.ts_cu != Some(self.ts) && !hoan {
            self.bo_het(bv);
            self.ts_cu = Some(self.ts);
        }
        self.vat.clear();
        let mut k = 0;
        for (chia, l, v) in nguon {
            if k == self.mem.len() {
                self.mem.push(None);
            }
            let m = &mut self.mem[k];
            k += 1;
            if m.as_ref().is_some_and(|m| !chia || m.nguon != l.id || (m.nghi != nghi && doi_nghi && !hoan)) {
                bo(m.take(), bv);
            }
            if let Some(m) = m.as_mut() {
                if v.hien {
                    dat_lai(m, &l.luoi, bv); // đang ẩn: không đặt đỉnh / ghi bộ vẽ; hiện lại thì vị trí lệch → đặt đúng
                }
            } else if chia && v.hien && !hoan {
                *m = Some(lap(l, &self.ts, nghi, bv));
            }
            let id = m.as_ref().and_then(|m| m.con.as_ref()).map_or(v.luoi, |c| c.id);
            self.vat.push(VatVe { luoi: id, ..v.clone() });
        }
        for m in self.mem.drain(k..) {
            bo(m, bv);
        }
    }

    /// Thay lưới nguồn bằng lưới con (cho chế độ Lệch pháp tuyến tô màu lưới đã chia). Tắt → giữ nguyên.
    pub(crate) fn thay<'a>(&'a self, nguon: impl Iterator<Item = (&'a LuoiDaTai, &'a VatVe)> + 'a) -> impl Iterator<Item = (&'a LuoiDaTai, &'a VatVe)> + 'a {
        nguon.enumerate().map(move |(k, (l, v))| (self.mem.get(k).and_then(|m| m.as_ref()?.con.as_ref()).unwrap_or(l), v))
    }

    /// Chép lại vật liệu / hiện / mã chọn từ `vat` thường (đổi sau `cap_nhat` trong cùng khung), giữ nguyên `luoi`.
    pub(crate) fn dong_bo_vat(&mut self, vat: &[VatVe]) {
        if self.bat {
            for (c, v) in self.vat.iter_mut().zip(vat) {
                *c = VatVe { luoi: c.luoi, ..v.clone() };
            }
        }
    }

    /// Tổng số tam giác (trước, sau khi chia) của các lưới đang giữ bảng.
    pub fn so_tam(&self) -> (usize, usize) {
        self.mem.iter().flatten().fold((0, 0), |(a, b), m| {
            (a + m.bang.so_tam_goc(), b + m.con.as_ref().map_or(m.bang.so_tam_goc(), |c| c.luoi.tam.len()))
        })
    }

    /// Có bảng nào dừng ở trần số tam giác không (`BangChia::cham_tran`).
    pub fn cham_tran(&self) -> bool {
        self.mem.iter().flatten().any(|m| m.bang.cham_tran)
    }

    fn bo_het(&mut self, bv: &mut dyn BoVe) {
        for m in self.mem.drain(..) {
            bo(m, bv);
        }
    }
}

fn bo(m: Option<Mem>, bv: &mut dyn BoVe) {
    if let Some(c) = m.and_then(|m| m.con) {
        bv.bo(c.id);
    }
}

/// Lập bảng trên vị trí hiện tại; có chia thì tải lưới con.
fn lap(l: &LuoiDaTai, ts: &ThamSo, nghi: u64, bv: &mut dyn BoVe) -> Mem {
    let lv = &l.luoi;
    let t0 = std::time::Instant::now();
    let bang = lap_bang(&lv.vi_tri, &lv.tam, ts);
    if xuong_nhat_ky::dang_bat() {
        let nd = format!("Tách: lập bảng lưới {:?} ({} tam giác → {}): {:.1} ms", l.id, lv.tam.len(), bang.tam.len(), t0.elapsed().as_secs_f64() * 1e3);
        crate::nhat_ky_app::pha("pha:Tach", &nd);
    }
    let con = (!bang.khong_chia()).then(|| {
        let (mut vi_tri, mut phap) = (Vec::new(), Vec::new());
        bang.dat_dinh(&lv.vi_tri, &lv.phap, &mut vi_tri, &mut phap);
        let uv = lv.uv.as_ref().map(|uv| bang.noi_suy(uv, |a, b| (*a + *b) * 0.5));
        let luoi = LuoiVe { vi_tri, phap, uv, tam: bang.tam.clone(), dong: true };
        LuoiDaTai { id: bv.tai_luoi(&luoi), luoi }
    });
    Mem { nguon: l.id, nghi, vi_tri: lv.vi_tri.clone(), bang, con }
}

/// Cùng id nguồn (cùng cấu trúc), vị trí đổi → đặt lại đỉnh theo bảng cũ, ghi lên bộ vẽ (không cấp phát bộ đệm).
fn dat_lai(m: &mut Mem, lv: &LuoiVe, bv: &mut dyn BoVe) {
    if m.vi_tri == lv.vi_tri {
        return;
    }
    m.vi_tri.clone_from(&lv.vi_tri);
    if let Some(c) = &mut m.con {
        m.bang.dat_dinh(&lv.vi_tri, &lv.phap, &mut c.luoi.vi_tri, &mut c.luoi.phap);
        bv.ghi_dinh(c.id, 0, &c.luoi.vi_tri, &c.luoi.phap);
    }
}
