//! Tóc đung đưa (vật lý theo khung, miền Tóc–vải `xuong_toc::toc_khung::TocSong`) khi nhân vật chuyển động.
//! - Dựng: mỗi (lưới tóc đã đặt lên đầu, nhân vật) của kết quả tầng Toc (`du_lieu.toc_tho`) → MỘT luồng riêng chạy
//!   `them_xuong` + `TocSong::moi` (~2–3 s); trong lúc chờ (hoặc lỗi → một dòng cảnh báo) tóc cứng theo Head (LBS).
//!   Kết quả Toc mới mà đầu vào trùng GIÁ TRỊ (`cung_dau_vao`) thì giữ bản đang có: vd 52 hình mặt xong ở luồng nền →
//!   cả chuỗi tầng tính lại, tóc trùng từng đỉnh, thân chỉ xê môi ≤ 0,5 mm — không bỏ tóc sống ~1,5 s giữa lúc đi.
//! - Mỗi khung (sau `tao_dang_toc_vai`, chỉ khi bản LBS của Toc vừa vào `moi`): tích luỹ giờ thật, bước con
//!   `DT_CHUAN` (tối đa `BUOC_TOI_DA`), thay vị trí đỉnh + xoay pháp tuyến nghỉ theo da. Áo, xuất, dáng nghỉ: giữ nguyên.
//! - `dat_lai` khi: tóc/thân mới dựng xong, đổi clip, tua (giờ đổi lúc không phát), về dáng nghỉ, hoàn tác/làm lại,
//!   bật lại sau khi tắt.
use crate::kieu::{KetQuaTang, LoiApp, TangId};
use crate::ung_dung::UngDungXuong;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Instant;
use xuong_kieu::kieu::{lbs, NhanVat, TuThe, Vec3};
use xuong_toc::kieu::{LuoiToc, DT_CHUAN};
use xuong_toc::toc_khung::TocSong;

/// Số bước con tối đa mỗi khung (khung chậm không bước bù dồn → không xoắn).
pub const BUOC_TOI_DA: u32 = 4;

/// Trạng thái tóc đung đưa (trạng thái app, không vào dự án). `bat` mặc định tắt; app thật bật ở `dung_app_tai`.
#[derive(Default)]
pub struct TocSongApp {
    pub bat: bool,
    /// (lưới, nhân vật) mà `song`/`dang_dung` dựng từ đó.
    nguon: Option<(Arc<LuoiToc>, Arc<NhanVat>)>,
    /// Kết quả Toc đã xét (giữ Arc để so địa chỉ mỗi khung; chỉ so giá trị khi địa chỉ đổi).
    xet: Option<(Arc<LuoiToc>, Arc<NhanVat>)>,
    dang_dung: Option<JoinHandle<Result<TocSong, String>>>,
    song: Option<TocSong>,
    pub can_dat_lai: bool,
    /// Đặt lại chỉ khi tầng Dong đã có thế hệ ≥ mức này (= tư thế của clip/giây mới đã về, không đặt theo dáng cũ).
    cho_dong: u64,
    /// Số lần đã đặt lại tóc (cho test đếm).
    pub so_dat_lai: u32,
    tich: f32,
    luc: Option<Instant>,
    /// (clip, giờ) đã thấy ở lần gọi trước.
    cu: (Option<String>, f32),
    than: Vec<Vec3>,
    /// Thời gian bước + pháp tuyến của khung gần nhất (ms).
    pub ms: f32,
    /// ms từng pha của khung gần nhất (đo; cộng dồn qua các bước con).
    pub pha: PhaToc,
}

/// ms từng pha tóc sống của một khung: LBS thân (khi thiếu `dinh_gan`), lò xo, gắn da, đẩy khỏi thân, pháp tuyến; đếm.
#[derive(Clone, Copy, Debug, Default)]
pub struct PhaToc {
    pub lbs_than: f32,
    pub lo_xo: f32,
    pub gan_da: f32,
    pub day: f32,
    pub phap: f32,
    pub so_buoc: u32,
    /// Số lượt đo đỉnh tóc (đi bộ trên thân) của bộ đẩy, cộng các bước con.
    pub so_xet: u32,
}

