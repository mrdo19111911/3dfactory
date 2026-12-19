//! Áo đung đưa: mô phỏng mảnh Rộng theo khung (miền Vải `xuong_vai::ao_nhanh::AoNhanh` + `BoRong`), sườn như tóc
//! (`ung_dung_toc_song.rs`). Mặc định TẮT (cả app thật lẫn `--gia`); trạng thái app, không vào dự án.
//! - Dựng: mỗi bộ đã mặc (kho nhớ theo món + thân nghỉ) của tầng Vai (`du_lieu.ao_bo`) → MỘT luồng riêng (`BoRong::moi`
//!   ~3 s) ngay khi mặc xong (đang kéo thanh thì đợi thả tay), kể cả khi ô đang tắt (để ô sớm sáng). Chờ / lỗi (một dòng cảnh báo) → áo LBS như cũ.
//! - Mỗi khung (khi bật, sau `tao_dang_toc_vai`, chỉ khi bản LBS của Vai vừa vào `moi`): tiến vải đúng số giờ thân vừa
//!   đi (`gio`; khung dài thì bước bù như tóc, xem `RongNhanh::buoc`) rồi ghi đè đỉnh các mảnh `ghi_de()` lên bản LBS +
//!   tính lại pháp tuyến; mảnh khác giữ LBS.
//! - Khi cần đặt lại (như tóc: đổi clip, tua, về dáng nghỉ, hoàn tác/làm lại, bật lại, vừa dựng; và khi thân NHẢY tư thế:
//!   nhanh hơn `TOC_DO_NHAY`, như clip có cuối vòng khác đầu vòng) gọi `AoNhanh::dat_lai` (mảnh về theo da, vận tốc 0) rồi
//!   bước như thường. Clip lặp trơn thì không đặt lại. Xuất: không đổi (dáng nghỉ + da).
use crate::kieu::{KetQuaTang, LoiApp, LuoiVe, TangId};
use crate::ung_dung::UngDungXuong;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Instant;
use xuong_kieu::kieu::{phap_tuyen, NhanVat, Vec3};
use xuong_vai::ao_nhanh::{AoNhanh, BoRong};
use xuong_vai::kieu::{BoDo, ThanMac};
use xuong_vai::lop_duoi::LopDuoi;
use xuong_vai::mac_khung::DT;

/// Thân dời nhanh hơn mức này (m/s theo giờ clip) = nhảy tư thế, không phải chuyển động. ĐO 2026-12-17 (đầu viên nang dời xa
/// nhất): đi bộ 2,9, ngồi 1,8, chạy 5,5 m/s, lúc các clip đó lặp không nhanh hơn; chỗ nhảy trong clip quay người 37 m/s.
const TOC_DO_NHAY: f32 = 10.0;

type DungAo = Result<Vec<Option<(AoNhanh, LopDuoi)>>, String>;

/// Trạng thái áo đung đưa.
#[derive(Default)]
pub struct AoSongApp {
    pub bat: bool,
    /// Địa chỉ Arc các bộ đã mặc của `ao`/`dang_dung`.
    khoa: Option<Vec<usize>>,
    dang_dung: Option<JoinHandle<DungAo>>,
    /// Một `AoNhanh` (đã bật mô phỏng) + lớp đồ ôm bên dưới mỗi lưới Vai.
    ao: Option<Vec<Option<(AoNhanh, LopDuoi)>>>,
    loi: bool,
    pub can_dat_lai: bool,
    cu: (Option<String>, f32),
    /// Giờ (s) `khung` đã cộng nhưng chưa có tư thế nào gửi đi mang theo.
    pub gio_cho: f32,
    /// Giờ (s) giữa tư thế đã bước và tư thế gửi thợ gần nhất (`gui_tho` chuyển từ `gio_cho` sang): tư thế về trễ mấy khung
    /// vẫn đi đúng với giờ của nó. 0 = không ai báo giờ → một bước `DT`.
    pub gio: f32,
    /// Thời gian bước + ghi đỉnh + pháp tuyến của khung gần nhất (ms).
    pub ms: f32,
}

impl AoSongApp {
    pub fn san_sang(&self) -> bool {
        self.ao.is_some()
    }
}

/// BLOCKING (luồng nền): `AoNhanh` + `BoRong` cho từng bộ.
fn dung(bo: &[Option<Arc<BoDo>>], than: &[Vec3], nv: &NhanVat) -> DungAo {
    let da = nv.da.as_ref().ok_or("nhân vật chưa có da")?;
    let t = ThanMac { dinh: than, tam: &nv.tam, khung: &nv.khung, da, moc: &[] };
    Ok(bo.iter().map(|b| b.as_deref().map(|b| {
        let (mut a, br) = (AoNhanh::moi(b, &t), BoRong::moi(b, &t));
        let duoi = LopDuoi::moi(b, br.manh.iter().map(|(i, r)| (*i, &r.xa_ghim[..])));
        a.bat_mo_phong(br);
        (a, duoi)
    })).collect())
}

