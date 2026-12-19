//! Bảng Chọn đồ (GD-3.4): món đồ gom theo lớp (thứ tự lớp = thứ tự xuất hiện), ô bật/tắt mặc → `Lenh::MacDo`.
//! Mỗi lớp chỉ một món, TRỪ các lớp trong `LOP_NHIEU_MON` (phụ kiện: mặc nhiều món cùng lúc). Mặc món thứ hai
//! cùng lớp một-món → KHÔNG phát lệnh, hiện cảnh báo xung đột với hai nút: "Thay" (cởi món cũ + mặc món mới,
//! MỘT bước hoàn tác) và "Huỷ". Bảng không tự đổi `dang_mac`: chỉ đọc `xem`.
//! Danh sách nằm trong vùng cuộn, CHỈ dựng widget cho hàng đang thấy; bộ đệm chia lớp dùng lại giữa các khung.
use crate::kieu::{Bang, Lenh, MonDoXem, XemChonDo};
use crate::thanh_keo::day_nhom;
use crate::vi_tri::ViTri;
use egui::{CollapsingHeader, Color32, Rect, RichText, ScrollArea, Ui};

/// Lớp được mặc nhiều món cùng lúc (so khớp đúng chữ).
pub const LOP_NHIEU_MON: &[&str] = &["phu_kien"];

/// Số hàng tối đa thấy cùng lúc trong vùng cuộn.
const SO_HANG_THAY: f32 = 24.0;
/// Bit đánh dấu hàng tiêu đề lớp trong `hang` (phần còn lại = chỉ số món đầu tiên của lớp).
const DAU: u32 = 1 << 31;

/// Lớp `lop` có được mặc nhiều món cùng lúc không.
pub fn lop_nhieu_mon(lop: &str) -> bool {
    LOP_NHIEU_MON.contains(&lop)
}

/// Xung đột đang báo: (id món muốn mặc, id món cùng lớp đang mặc).
#[derive(Clone, Debug, PartialEq)]
pub struct XungDot {
    pub moi: String,
    pub cu: String,
}

#[derive(Clone, Debug, Default)]
pub struct BangChonDo {
    /// Đóng sẵn khi vẽ lần đầu (bố cục chung: thẻ Xương); bảng chạy riêng để `false` (mở sẵn).
    pub dong_san: bool,
    /// Ô bật tắt của từng món (theo chỉ số trong `xem.mon`) ở khung vừa rồi; `Rect::NOTHING` = không vẽ.
    pub o: Vec<Rect>,
    /// Ô nút "Thay", "Huỷ" (chỉ có khi đang báo xung đột).
    pub vi_tri: ViTri,
    /// Xung đột đang hiện (`None` = không có cảnh báo).
    pub xung_dot: Option<XungDot>,
    /// Chỉ số món xếp theo (lớp, chỉ số) — bộ đệm dùng lại.
    tam: Vec<u32>,
    /// Mỗi lớp: đoạn [đầu, cuối) trong `tam`.
    nhom: Vec<(u32, u32)>,
    /// Các hàng hiển thị: `DAU | i` = tiêu đề lớp của món i, ngược lại = chỉ số món.
    hang: Vec<u32>,
}

fn tim<'a>(mon: &'a [MonDoXem], id: &str) -> Option<&'a MonDoXem> {
    mon.iter().find(|m| m.id == id)
}

impl BangChonDo {
    /// Chia lớp O(n log n), không cấp phát sau khung đầu: xếp chỉ số theo (lớp, chỉ số), cắt đoạn cùng lớp,
    /// rồi xếp các lớp theo món xuất hiện đầu tiên.
    fn xep_lop(&mut self, mon: &[MonDoXem]) {
        let tam = &mut self.tam;
        tam.clear();
        tam.extend(0..mon.len() as u32);
        tam.sort_unstable_by(|&a, &b| mon[a as usize].lop.cmp(&mon[b as usize].lop).then(a.cmp(&b)));
        self.nhom.clear();
        let mut s = 0;
        for k in 1..=tam.len() {
            if k == tam.len() || mon[tam[k] as usize].lop != mon[tam[s] as usize].lop {
                self.nhom.push((s as u32, k as u32));
                s = k;
            }
        }
        self.nhom.sort_unstable_by_key(|&(s, _)| tam[s as usize]);
        self.hang.clear();
        for &(s, e) in &self.nhom {
            self.hang.push(DAU | tam[s as usize]);
            self.hang.extend_from_slice(&tam[s as usize..e as usize]);
        }
    }

