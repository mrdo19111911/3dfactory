//! GD-7.5 — Ghép tầng tóc (TOC) và quần áo (VAI) qua `KhoToc` / `KhoVai` (`kieu_ghep.rs`).
//! TẦNG GIẢ: hai trait này do app định vì TOC chưa xuất "danh mục kiểu tóc + lưới theo id" và VAI chưa có "mặc món
//! lên thân → lưới" (VAI-3.5 còn trượt); bản giả ở `gia_ghep.rs`. Khi miền có hàm thật chỉ cần cài hai trait.
//! - `Toc` (đọc Than, Xuong): `DuAn::toc` → lưới tóc trên nhân vật (không tóc → không lưới). Đổi tóc chỉ làm bẩn
//!   Toc → Ve.
//! - `Vai` (đọc Than, Xuong, Da): mỗi món trong `DuAn::do_mac` (thứ tự tên) → một lưới mặc lên thân nghỉ; bật/tắt
//!   mô phỏng = MỘT lệnh `BatMoPhongVai` (chỉ làm bẩn Vai → Ve).
//! CHƯA: tóc/vải chưa theo tư thế (đồ thị GD-2.1 không cho Toc/Vai đọc Dong) — cần TOC/VAI có bước tạo dáng.
use crate::kieu::{DuAn, KetQuaTang, LoiApp, MayTang, TangId};
use crate::kieu_ghep::{mo_phong_cua, KhoToc, KhoVai};
use xuong_kieu::kieu::NhanVat;

fn nhan_vat<'a>(t: TangId, vao: &[&'a KetQuaTang]) -> Result<&'a NhanVat, LoiApp> {
    vao.get(1)
        .and_then(|k| k.du_lieu.nhan_vat.as_deref())
        .ok_or_else(|| LoiApp::Tang { tang: t, noi_dung: "chưa có nhân vật (tầng Xuong)".into() })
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
            kq.luoi = self.kho.dung(id, nv).map_err(|e| LoiApp::Tang { tang: TangId::Toc, noi_dung: e })?;
        }
        Ok(kq)
    }
}

/// Tầng `TangId::Vai`.
pub struct TangVai {
    pub kho: Box<dyn KhoVai>,
}

impl MayTang for TangVai {
    fn tang(&self) -> TangId {
        TangId::Vai
    }

    fn tinh(&mut self, du_an: &DuAn, vao: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        let mut kq = KetQuaTang { tang: Some(TangId::Vai), ..Default::default() };
        if du_an.do_mac.is_empty() {
            return Ok(kq);
        }
        let nv = nhan_vat(TangId::Vai, vao)?;
        let than = match vao.first().and_then(|k| k.du_lieu.dinh_nghi.as_deref()) {
            Some(d) if d.len() == nv.dinh.len() => d.as_slice(),
            _ => nv.dinh.as_slice(),
        };
        let mo_phong = mo_phong_cua(du_an);
        let mut la: Vec<String> = Vec::new();
        for id in &du_an.do_mac {
            match self.kho.mac(id, nv, than, mo_phong) {
                Ok(l) => kq.luoi.push(l),
                Err(e) => la.push(format!("{id}: {e}")),
            }
        }
        // món lạ: bỏ qua, cảnh báo qua `ghi_chu` (app ghi vào nhật ký); món tốt vẫn hiện. Toàn món lạ → kết quả RỖNG
        // (Ok, không Err) để lưới vải của dự án trước bị gỡ khỏi cảnh thay vì giữ áo cũ.
        if !la.is_empty() && kq.luoi.is_empty() {
            la.insert(0, "không còn món hợp lệ — gỡ lưới vải".into());
        }
        kq.ghi_chu = la;
        Ok(kq)
    }
}
