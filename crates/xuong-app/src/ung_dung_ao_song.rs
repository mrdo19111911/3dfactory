//! Áo đung đưa: mô phỏng mảnh Rộng theo khung (miền Vải `xuong_vai::ao_nhanh::AoNhanh` + `BoRong`), sườn như tóc
//! (`ung_dung_toc_song.rs`). Mặc định TẮT (cả app thật lẫn `--gia`); trạng thái app, không vào dự án.
//! - Dựng: mỗi bộ đã mặc (kho nhớ theo món + thân nghỉ) của tầng Vai (`du_lieu.ao_bo`) → MỘT luồng riêng (`BoRong::moi`
//!   ~3 s) ngay khi mặc xong (đang kéo thanh thì đợi thả tay), kể cả khi ô đang tắt (để ô sớm sáng). Chờ / lỗi (một dòng cảnh báo) → áo LBS như cũ.
//! - Mỗi khung (khi bật, sau `tao_dang_toc_vai`, chỉ khi bản LBS của Vai vừa vào `moi`): tiến vải đúng số giờ thân vừa
//!   đi (`gio`; khung dài thì bước bù như tóc, xem `RongNhanh::buoc`) rồi ghi đè đỉnh các mảnh `ghi_de()` lên bản LBS +
//!   tính lại pháp tuyến; mảnh khác giữ LBS.
//! - Đứng yên (không tư thế nào đang chờ về, không bản Vai mới): vải vẫn rơi theo giờ thật, mỗi khung tự lấy bản LBS từ kho, tới khi
//!   `AoNhanh::da_lang` (≤ 2 s) thì thôi, không tính gì nữa. ĐO 2026-12-17 (ngồi): trước đó vải dừng ngay sau 18 bước đặt lại, vạt treo
//!   cao trung bình 73 cm, 30 % diện tích nằm ngang giữa không trung; lắng xong 44 cm, 2 %.
//! - Khi cần đặt lại (như tóc: đổi clip, tua, về dáng nghỉ, hoàn tác/làm lại, bật lại, vừa dựng; và khi thân NHẢY tư thế:
//!   nhanh hơn `TOC_DO_NHAY`, như clip có cuối vòng khác đầu vòng) gọi `AoNhanh::dat_lai` (mảnh về theo da, vận tốc 0) rồi
//!   bước như thường. Clip lặp trơn thì không đặt lại. Xuất: không đổi (dáng nghỉ + da).
//! - Đặt lại = 18 bước bộ giải (60-90 ms) nên chạy ở luồng nền (`nen`; ĐO 2026-12-17: trước đó đứng ~180 ms mỗi lần bấm động
//!   tác, phần lớn là đợi luồng dựng bộ giải mới lúc thả ghim). Đợi tư thế mới của Dong về mới bắt đầu (tư thế cũ đặt lại là
//!   phí). Trong lúc đó áo LBS; luồng nền đặt lại rồi bước bù tới giờ hiện tại (đứng yên thì cho rơi trước ~nửa giây, khỏi hiện cảnh vạt treo), rồi áo trộn từ LBS sang mô phỏng `KHUNG_TRON` khung.
use crate::kieu::{KetQuaTang, LoiApp, LuoiVe, TangId};
use crate::ung_dung::UngDungXuong;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Instant;
use xuong_kieu::kieu::{phap_tuyen, Mat4, NhanVat, Vec3};
use xuong_vai::ao_nhanh::{AoNhanh, BoRong};
use xuong_vai::kieu::{BoDo, ThanMac};
use xuong_vai::lop_duoi::LopDuoi;
use xuong_vai::mac_khung::DT;
use xuong_vai::rong_nhanh::BUOC_BU_TOI_DA;

/// Thân dời nhanh hơn mức này (m/s theo giờ clip) = nhảy tư thế, không phải chuyển động. ĐO 2026-12-17 (đầu viên nang dời xa
/// nhất): đi bộ 2,9, ngồi 1,8, chạy 5,5 m/s, lúc các clip đó lặp không nhanh hơn; chỗ nhảy trong clip quay người 37 m/s.
const TOC_DO_NHAY: f32 = 10.0;

/// Số lượt bước bù tối đa của luồng đặt lại (máy chậm hơn giờ thật thì không đuổi mãi; đứng yên thì chạy đủ: 8 × 4 bước ≈ 0,5 s rơi).
const BU_TOI_DA: usize = 8;
/// Số khung trộn từ LBS sang mô phỏng sau khi đặt lại xong.
const KHUNG_TRON: f32 = 8.0;

type BoAo = Vec<Option<(AoNhanh, LopDuoi)>>;
type DungAo = Result<BoAo, String>;

