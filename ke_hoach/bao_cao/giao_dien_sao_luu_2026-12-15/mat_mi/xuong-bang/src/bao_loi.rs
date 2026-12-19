//! Bảng Báo lỗi (GD-3.6): danh sách lỗi GẦN ĐÂY (mới nhất trên cùng), GỘP các dòng trùng (cùng tầng + cùng nội
//! dung) và cộng số lần; nút "Xoá" → `Lenh::Xem(LenhXem::XoaLoi)`. Chỉ hiển thị, không giữ dữ liệu lỗi.
//! Quy ước: `XemBaoLoi::loi` theo thứ tự xảy ra (phần tử cuối = mới nhất).
//! Không cấp phát thừa mỗi khung: bảng băm + danh sách nhóm là bộ đệm giữ trong struct (`clear` giữ dung lượng).
use crate::kieu::{Bang, DongLoi, Lenh, LenhXem, TangId, XemBaoLoi};
use egui::{CollapsingHeader, Rect};
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

/// Số nhóm lỗi hiện tối đa (phần còn lại ghi "… còn N nhóm cũ hơn").
pub const TOI_DA: usize = 50;

/// Một nhóm lỗi đã gộp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NhomLoi {
    /// Chỉ số dòng MỚI NHẤT của nhóm trong `xem.loi` (dùng để lấy nội dung và để xếp mới → cũ).
    pub moi_nhat: usize,
    /// Tổng số lần (cộng `lan` của mọi dòng trong nhóm, tối thiểu 1 mỗi dòng, bão hoà).
    pub lan: u32,
}

#[derive(Clone, Debug)]
pub struct BangBaoLoi {
    /// Các nhóm ở khung vừa rồi, mới nhất trước (để test và app đọc).
    pub nhom: Vec<NhomLoi>,
    /// Ô nút "Xoá" ở khung vừa rồi (`Rect::NOTHING` khi chưa vẽ).
    pub o_xoa: Rect,
    /// Đóng sẵn khi vẽ lần đầu (bố cục chung); bảng chạy riêng để `false`.
    pub dong_san: bool,
    /// Băm (tầng, nội dung) → chỉ số nhóm. Bộ đệm dùng lại.
    bam: HashMap<u64, usize>,
}

impl Default for BangBaoLoi {
    fn default() -> Self {
        BangBaoLoi { nhom: Vec::new(), o_xoa: Rect::NOTHING, dong_san: false, bam: HashMap::new() }
    }
}

fn khoa(d: &DongLoi) -> u64 {
    let mut h = DefaultHasher::new();
    d.tang.hash(&mut h);
    d.noi_dung.hash(&mut h);
    h.finish()
}

fn ten_tang(t: Option<TangId>) -> &'static str {
    match t {
        None => "chung",
        Some(TangId::Than) => "Thân",
        Some(TangId::Xuong) => "Xương",
        Some(TangId::Da) => "Da",
        Some(TangId::Mat) => "Mặt",
        Some(TangId::Toc) => "Tóc",
        Some(TangId::Vai) => "Vải",
        Some(TangId::Dong) => "Động",
        Some(TangId::GanDa) => "Gắn da",
        Some(TangId::Ve) => "Vẽ",
    }
}

impl BangBaoLoi {
    /// Gộp `loi` vào `self.nhom` (O(n) trung bình), xếp mới nhất trước.
    pub fn gop(&mut self, loi: &[DongLoi]) {
        self.nhom.clear();
        self.bam.clear();
        for (i, d) in loi.iter().enumerate() {
            let lan = d.lan.max(1);
            let k = khoa(d);
            // Trùng băm nhưng khác nội dung (rất hiếm): dò tuyến tính các nhóm để không gộp nhầm.
            let co = match self.bam.get(&k) {
                Some(&g) if cung(&loi[self.nhom[g].moi_nhat], d) => Some(g),
                Some(_) => self.nhom.iter().position(|n| cung(&loi[n.moi_nhat], d)),
                None => None,
            };
            match co {
                Some(g) => {
                    let n = &mut self.nhom[g];
                    n.moi_nhat = i;
                    n.lan = n.lan.saturating_add(lan);
                }
                None => {
                    self.bam.entry(k).or_insert(self.nhom.len());
                    self.nhom.push(NhomLoi { moi_nhat: i, lan });
                }
            }
        }
        self.nhom.sort_unstable_by(|a, b| b.moi_nhat.cmp(&a.moi_nhat));
    }
}

fn cung(a: &DongLoi, b: &DongLoi) -> bool {
    a.tang == b.tang && a.noi_dung == b.noi_dung
}

impl Bang for BangBaoLoi {
    type Xem = XemBaoLoi;

    fn ten(&self) -> &'static str {
        "bao_loi"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemBaoLoi, ra: &mut Vec<Lenh>) {
        self.gop(&xem.loi);
        self.o_xoa = Rect::NOTHING;
        let tieu_de = if self.nhom.is_empty() { "Báo lỗi".to_owned() } else { format!("Báo lỗi ({})", self.nhom.len()) };
        CollapsingHeader::new(tieu_de).id_salt("bao_loi").default_open(!self.dong_san).show(ui, |ui| {
            let r = ui.add_enabled(!xem.loi.is_empty(), egui::Button::new("Xoá danh sách").small());
            self.o_xoa = r.rect;
            if r.clicked() {
                ra.push(Lenh::Xem(LenhXem::XoaLoi));
            }
            if self.nhom.is_empty() {
                ui.weak("Không có lỗi.");
                return;
            }
            for n in self.nhom.iter().take(TOI_DA) {
                let d = &xem.loi[n.moi_nhat];
                let chu = if n.lan > 1 {
                    format!("[{}] {}  ×{}", ten_tang(d.tang), d.noi_dung, n.lan)
                } else {
                    format!("[{}] {}", ten_tang(d.tang), d.noi_dung)
                };
                ui.add(egui::Label::new(egui::RichText::new(chu).color(ui.visuals().warn_fg_color)).wrap());
            }
            if self.nhom.len() > TOI_DA {
                ui.weak(format!("… còn {} nhóm cũ hơn", self.nhom.len() - TOI_DA));
            }
        });
    }
}
