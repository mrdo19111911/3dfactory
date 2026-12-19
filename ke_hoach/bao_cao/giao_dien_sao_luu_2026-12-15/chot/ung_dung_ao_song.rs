//! Áo đung đưa: mô phỏng mảnh Rộng theo khung (miền Vải `xuong_vai::ao_nhanh::AoNhanh` + `BoRong`), sườn như tóc
//! (`ung_dung_toc_song.rs`). Mặc định TẮT (cả app thật lẫn `--gia`); trạng thái app, không vào dự án.
//! - Dựng: mỗi bộ đã mặc (kho nhớ theo món + thân nghỉ) của tầng Vai (`du_lieu.ao_bo`) → MỘT luồng riêng (`BoRong::moi`
//!   ~3 s) ngay khi mặc xong, kể cả khi ô đang tắt (để ô sớm sáng). Chờ / lỗi (một dòng cảnh báo) → áo LBS như cũ.
//! - Mỗi khung (khi bật, sau `tao_dang_toc_vai`, chỉ khi bản LBS của Vai vừa vào `moi`): ĐÚNG MỘT bước `DT` rồi ghi
//!   đè đỉnh các mảnh `ghi_de()` lên bản LBS + tính lại pháp tuyến; mảnh khác giữ LBS. Khác tóc (không tích luỹ giờ,
//!   không bước bù): váy ~14–20 ms/bước release, bước bù làm khung chậm thêm → xoáy tới 4 bước/khung; đổi lại khung
//!   < 60/s thì vải chạy chậm hơn thật.
//! - `AoNhanh` không có `dat_lai`: khi cần đặt lại (như tóc: đổi clip, tua, về dáng nghỉ, hoàn tác/làm lại, bật lại,
//!   vừa dựng) ma trận đưa vào mô phỏng trượt dần từ ma trận cũ sang ma trận khung trong `BUOC_DUOI` bước, trong lúc
//!   đó vẫn hiện LBS (đỡ giật / xuyên khi tư thế nhảy). Xuất: không đổi (dáng nghỉ + da).
use crate::kieu::{KetQuaTang, LoiApp, LuoiVe, TangId};
use crate::ung_dung::UngDungXuong;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Instant;
use xuong_kieu::kieu::{phap_tuyen, Mat4, NhanVat, Vec3};
use xuong_vai::ao_nhanh::{AoNhanh, BoRong};
use xuong_vai::kieu::{BoDo, ThanMac};
use xuong_vai::mac_khung::DT;

/// Số bước trượt ma trận sau khi đặt lại.
const BUOC_DUOI: u32 = 12;

type DungAo = Result<Vec<Option<AoNhanh>>, String>;

/// Trạng thái áo đung đưa.
#[derive(Default)]
pub struct AoSongApp {
    pub bat: bool,
    /// Địa chỉ Arc các bộ đã mặc của `ao`/`dang_dung`.
    khoa: Option<Vec<usize>>,
    dang_dung: Option<JoinHandle<DungAo>>,
    /// Một `AoNhanh` (đã bật mô phỏng) mỗi lưới Vai.
    ao: Option<Vec<Option<AoNhanh>>>,
    loi: bool,
    pub can_dat_lai: bool,
    cu: (Option<String>, f32),
    /// Ma trận đưa vào mô phỏng ở bước gần nhất; (ma trận đầu dải trượt, số bước đã trượt).
    mt: Vec<Mat4>,
    duoi: (Vec<Mat4>, u32),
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
        let mut a = AoNhanh::moi(b, &t);
        a.bat_mo_phong(BoRong::moi(b, &t));
        a
    })).collect())
}

/// Chép đỉnh các mảnh mô phỏng (`ra`) vào lưới gộp `l` (mảnh nối tiếp theo thứ tự `bo.manh`), tính lại pháp tuyến.
fn ghi(l: &mut LuoiVe, bo: &BoDo, ra: Vec<(usize, &[Vec3])>) {
    if ra.is_empty() {
        return;
    }
    for (i, d) in ra {
        let dau: usize = bo.manh[..i].iter().map(|m| m.dinh.len()).sum();
        if let Some(o) = l.vi_tri.get_mut(dau..dau + d.len()) {
            o.copy_from_slice(d);
        }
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
            (s.khoa, s.ao, s.loi) = (Some(khoa), None, false);
            let (b, t) = (bo.clone(), than.clone());
            s.dang_dung = Some(std::thread::spawn(move || dung(&b, &t, &nv)));
        }
        if s.dang_dung.as_ref().is_some_and(|h| h.is_finished()) {
            match s.dang_dung.take().map(|h| h.join().unwrap_or_else(|p| Err(crate::loi::thong_diep(&*p)))) {
                Some(Ok(a)) => (s.ao, s.mt) = (Some(a), Vec::new()),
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
            let (Some(br), Some(b)) = (a.as_mut().and_then(|a| a.mo_phong.as_mut()), b) else { continue };
            for (i, r) in br.manh.iter().filter(|x| x.1.loi.is_some()) {
                self.nhat_ky.ghi(&LoiApp::Tang { tang: TangId::Vai, noi_dung: format!("áo đung đưa: mảnh '{}' lỗi ({}), theo da thân", b.manh[*i].ten, r.loi.as_deref().unwrap_or("")) });
            }
            br.manh.retain(|x| x.1.loi.is_none());
        }
        let t0 = Instant::now();
        if s.mt.len() != mt.len() {
            (s.mt, s.can_dat_lai) = (vec![Mat4::IDENTITY; mt.len()], true); // vừa dựng: mô phỏng ở dáng nghỉ
        }
        if s.can_dat_lai {
            (s.duoi, s.can_dat_lai) = ((s.mt.clone(), 0), false);
        }
        s.duoi.1 += 1;
        let w = (s.duoi.1 as f32 / BUOC_DUOI as f32).min(1.0);
        for (m, (a, b)) in s.mt.iter_mut().zip(s.duoi.0.iter().zip(mt.iter())) {
            *m = *a * (1.0 - w) + *b * w;
        }
        for ((a, l), b) in ao.iter_mut().zip(kq.luoi.iter_mut()).zip(bo.iter()) {
            let (Some(a), Some(b)) = (a, b) else { continue };
            let ra = a.buoc(&s.mt, DT);
            if s.duoi.1 >= BUOC_DUOI {
                ghi(l, b, ra);
            }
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
