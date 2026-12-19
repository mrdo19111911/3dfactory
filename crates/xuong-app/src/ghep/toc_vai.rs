//! GD-7.5 — Ghép tầng tóc (TOC) và quần áo (VAI) qua `KhoToc` / `KhoVai` (`kieu_ghep.rs`).
//! TẦNG GIẢ: hai trait này do app định vì TOC chưa xuất "danh mục kiểu tóc + lưới theo id" và VAI chưa có "mặc món
//! lên thân → lưới" (VAI-3.5 còn trượt); bản giả ở `gia_ghep.rs`. Khi miền có hàm thật chỉ cần cài hai trait.
//! - `Toc` (đọc Than, Xuong): `DuAn::toc` → lưới tóc trên nhân vật (không tóc → không lưới). Đổi tóc chỉ làm bẩn
//!   Toc → Ve.
//! - `Vai` (đọc Than, Xuong, Da): mỗi món trong `DuAn::do_mac` (thứ tự tên) → một lưới mặc lên thân nghỉ; bật/tắt
//!   mô phỏng = MỘT lệnh `BatMoPhongVai` (chỉ làm bẩn Vai → Ve).
//! Lưới vẫn ở tư thế nghỉ; mỗi lưới kèm da theo khung thân (`du_lieu.da_luoi`, cùng chỉ số `luoi`) để app tạo
//! dáng theo Dong (`ung_dung_theo.rs`, LBS cứng, không vật lý) và xuất kèm. Không dựng được da → `None` IM LẶNG.
use super::mau_ao::MauAo;
use super::phan_glb::PhanTep;
use crate::kieu::{DuAn, KetQuaTang, LoiApp, MayTang, TangId};
use crate::kieu_ghep::{mo_phong_cua, CheDa, KhoToc, KhoVai};
use crate::kieu::LuoiVe;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use xuong_kieu::kieu::{Da, NhanVat, TenVrm, Vec3};
use xuong_toc::day_mat::{nang_mat, DoMat};
use xuong_toc::nang_chan::{nang_va_day, DauNang, KHE};
use xuong_vai::chuyen_trong_so::{da_mot_xuong, thu_chuyen_trong_so};
use xuong_vai::kieu::{Manh, ThanMac};

/// Da (theo khung thân) cho lưới tóc `l`: cả lưới theo xương Head, trọng số 1. Không có Head → `None`.
pub fn da_toc(l: &LuoiVe, nv: &NhanVat) -> Option<Da> {
    let h = nv.khung.vrm_xuong(TenVrm::Head)? as u32;
    Some(da_mot_xuong(l.vi_tri.len(), h))
}

/// Da cho lưới áo `l` chuyển từ da thân (thân nghỉ `than`) qua `xuong_vai::chuyen_trong_so::thu_chuyen_trong_so`.
/// Lỗi / da không hợp lệ (hàng rỗng, Σw ≠ 1, sai số đỉnh) → `None`.
pub fn da_vai(l: &LuoiVe, nv: &NhanVat, than: &[Vec3]) -> Option<Da> {
    let da = nv.da.as_ref()?;
    let m = Manh { dinh: l.vi_tri.clone(), tam: l.tam.clone(), ..Default::default() };
    let t = ThanMac { dinh: than, tam: &nv.tam, khung: &nv.khung, da, moc: &[] };
    hop_le(thu_chuyen_trong_so(&m, &t).ok()?.da, l, nv)
}

/// `d` hợp lệ cho lưới `l`: đủ đỉnh, không hàng rỗng, Σw ≈ 1, xương trong khung thân. Không → `None`.
fn hop_le(d: Da, l: &LuoiVe, nv: &NhanVat) -> Option<Da> {
    let ok = d.so_dinh() == l.vi_tri.len()
        && (0..d.so_dinh()).all(|i| {
            let (xs, ws) = d.hang(i);
            !xs.is_empty() && (ws.iter().sum::<f32>() - 1.0).abs() < 1e-3 && xs.iter().all(|&b| (b as usize) < nv.khung.xuong.len())
        });
    ok.then_some(d)
}