/// Trạng thái áo đung đưa.
#[derive(Default)]
pub struct AoSongApp {
    pub bat: bool,
    /// Địa chỉ Arc các bộ đã mặc của `ao`/`dang_dung`.
    khoa: Option<Vec<usize>>,
    dang_dung: Option<JoinHandle<DungAo>>,
    /// Một `AoNhanh` (đã bật mô phỏng) + lớp đồ ôm bên dưới mỗi lưới Vai.
    ao: Option<BoAo>,
    /// Đặt lại (`AoNhanh::dat_lai`, 18 bước bộ giải ≈ 60-170 ms) chạy ở luồng nền: `ao` nằm trong đó tới khi xong; lúc ấy áo LBS.
    nen: Option<JoinHandle<BoAo>>,
    /// Tư thế mới nhất khung chính đưa cho luồng nền: xong đặt lại, nó bước bù tới tư thế này (khung chính khỏi bước bù 4 bước).
    tu_the: Arc<Mutex<Arc<Vec<Mat4>>>>,
    /// Đã chờ tư thế mới của Dong về chưa: thế hệ Dong bị làm bẩn lúc khung đầu cần đặt lại (None = chưa ghi).
    cho_dong: Option<u64>,
    /// Phần mô phỏng trong áo hiện ra (0 = LBS, 1 = mô phỏng): tăng dần sau mỗi lần đặt lại xong.
    tron: f32,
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
        self.ao.is_some() || self.nen.is_some()
    }
}

/// BLOCKING (luồng nền): `AoNhanh` + `BoRong` cho từng bộ.
fn dung(bo: &[Option<Arc<BoDo>>], than: &[Vec3], nv: &NhanVat) -> DungAo {
    let da = nv.da.as_ref().ok_or("nhân vật chưa có da")?;
    let t = ThanMac { dinh: than, tam: &nv.tam, khung: &nv.khung, da, moc: &[] };
    Ok(bo.iter().map(|b| b.as_deref().map(|b| {
        let (mut a, mut br) = (AoNhanh::moi(b, &t), BoRong::moi(b, &t));
        let duoi = LopDuoi::moi(b, br.manh.iter().map(|(i, r)| (*i, &r.xa_ghim[..])));
        br.manh.iter_mut().for_each(|m| m.1.khong_cho_dung());
        a.bat_mo_phong(br);
        (a, duoi)
    })).collect())
}

/// BLOCKING (luồng nền): đặt lại ở `mt` rồi bước bù tới tư thế `moi_nhat` (bộ giải nhanh hơn giờ thật ~3 lần nên đuổi kịp): khung chính
/// nhận về chỉ bước như thường. Thân vẫn ở `mt` (đứng yên) thì bước đủ `BU_TOI_DA` lượt: vải đã rơi gần tới nơi mới hiện ra.
fn dat_lai_nen(mut v: BoAo, mt: Arc<Vec<Mat4>>, moi_nhat: &Mutex<Arc<Vec<Mat4>>>) -> BoAo {
    let t = Instant::now();
    v.iter_mut().flatten().for_each(|(a, _)| a.dat_lai(&mt));
    let mut da_chay = 0.0;
    for _ in 0..BU_TOI_DA {
        let m = moi_nhat.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let (yen, tre, dai) = (Arc::ptr_eq(&m, &mt), t.elapsed().as_secs_f32() - da_chay, BUOC_BU_TOI_DA as f32 * DT);
        if !yen && tre < 1.5 * DT {
            break;
        }
        let dt = if yen { dai } else { tre.min(dai) };
        v.iter_mut().flatten().for_each(|(a, _)| drop(a.buoc(&m, dt)));
        da_chay += dt;
    }
    v
}