/// Ghép đỉnh các mảnh mô phỏng (`ra`) vào lưới gộp `l` (đang là bản LBS) qua `LopDuoi`, tính lại pháp tuyến.
fn ghi(l: &mut LuoiVe, duoi: &LopDuoi, ra: Vec<(usize, &[Vec3])>) {
    if ra.is_empty() {
        return;
    }
    for (i, d) in ra {
        duoi.ghep(i, d, &mut l.vi_tri, &l.phap);
    }
    phap_tuyen(&l.vi_tri, &l.tam, &mut l.phap);
}

impl UngDungXuong {
    /// Gọi trong `khung` ngay sau `tao_dang_toc_vai`. Không chặn: chỉ thăm dò luồng dựng.
    pub fn buoc_ao_song(&mut self, moi: &mut BTreeMap<TangId, KetQuaTang>) {
        let s = &mut self.ao_song;
        let cu = (self.du_an.clip.clone(), self.du_an.giay);
        if cu.0 != s.cu.0 || (!self.dang_phat && cu.1 != s.cu.1) {
            s.can_dat_lai = true;
        }
        s.cu = cu;
        let Some((bo, than, nv)) = self.kho.get(&TangId::Vai).and_then(|k| k.du_lieu.ao_bo.clone()) else {
            (s.khoa, s.ao, s.dang_dung, s.loi) = (None, None, None, false);
            return;
        };
        // Kho vải nhớ bộ đã mặc theo (món, thân): Arc bộ chỉ đổi khi món hoặc thân đổi (tính lại Than giữ nguyên thân → giữ).
        let khoa: Vec<usize> = bo.iter().map(|b| b.as_ref().map_or(0, |b| Arc::as_ptr(b) as usize)).collect();
        if s.khoa.as_ref() != Some(&khoa) {
            (s.khoa, s.ao, s.dang_dung, s.loi) = (Some(khoa), None, None, false);
        }
        if s.ao.is_none() && s.dang_dung.is_none() && !s.loi && !self.lich_su.dang_keo() {
            let (b, t) = (bo.clone(), than.clone());
            s.dang_dung = Some(std::thread::spawn(move || dung(&b, &t, &nv)));
        }
        if s.dang_dung.as_ref().is_some_and(|h| h.is_finished()) {
            match s.dang_dung.take().map(|h| h.join().unwrap_or_else(|p| Err(crate::loi::thong_diep(&*p)))) {
                Some(Ok(a)) => (s.ao, s.can_dat_lai) = (Some(a), true),
                Some(Err(e)) => {
                    s.loi = true;
                    self.nhat_ky.ghi(&LoiApp::Tang { tang: TangId::Vai, noi_dung: format!("không dựng được áo đung đưa, áo theo da thân: {e}") });
                }
                None => {}
            }
        }
        if !s.bat || (self.du_an.clip.is_none() && self.du_an.xoay_tay.is_empty()) {
            s.can_dat_lai = true;
            return;
        }
        let Some(mt) = moi.get(&TangId::Dong).or_else(|| self.kho.get(&TangId::Dong)).and_then(|k| k.du_lieu.ma_tran_da.clone()) else { return };
        let (Some(ao), Some(kq)) = (s.ao.as_mut(), moi.get_mut(&TangId::Vai)) else { return };
        if kq.luoi.len() != ao.len() {
            return;
        }
        // Mảnh rộng lỗi (khởi tạo / bộ giải) → bỏ khỏi mô phỏng, về LBS.
        for (a, b) in ao.iter_mut().zip(bo.iter()) {
            let (Some(br), Some(b)) = (a.as_mut().and_then(|a| a.0.mo_phong.as_mut()), b) else { continue };
            for (i, r) in br.manh.iter().filter(|x| x.1.loi.is_some()) {
                self.nhat_ky.ghi(&LoiApp::Tang { tang: TangId::Vai, noi_dung: format!("áo đung đưa: mảnh '{}' lỗi ({}), theo da thân", b.manh[*i].ten, r.loi.as_deref().unwrap_or("")) });
            }
            br.manh.retain(|x| x.1.loi.is_none());
        }
        let t0 = Instant::now();
        let dat_lai = std::mem::take(&mut s.can_dat_lai);
        let gio = std::mem::take(&mut s.gio);
        let dt = if dat_lai || gio <= 0.0 { DT } else { gio };
        let nhay = TOC_DO_NHAY * dt * self.toc_do.max(1.0);
        for (a, l) in ao.iter_mut().zip(kq.luoi.iter_mut()) {
            let Some((a, duoi)) = a else { continue };
            if dat_lai || a.mo_phong.as_ref().is_some_and(|b| b.vat.doi_xa(&mt) > nhay) {
                a.dat_lai(&mt);
            }
            let ra = a.buoc(&mt, dt);
            ghi(l, duoi, ra);
        }
        s.ms = t0.elapsed().as_secs_f32() * 1e3;
    }

    /// Lý do ô "Áo đung đưa" chưa dùng được (`None` = dùng được).
    pub fn ao_cho(&self) -> Option<String> {
        let k = self.kho.get(&TangId::Vai);
        let chu = if self.ao_song.san_sang() {
            return None;
        } else if k.is_some_and(|k| k.du_lieu.ao_bo.is_some()) && !self.ao_song.loi {
            "đang chuẩn bị…"
        } else if k.is_some_and(|k| !k.luoi.is_empty()) {
            "không mô phỏng được"
        } else {
            "chưa mặc áo"
        };
        Some(chu.into())
    }
}