/// `TocSong::buoc` tách pha (cùng thứ tự gọi ⇒ cùng kết quả từng bit), cộng ms vào `pha`.
fn buoc_do(song: &mut TocSong, tt: &TuThe, than: &[Vec3], dt: f32, pha: &mut PhaToc) {
    let ms = |t: Instant| t.elapsed().as_secs_f32() * 1e3;
    let t = Instant::now();
    song.dat_than(tt);
    song.lo_xo(dt);
    pha.lo_xo += ms(t);
    let t = Instant::now();
    song.gan_da();
    pha.gan_da += ms(t);
    let t = Instant::now();
    pha.so_xet += song.day_toi(than).so_xet;
    pha.day += ms(t);
    pha.so_buoc += 1;
}

impl TocSongApp {
    /// Đã dựng xong và đang dùng được.
    pub fn san_sang(&self) -> bool {
        self.song.is_some()
    }
    /// Đỉnh tóc sống của khung gần nhất (cho test/đo).
    pub fn ra(&self) -> Option<&[Vec3]> {
        self.song.as_ref().map(|s| s.ra())
    }
}

/// `TocSong` dựng từ (t0, n0) dùng được cho (t, n): lưới tóc, khung, da, tam giác thân trùng; đỉnh thân lệch ≤ `HO_GOC`
/// (khe hở nghỉ tóc–collider: lệch ít hơn thì tư thế nghỉ vẫn không va chạm). Chỉ chạy khi kết quả Toc đổi.
fn cung_dau_vao(t0: &LuoiToc, n0: &NhanVat, t: &LuoiToc, n: &NhanVat) -> bool {
    let gan = |a: &[Vec3], b: &[Vec3]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.distance(*y) <= xuong_toc::va_cham_toc::HO_GOC);
    t0 == t && n0.khung == n.khung && n0.da == n.da && n0.tam == n.tam && gan(&n0.dinh, &n.dinh)
}

