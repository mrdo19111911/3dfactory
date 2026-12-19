//! Phần nạp file của `XemNhanVat`: dò bản mới theo (giờ sửa, cỡ), nạp lại và giữ lựa chọn của người dùng.

use super::{hop_bao, DauTep, XemNhanVat};
use crate::bang::TrangThai;
use crate::doc;
use crate::kieu::NhanVat;
use std::path::Path;
use std::time::Instant;

/// File đọc lỗi mà dấu (giờ sửa, cỡ) không đổi thì chờ ngần này lượt dò rồi mới đọc lại.
const LUOT_THU_LAI: u32 = 4;

fn dau_tep(tep: &Path) -> Option<DauTep> {
    let m = std::fs::metadata(tep).ok()?;
    Some((m.modified().ok()?, m.len()))
}

impl XemNhanVat {
    pub(super) fn dat_tin(&mut self, trang_thai: &str) {
        self.tin.tep = self.tep.as_ref().map(|t| t.display().to_string()).unwrap_or_else(|| "(giả)".into());
        self.tin.trang_thai = trang_thai.into();
        self.tin.xuong_moi_dinh = self.nv.da.as_ref().map(|d| d.nhieu_nhat()).unwrap_or(0);
    }

    /// `XUONG_XEM_GIAY=<t>`: đứng yên ở thời điểm t của hoạt ảnh (đặt lại sau mỗi lần nạp).
    pub(super) fn giu_giay(&mut self) {
        if let Some(t) = crate::ve::tat_dinh::cau_hinh().giay {
            self.tt.giay = t;
            self.tt.phat = false;
        }
    }

    /// Thay nhân vật đang hiện, giữ lại các lựa chọn của người dùng theo tên.
    fn thay(&mut self, moi: NhanVat) {
        let mut tt = TrangThai::moi(&moi);
        // lần nạp đầu thay cho nhân vật giả: không có gì của người dùng để giữ
        if self.so_lan_nap > 0 {
            tt.ke_thua(&self.tt, &self.nv, &moi);
        }
        tt.lenh_cam = None;
        self.tt = tt;
        self.giu_giay();
        self.hop = hop_bao(&moi.dinh);
        self.tu_the = moi.tu_the_nghi();
        self.nv = moi;
        self.the_he += 1;
        self.so_lan_nap += 1;
        self.can_gan = true;
        self.tin.ms_gan_da = 0.0;
    }

    /// Xem file có bản mới không; có thì nạp. File hỏng / đang ghi dở thì giữ nhân vật cũ, báo lỗi và thử lại sau.
    pub(super) fn do_tep(&mut self) {
        let Some(tep) = self.tep.clone() else { return };
        let Some(dau) = dau_tep(&tep) else {
            if self.dau.is_none() {
                self.dat_tin("đang chờ file…");
            }
            return;
        };
        if self.dau == Some(dau) {
            return;
        }
        if let Some((d, luot)) = &mut self.dau_loi {
            if *d == dau && *luot < LUOT_THU_LAI {
                *luot += 1;
                return;
            }
        }
        let t0 = Instant::now();
        match doc::doc_glb(&tep) {
            Ok(nv) => {
                self.thay(nv);
                self.dau = Some(dau);
                self.dau_loi = None;
                let ms = t0.elapsed().as_secs_f32() * 1000.0;
                self.dat_tin(&format!("đã nạp lần {} trong {ms:.0} ms", self.so_lan_nap));
                let (nv, n) = (&self.nv, self.so_lan_nap);
                eprintln!(
                    "xuong-xem: nạp lần {n} {} trong {ms:.0} ms — {} đỉnh, {} tam giác, {} xương, {} xương mỗi đỉnh, {} hoạt ảnh",
                    tep.display(),
                    nv.dinh.len(),
                    nv.tam.len(),
                    nv.xuong.len(),
                    self.tin.xuong_moi_dinh,
                    nv.hoat_anh.len()
                );
            }
            Err(loi) => {
                self.dau_loi = Some((dau, 0));
                self.dat_tin(&format!("LỖI ĐỌC (giữ bản cũ): {loi}"));
                eprintln!("xuong-xem: LỖI ĐỌC, giữ nhân vật cũ: {loi}");
            }
        }
    }
}