/// Ghép đỉnh các mảnh mô phỏng (`ra`) vào lưới gộp `l` (đang là bản LBS) qua `LopDuoi`, tính lại pháp tuyến.
/// `w` < 1: trộn bản mô phỏng với LBS (vừa xong đặt lại: áo đi từ LBS sang mô phỏng êm, không giật).
fn ghi(l: &mut LuoiVe, duoi: &LopDuoi, ra: Vec<(usize, &[Vec3])>, w: f32) {
    if ra.is_empty() {
        return;
    }
    let lbs = (w < 1.0).then(|| l.vi_tri.clone());
    for (i, d) in ra {
        duoi.ghep(i, d, &mut l.vi_tri, &l.phap);
    }
    if let Some(lbs) = lbs {
        l.vi_tri.iter_mut().zip(&lbs).for_each(|(x, b)| *x = *b + (*x - *b) * w);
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
        // Đứng yên: giờ thật không còn lượt gửi thợ nào mang theo (`gui_tho`) nên chảy thẳng vào vải, từng khung một.
        let yen = !self.do_thi.la_ban(TangId::Dong) && !moi.contains_key(&TangId::Vai);
        s.gio = if yen { std::mem::take(&mut s.gio_cho) } else { s.gio };
        let Some((bo, than, nv)) = self.kho.get(&TangId::Vai).and_then(|k| k.du_lieu.ao_bo.clone()) else {
            (s.khoa, s.ao, s.dang_dung, s.loi, s.nen) = (None, None, None, false, None);
            return;
        };
        // Kho vải nhớ bộ đã mặc theo (món, thân): Arc bộ chỉ đổi khi món hoặc thân đổi (tính lại Than giữ nguyên thân → giữ).
        let khoa: Vec<usize> = bo.iter().map(|b| b.as_ref().map_or(0, |b| Arc::as_ptr(b) as usize)).collect();
        if s.khoa.as_ref() != Some(&khoa) {
            (s.khoa, s.ao, s.dang_dung, s.loi, s.nen) = (Some(khoa), None, None, false, None);
        }
        if s.ao.is_none() && s.nen.is_none() && s.dang_dung.is_none() && !s.loi && !self.lich_su.dang_keo() {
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
        if s.nen.as_ref().is_some_and(|h| h.is_finished()) {
            match s.nen.take().map(|h| h.join()) {
                Some(Ok(a)) => (s.ao, s.gio, s.tron) = (Some(a), 0.0, 0.0), // đã bước bù tới tư thế mới nhất
                _ => (s.loi, s.khoa) = (true, None), // luồng đặt lại chết: bỏ bộ áo, dựng lại
            }
        }
        if !s.bat || (self.du_an.clip.is_none() && self.du_an.xoay_tay.is_empty()) {
            (s.can_dat_lai, s.cho_dong) = (true, None);
            return;
        }
        let dong = moi.get(&TangId::Dong).or_else(|| self.kho.get(&TangId::Dong));
        let Some(mt) = dong.and_then(|k| k.du_lieu.ma_tran_da.clone()) else { return };
        let g_dong = dong.map_or(0, |k| k.the_he);
        // Cần đặt lại thì đợi tư thế mới về (tư thế cũ đặt lại là phí, rồi lại nhảy → đặt lại lần nữa).
        if s.nen.is_some() {
            *s.tu_the.lock().unwrap_or_else(|e| e.into_inner()) = mt;
            return;
        }
        if s.can_dat_lai {
            let cho = *s.cho_dong.get_or_insert_with(|| self.do_thi.ban_tu(TangId::Dong));
            if dong.is_some_and(|k| k.the_he < cho) {
                return;
            }
        }
        // Không còn bản Vai mới nào tới (dừng, tua lúc dừng, xoay tay, vừa dựng lại bộ) → tự lấy bản LBS từ kho (thế hệ nhỉnh hơn bản
        // đang hiện để cảnh nhận) để bắt đầu đặt lại, hoặc khi đứng yên mà còn trộn dở / vải chưa lắng.
        let con_roi = yen && (s.tron < 1.0 || s.ao.iter().flatten().flatten().any(|(a, _)| !a.da_lang(&mt)));
        if (s.can_dat_lai || con_roi) && !moi.contains_key(&TangId::Vai) {
            let goc = self.kho.get(&TangId::Vai).filter(|k| s.ao.as_ref().is_some_and(|a| a.len() == k.luoi.len()));
            if let Some(goc) = goc {
                let g = goc.the_he.max(g_dong).max(self.canh.the_he_tang(TangId::Vai).map_or(0, |g| g + 1));
                moi.insert(TangId::Vai, crate::ung_dung_theo::tao_dang(goc, &mt, g));
            }
        }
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
        let (t0, dat_lai) = (Instant::now(), s.can_dat_lai);
        let gio = std::mem::take(&mut s.gio);
        let dt = if dat_lai || gio <= 0.0 { DT } else { gio };
        let nhay = TOC_DO_NHAY * dt * self.toc_do.max(1.0);
        if dat_lai || ao.iter().flatten().any(|(a, _)| a.mo_phong.as_ref().is_some_and(|b| b.vat.doi_xa(&mt) > nhay)) {
            (s.can_dat_lai, s.cho_dong, s.gio) = (false, None, 0.0);
            if let Some(v) = s.ao.take() {
                s.tu_the = Arc::new(Mutex::new(mt.clone()));
                let moi_nhat = s.tu_the.clone();
                s.nen = Some(std::thread::spawn(move || dat_lai_nen(v, mt, &moi_nhat)));
            }
            return;
        }
        s.tron = (s.tron + 1.0 / KHUNG_TRON).min(1.0);
        for (a, l) in ao.iter_mut().zip(kq.luoi.iter_mut()) {
            let Some((a, duoi)) = a else { continue };
            let ra = a.buoc(&mt, dt);
            ghi(l, duoi, ra, s.tron);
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