/// `da_luoi` cho các lưới `luoi` (None khi không có lưới).
fn da_luoi(luoi: &[LuoiVe], f: impl Fn(&LuoiVe) -> Option<Da>) -> Option<Arc<Vec<Option<Da>>>> {
    (!luoi.is_empty()).then(|| Arc::new(luoi.iter().map(f).collect()))
}

fn nhan_vat<'a>(t: TangId, vao: &[&'a KetQuaTang]) -> Result<&'a NhanVat, LoiApp> {
    vao.get(1)
        .and_then(|k| k.du_lieu.nhan_vat.as_deref())
        .ok_or_else(|| LoiApp::Tang { tang: t, noi_dung: "chưa có nhân vật (tầng Xuong)".into() })
}

/// Thanh "Chân tóc" (C-4): dịch phần trước mái tóc nghỉ `luoi` rồi đẩy ra khỏi da ≥ 1 mm
/// (`xuong_toc::nang_chan::nang_va_day`; `mm` milimét, lưới tính bằng mét). `mm == 0` không đụng gì (trùng từng bit).
/// Thiếu da / Head → lỗi.
pub fn nang_toc(luoi: &mut [LuoiVe], nv: &NhanVat, mm: f32) -> Result<(), String> {
    if mm == 0.0 {
        return Ok(());
    }
    let (dau, kc) = DauNang::tu_nhan_vat(nv)?;
    let m = mm / 1000.0;
    for l in luoi.iter_mut() {
        nang_va_day(&mut l.vi_tri, &dau, &kc, m);
        // G-10 R7: nâng mảnh to ở chỗ thanh Chân tóc có dịch, khe = nửa khe đỉnh; lưới đã chia lúc đặt, KHÔNG chia lại
        let t0 = Instant::now();
        let d = nang_mat(&mut l.vi_tri, &l.tam, &kc, KHE / 2.0, &|g| dau.do_dich(g, m) != 0.0);
        xuong_nhat_ky::buoc!("toc", "nâng mảnh to sau chân tóc: {}", nhat_ky_mat(&d, t0.elapsed().as_secs_f64() * 1e3));
    }
    Ok(())
}

/// Phần chung của dòng nhật ký "nâng mảnh to" (G-10 R7): xét / thiếu / xuyên / chia (tam giác, đỉnh thêm) / đỉnh nâng / trần / lớp trên chặn / còn thiếu / `ms`.
pub fn nhat_ky_mat(d: &DoMat, ms: f64) -> String {
    format!(
        "xét {} tam giác, thiếu khe {} (sâu nhất {:.2} mm), để nguyên {} mảnh xuyên, chia {} tam giác (thêm {} đỉnh), nâng {} đỉnh (cao nhất {:.2} mm), bị trần chặn {}, lớp trên chặn {} vị trí / {} mảnh, còn thiếu {:.2} mm, {ms:.1} ms",
        d.so_tam_xet, d.so_tam_thieu, d.thieu_dau * 1e3, d.so_tam_bo, d.so_tam_chia, d.so_dinh_them, d.so_dinh_nang, d.nang_max * 1e3, d.so_tam_vuot, d.so_dinh_lop_chan, d.so_tam_lop_chan, d.thieu_con * 1e3
    )
}

/// Tầng `TangId::Toc`.
pub struct TangToc {
    pub kho: Box<dyn KhoToc>,
}

impl MayTang for TangToc {
    fn tang(&self) -> TangId {
        TangId::Toc
    }