    /// Bấm ô của món `i`: cởi → lệnh; mặc → lệnh nếu lớp trống hoặc lớp nhiều món, ngược lại ghi xung đột.
    fn bam_mon(&mut self, mon: &[MonDoXem], i: usize, ra: &mut Vec<Lenh>) {
        let m = &mon[i];
        if m.dang_mac {
            ra.push(Lenh::MacDo { id: m.id.clone(), mac: false });
            return;
        }
        let cu = if lop_nhieu_mon(&m.lop) { None } else { mon.iter().find(|k| k.dang_mac && k.lop == m.lop) };
        match cu {
            Some(k) => self.xung_dot = Some(XungDot { moi: m.id.clone(), cu: k.id.clone() }),
            None => ra.push(Lenh::MacDo { id: m.id.clone(), mac: true }),
        }
    }

    /// Hộp cảnh báo; tự bỏ khi dữ liệu không còn xung đột (món mới đã mặc / món cũ đã cởi / mất món).
    fn ve_canh_bao(&mut self, ui: &mut Ui, mon: &[MonDoXem], ra: &mut Vec<Lenh>) {
        let Some(x) = &self.xung_dot else { return };
        let (Some(moi), Some(cu)) = (tim(mon, &x.moi), tim(mon, &x.cu)) else {
            self.xung_dot = None;
            return;
        };
        if moi.dang_mac || !cu.dang_mac {
            self.xung_dot = None;
            return;
        }
        let mau = Color32::from_rgb(230, 160, 40);
        let mut bo = false;
        ui.group(|ui| {
            ui.label(RichText::new(format!("⚠ “{}” cùng lớp “{}” với “{}” đang mặc.", moi.ten, moi.lop, cu.ten)).color(mau));
            ui.horizontal_wrapped(|ui| {
                let r = ui.button("Thay");
                self.vi_tri.ghi("Thay", r.rect);
                if r.clicked() {
                    let l = [Lenh::MacDo { id: cu.id.clone(), mac: false }, Lenh::MacDo { id: moi.id.clone(), mac: true }];
                    day_nhom(ra, l);
                    bo = true;
                }
                let r = ui.button("Huỷ");
                self.vi_tri.ghi("Huỷ", r.rect);
                bo |= r.clicked();
            });
        });
        if bo {
            self.xung_dot = None;
        }
    }

    /// Vùng cuộn danh sách; chỉ dựng các hàng nằm trong khung nhìn.
    fn ve_ds(&mut self, ui: &mut Ui, mon: &[MonDoXem], ra: &mut Vec<Lenh>) {
        let cao = ui.spacing().interact_size.y;
        let cao_toi_da = SO_HANG_THAY * (cao + ui.spacing().item_spacing.y);
        let hang = std::mem::take(&mut self.hang);
        ScrollArea::vertical().id_salt("cuon_chon_do").max_height(cao_toi_da).auto_shrink([false, true]).show_rows(
            ui,
            cao,
            hang.len(),
            |ui, khoang| {
                for &h in &hang[khoang] {
                    ui.horizontal(|ui| {
                        ui.set_min_height(cao);
                        if h & DAU != 0 {
                            ui.label(RichText::new(mon[(h & !DAU) as usize].lop.as_str()).strong());
                            return;
                        }
                        let (i, m) = (h as usize, &mon[h as usize]);
                        let mut mac = m.dang_mac;
                        let r = ui.checkbox(&mut mac, m.ten.as_str());
                        self.o[i] = r.rect;
                        if r.clicked() {
                            self.bam_mon(mon, i, ra);
                        }
                    });
                }
            },
        );
        self.hang = hang;
    }
}

impl Bang for BangChonDo {
    type Xem = XemChonDo;

    fn ten(&self) -> &'static str {
        "chon_do"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemChonDo, ra: &mut Vec<Lenh>) {
        self.vi_tri.xoa();
        self.o.clear();
        self.o.resize(xem.mon.len(), Rect::NOTHING);
        self.xep_lop(&xem.mon);
        CollapsingHeader::new("Chọn đồ").id_salt("chon_do").default_open(!self.dong_san).show(ui, |ui| {
            self.ve_canh_bao(ui, &xem.mon, ra);
            if xem.mon.is_empty() {
                ui.weak("Không có món đồ nào.");
                return;
            }
            self.ve_ds(ui, &xem.mon, ra);
        });
    }
}