impl UngDungXuong {
    /// Gọi trong `khung` ngay sau `tao_dang_toc_vai`. Không chặn: chỉ thăm dò luồng dựng.
    pub fn buoc_toc_song(&mut self, moi: &mut BTreeMap<TangId, KetQuaTang>) {
        let ts = &mut self.toc_song;
        let cu = (self.du_an.clip.clone(), self.du_an.giay);
        if cu.0 != ts.cu.0 || (!self.dang_phat && cu.1 != ts.cu.1) {
            (ts.can_dat_lai, ts.cho_dong) = (true, self.do_thi.the_he());
        }
        ts.cu = cu;
        if !ts.bat || (self.du_an.clip.is_none() && self.du_an.xoay_tay.is_empty()) {
            ts.can_dat_lai = true;
            return;
        }
        // Dựng (một lần cho mỗi tóc + thân) ở luồng riêng.
        let Some((toc, nv)) = self.kho.get(&TangId::Toc).and_then(|k| k.du_lieu.toc_tho.clone()) else {
            (ts.nguon, ts.xet, ts.song, ts.dang_dung) = (None, None, None, None);
            return;
        };
        if !ts.xet.as_ref().is_some_and(|(t, n)| Arc::ptr_eq(t, &toc) && Arc::ptr_eq(n, &nv)) {
            ts.xet = Some((toc.clone(), nv.clone()));
            if !ts.nguon.as_ref().is_some_and(|(t0, n0)| cung_dau_vao(t0, n0, &toc, &nv)) {
                (ts.nguon, ts.song) = (Some((toc.clone(), nv.clone())), None);
                ts.dang_dung = Some(std::thread::spawn(move || {
                    let tc = xuong_toc::nguon_toc::them_xuong(LuoiToc::clone(&toc), &nv, &[])?;
                    TocSong::moi(&tc.luoi, &tc.ket_qua, &nv)
                }));
            }
        }
        if ts.dang_dung.as_ref().is_some_and(|h| h.is_finished()) {
            let kq = ts.dang_dung.take().map(|h| h.join().unwrap_or_else(|p| Err(crate::loi::thong_diep(&*p))));
            match kq {
                Some(Ok(s)) => (ts.song, ts.can_dat_lai) = (Some(s), true),
                Some(Err(e)) => self.nhat_ky.ghi(&LoiApp::Tang { tang: TangId::Toc, noi_dung: format!("không dựng được tóc đung đưa, dùng tóc cứng theo đầu: {e}") }),
                None => {}
            }
        }
        // Một khung vật lý, chỉ khi bản LBS của tóc vừa được đưa vào `moi`.
        let (Some(song), Some(kq)) = (ts.song.as_mut(), moi.get_mut(&TangId::Toc)) else { return };
        let Some(tt) = self.kho.get(&TangId::Dong).and_then(|k| k.du_lieu.tu_the.clone()) else { return };
        let Some(nv) = self.kho.get(&TangId::Xuong).and_then(|k| k.du_lieu.nhan_vat.clone()) else { return };
        let t0 = Instant::now();
        ts.pha = PhaToc::default();
        let than: &[Vec3] = match self.kho.get(&TangId::GanDa).and_then(|k| k.du_lieu.dinh_gan.as_deref()) {
            Some(d) if d.len() == nv.dinh.len() => d,
            _ => {
                lbs(&nv, &tt, &mut ts.than);
                ts.pha.lbs_than = t0.elapsed().as_secs_f32() * 1e3;
                &ts.than
            }
        };
        let dt = ts.luc.map_or(DT_CHUAN, |l| t0.duration_since(l).as_secs_f32());
        ts.luc = Some(t0);
        ts.tich = (ts.tich + dt).min(BUOC_TOI_DA as f32 * DT_CHUAN);
        // làm tròn (không cắt): màn hình 60 Hz luôn đúng một bước mỗi khung thay vì lúc 0 lúc 2
        let mut n = (ts.tich / DT_CHUAN).round() as u32;
        ts.tich -= n as f32 * DT_CHUAN;
        let dong_moi = self.kho.get(&TangId::Dong).is_some_and(|k| k.the_he >= ts.cho_dong);
        if ts.can_dat_lai && dong_moi {
            song.dat_lai(&tt);
            ts.so_dat_lai += 1;
            (ts.can_dat_lai, n) = (false, n.max(1)); // `ra` cũ không hợp tư thế mới: bước ít nhất một lần
        }
        if n == 0 {
            buoc_do(song, &tt, than, 0.0, &mut ts.pha); // khung nhanh hơn một bước: tóc vẫn theo đầu của khung này, không trễ lại
        }
        for _ in 0..n {
            buoc_do(song, &tt, than, DT_CHUAN, &mut ts.pha);
        }
        let nghi = self.kho.get(&TangId::Toc).and_then(|k| k.luoi.first()).map_or(&[][..], |l| &l.phap);
        match kq.luoi.as_mut_slice() {
            [l] if l.vi_tri.len() == song.ra().len() && nghi.len() == song.ra().len() => {
                l.vi_tri.copy_from_slice(song.ra());
                let t = Instant::now();
                song.phap(nghi, &mut l.phap);
                ts.pha.phap = t.elapsed().as_secs_f32() * 1e3;
                l.dong = true;
            }
            _ => {
                ts.song = None; // lưới lệch (không xảy ra khi tc.luoi trùng lưới tầng Toc): bỏ, giữ LBS
                self.nhat_ky.ghi(&LoiApp::Tang { tang: TangId::Toc, noi_dung: "tóc đung đưa lệch lưới tóc, dùng tóc cứng theo đầu".into() });
            }
        }
        ts.ms = t0.elapsed().as_secs_f32() * 1e3;
    }
}