    fn tinh(&mut self, du_an: &DuAn, vao: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        let mut kq = KetQuaTang { tang: Some(TangId::Toc), ..Default::default() };
        if let Some(id) = &du_an.toc {
            let nv = nhan_vat(TangId::Toc, vao)?;
            let t0 = Instant::now();
            kq.luoi = self.kho.dung(id, nv).map_err(|e| LoiApp::Tang { tang: TangId::Toc, noi_dung: e })?;
            let ms_dung = t0.elapsed().as_secs_f64() * 1e3;
            kq.du_lieu.da_luoi = da_luoi(&kq.luoi, |l| da_toc(l, nv));
            let nv_arc = vao.get(1).and_then(|k| k.du_lieu.nhan_vat.clone());
            kq.du_lieu.toc_tho = self.kho.da_dat(id).zip(nv_arc);
            kq.du_lieu.toc_anh = self.kho.anh(id);
            let t1 = Instant::now();
            // P-4: mức áp = mức nền của kiểu (kho) + thanh "Chân tóc" của người dùng
            let nen = self.kho.nang_mac_dinh_mm(id);
            let tong = nen + du_an.toc_nang_mm;
            nang_toc(&mut kq.luoi, nv, tong).map_err(|e| LoiApp::Tang { tang: TangId::Toc, noi_dung: format!("chân tóc: {e}") })?;
            kq.du_lieu.toc_nang_mm = tong;
            if xuong_nhat_ky::dang_bat() {
                let (l, d, _) = crate::nhat_ky_app::dem_luoi(&kq.luoi);
                let nd = format!("pha Toc {id}: dựng {ms_dung:.1} ms ({l} lưới, {d} đỉnh); chân tóc nền {nen} + thanh {} = {tong} mm: {:.1} ms", du_an.toc_nang_mm, t1.elapsed().as_secs_f64() * 1e3);
                crate::nhat_ky_app::pha("pha:Toc", &nd);
            }
        }
        Ok(kq)
    }
}

/// Tầng `TangId::Vai`.
pub struct TangVai {
    pub kho: Box<dyn KhoVai>,
    /// Màu + ảnh vải đã đọc, theo id món.
    pub mau: HashMap<String, Arc<MauAo>>,
    /// `che_da` của lượt gần nhất (dùng lại `Arc` khi không đổi).
    pub che: Option<Arc<CheDa>>,
    /// Thân mở từ GLB: mặc đồ lên `co_the` của nó.
    pub tep: Option<Arc<PhanTep>>,
}

impl MayTang for TangVai {
    fn tang(&self) -> TangId {
        TangId::Vai
    }

    fn tinh(&mut self, du_an: &DuAn, vao: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        let mut kq = KetQuaTang { tang: Some(TangId::Vai), ..Default::default() };
        // món đã cởi thì bỏ ảnh vải đã giải mã (Công sở ≈ 120 MB); mặc lại thì đọc lại (≈ 0,06 s)
        self.mau.retain(|id, _| du_an.do_mac.contains(id));
        if du_an.do_mac.is_empty() && !du_an.do_lot.mac {
            return Ok(kq);
        }
        let nv = nhan_vat(TangId::Vai, vao)?;
        let than = match vao.first().and_then(|k| k.du_lieu.dinh_nghi.as_deref()) {
            Some(d) if d.len() == nv.dinh.len() => d.as_slice(),
            _ => nv.dinh.as_slice(),
        };
        // thân GLB có tóc, mi, mày nằm sẵn: áo chỉ ôm cơ thể
        let co_the = self.tep.as_ref().and_then(|t| t.co_the.clone());
        // thân GLB là lưới Antonia: mặc đồ may sẵn lên n đỉnh đầu (đỉnh i của tệp = đỉnh i của Antonia), kể cả khi có tóc
        let may_nv = self.tep.as_ref().and_then(|_| self.kho.than_antonia(nv));
        let (nv_mac, than_mac) = match (&may_nv, &co_the) {
            (Some(m), _) => (&**m, &than[..m.dinh.len()]),
            (None, Some(c)) => (&**c, c.dinh.as_slice()),
            _ => (nv, than),
        };
        let mo_phong = mo_phong_cua(du_an);
        let mut la: Vec<String> = Vec::new();
        let (mut da, mut bo, mut che) = (Vec::new(), Vec::new(), CheDa::default());
        for id in &du_an.do_mac {
            let t0 = Instant::now();
            let mac = self.kho.mac(id, nv_mac, than_mac, mo_phong);
            if xuong_nhat_ky::dang_bat() {
                let nd = mac.as_ref().map_or_else(|e| format!("LỖI {e}"), |l| format!("{} đỉnh", l.vi_tri.len()));
                crate::nhat_ky_app::pha("pha:Vai", &format!("pha Vai mặc {id}: {:.1} ms, {nd}", t0.elapsed().as_secs_f64() * 1e3));
            }
            match mac {
                Ok(l) => {
                    // da miền cấp (kiểm hợp lệ) trước; thiếu/hỏng → tự chuyển từ da thân như cũ.
                    da.push(self.kho.da(id).and_then(|d| hop_le(d, &l, nv)).or_else(|| da_vai(&l, nv_mac, than_mac)));
                    kq.luoi.push(l);
                    let b = self.kho.bo_da_mac(id);
                    kq.du_lieu.mau_ao.push(b.as_ref().map(|b| self.mau.entry(id.clone()).or_insert_with(|| Arc::new(MauAo::tu_bo(b))).clone()));
                    bo.push(b);
                    if let Some(m) = self.kho.may(id) {
                        che.mon.insert(id.clone());
                        che.da_an.resize(m.gan.da_an.len(), false);
                        che.da_an.iter_mut().zip(&m.gan.da_an).for_each(|(a, b)| *a |= b);
                    }
                }
                Err(e) => {
                    la.push(e);
                    kq.du_lieu.khong_mac.push(id.clone());
                }
            }
        }
        let che = (!che.mon.is_empty()).then_some(che);
        if self.che.as_deref() != che.as_ref() {
            self.che = che.map(Arc::new);
        }
        kq.du_lieu.che_da = self.che.clone();
        if du_an.do_lot.mac {
            // đồ lót ôm thân, lưới đầu tiên; bị bộ áo ngoài che thì bỏ phần che (khoá = tập món đang mặc)
            let khoa = du_an.do_mac.iter().cloned().collect::<Vec<_>>().join("|");
            match self.kho.do_lot(nv, than, &kq.luoi, &khoa) {
                Ok(Some((l, d))) => {
                    (kq.luoi.insert(0, l), da.insert(0, Some(d)), bo.insert(0, None), kq.du_lieu.mau_ao.insert(0, None));
                    kq.du_lieu.do_lot = Some(self.kho.mau_do_lot().unwrap_or(du_an.do_lot.mau));
                }
                Ok(None) => {}
                Err(e) => la.push(format!("do_lot: {e}")),
            }
        }
        // món lạ: bỏ qua, cảnh báo qua `ghi_chu` (app ghi vào nhật ký); món tốt vẫn hiện. Toàn món lạ → kết quả RỖNG
        // (Ok, không Err) để lưới vải của dự án trước bị gỡ khỏi cảnh thay vì giữ áo cũ.
        kq.ghi_chu = la;
        kq.du_lieu.da_luoi = (!kq.luoi.is_empty()).then(|| Arc::new(da));
        if bo.iter().any(Option::is_some) {
            let than = vao.first().and_then(|k| k.du_lieu.dinh_nghi.clone()).filter(|d| std::ptr::eq(d.as_slice(), than_mac)).unwrap_or_else(|| Arc::new(than_mac.to_vec()));
            kq.du_lieu.ao_bo = may_nv.or(co_the).or_else(|| vao.get(1).and_then(|k| k.du_lieu.nhan_vat.clone())).map(|nv| (Arc::new(bo), than, nv));
        }
        Ok(kq)
    }
}
