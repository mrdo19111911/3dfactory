//! Kho quần áo THẬT (cài `KhoVai`): 2 bộ (`do_chien`, `bo_cong_so`).
//! Thân lưới Antonia → đồ may sẵn `<gốc>/xuong/do_mac/<id>.{glb,gan}` (`xuong_vai::do_may`): mỗi dáng một phép nhân.
//! Thiếu cặp tệp hoặc thân khác lưới (nguồn GLB) → đường cũ dưới đây: đọc `<gốc>/quan_ao` (`_ket_qua.json` + GLB) rồi
//! mặc lên thân theo ĐÚNG đường đã kiểm của VAI
//! (`xuong_vai::mac_nghi::mac_nghi_co_da` = `mac_nghi` + da từng mảnh; da gộp trả qua `KhoVai::da`).
//! Mặc MỘT lần ở dáng gốc (mọi thanh mặc định); thân đổi dáng thì dời bộ ấy theo thân (`xuong_vai::theo_dang`), không
//! mặc lại từ tệp. Thân khác lưới Antonia (nguồn GLB) → mặc thẳng từ tệp.
//! Lười: `moi()` không đọc tệp; bộ mặc ở dáng gốc nhớ theo id; lưới đã mặc nhớ theo (id, thân).
//! Bộ đã mặc cấp qua `KhoVai::bo_da_mac` cho áo đung đưa của app (`ung_dung_ao_song.rs`).
//! Đường cũ mà bộ bị loại BẤT KỲ mảnh nào (`chan_manh_loai`) → `Err`, không mặc (tầng Vai ghi vào `ghi_chu`); nhớ lời từ
//! chối theo (id, thân) để lượt tính sau trên cùng thân không mặc thử lại.
//! CHƯA: `mo_phong` bỏ qua, không theo tư thế, không màu/vật liệu (chỉ UV), có thể còn xuyên.
use super::may_san_glb::{self, bo_may};
use super::vai_glb::DocGlbApp;
use super::vai_gop::{gop, gop_da};
use crate::kieu::LuoiVe;
use crate::kieu_ghep::KhoVai;
use serde_json::Value;
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use xuong_bang::kieu::MonDoXem;
use xuong_kieu::kieu::{BoKhung, Da, MayHinhNguoi, NhanVat, TuyChonDung, Vec3};
use xuong_nguon::{doc_ncm, kieu::MayHinh};
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;
use xuong_vai::do_may::DoMay;
use xuong_vai::kieu::{BoDo, KhoDo, ThanMac};
use xuong_vai::mac_nghi::{do_rach, mac_nghi_co_da, than_tran, RACH};
use xuong_vai::nap_kho::{doc_ket_qua, KhoThuMuc};
use xuong_vai::theo_dang::theo_dang;

/// (id, tên hiện) của các bộ trong app.
pub(super) const BO: [(&str, &str); 2] = [("do_chien", "Đồ chiến"), ("bo_cong_so", "Bộ công sở")];

/// Kho vải thật trên thư mục gốc dự án.
pub struct KhoVaiThat {
    goc: PathBuf,
    /// Thân Antonia ở dáng gốc (`None` = không nạp được).
    pub(super) than_goc: OnceCell<Option<NhanVat>>,
    /// Đồ may sẵn theo id (`None` = thiếu tệp hoặc hỏng → đường cũ).
    may: HashMap<String, Option<Arc<DoMay>>>,
    /// Bộ đã mặc ở dáng gốc, theo id.
    mac_goc: HashMap<String, Arc<DaMac>>,
    /// Bộ đã mặc trên thân gần nhất, theo id.
    da_mac: HashMap<String, Arc<DaMac>>,
    /// Bộ không mặc được: thân đã thử + lời từ chối, theo id.
    tu_choi: RefCell<HashMap<String, (Vec<Vec3>, String)>>,
    /// Kho của thân mở từ GLB: nhận Antonia trong tệp (`than_antonia`) rồi mặc đồ may sẵn bằng da của tệp.
    tep: bool,
    /// Đã nhận chưa: khoá (số đỉnh, số tam giác) của thân đã xét + kết quả.
    nhan_tep: Option<((usize, usize), Option<Arc<NhanVat>>)>,
    /// Phóng đều và nâng lúc xuất tệp (`may_san_glb::ThanTep`); (1, 0) = thân của app.
    dong_dang: (f32, Vec3),
}

/// Một bộ đã mặc: thân đã dùng (đỉnh, khung, da), lưới gộp, da gộp từ các mảnh (miền cấp), bộ theo mảnh.
struct DaMac {
    than: Vec<Vec3>,
    khung: BoKhung,
    da_than: Da,
    luoi: LuoiVe,
    da: Option<Da>,
    bo: Arc<BoDo>,
    /// Đồ may sẵn đã dùng (`None` = mặc bằng đường cũ).
    may: Option<Arc<DoMay>>,
}

impl DaMac {
    fn moi(bo: BoDo, nv: &NhanVat, dinh: &[Vec3]) -> Result<Self, String> {
        let da_than = nv.da.clone().ok_or("nhân vật chưa có da")?;
        Ok(DaMac { than: dinh.to_vec(), khung: nv.khung.clone(), da_than, luoi: gop(&bo)?, da: gop_da(&bo), bo: Arc::new(bo), may: None })
    }

    /// Mặc lại lên thân `dinh` chắc chắn ra đúng bộ này: cùng khung, da, chiều cao; đỉnh nào khác thì nhích < 1 mm và cách
    /// mọi đỉnh áo > 3 cm. Gặp mỗi lần luồng mặt 52 hình xong (gỡ cặp môi: 328 đỉnh, ≤ 0,5 mm, cách áo ≥ 37 mm).
    fn con_dung(&self, dinh: &[Vec3], nv: &NhanVat) -> bool {
        let cao = |d: &[Vec3]| d.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.y), b.max(p.y)));
        let doi: Vec<(Vec3, Vec3)> = self.than.iter().copied().zip(dinh.iter().copied()).filter(|(a, b)| a != b).collect();
        doi.iter().all(|(a, b)| a.distance(*b) < 1e-3)
            && cao(&self.than) == cao(dinh)
            && self.khung == nv.khung
            && nv.da.as_ref() == Some(&self.da_than)
            && self.luoi.vi_tri.iter().all(|p| doi.iter().all(|(a, _)| p.distance(*a) > 0.03))
    }
}

/// Trường khoảng cách nhớ điểm đã hỏi: mặc áo hỏi lại cùng một điểm ~2 lần, hỏi chiếm > 90% thời gian mặc.
struct KcNho(KcHop, RefCell<HashMap<[u32; 3], (f32, Vec3)>>);

impl KcNho {
    fn moi(dinh: &[Vec3], tam: &[[u32; 3]]) -> Self {
        KcNho(KcHop::moi(dinh, tam, 1e-6), RefCell::default())
    }
}

impl TruongKc for KcNho {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        *self.1.borrow_mut().entry(p.to_array().map(f32::to_bits)).or_insert_with(|| self.0.kc(p))
    }
}

/// Đồ may sẵn `id`; thiếu tệp → `None`, có mà hỏng → `None` + một dòng lỗi.
fn mo_may(goc: &Path, id: &str, da_than: &Da) -> Option<Arc<DoMay>> {
    let thu_muc = goc.join("xuong").join("do_mac");
    if !thu_muc.join(format!("{id}.gan")).exists() || !thu_muc.join(format!("{id}.glb")).exists() {
        return None;
    }
    DoMay::mo(&thu_muc, id, &DocGlbApp, da_than).map_err(|e| eprintln!("đồ may sẵn, mặc kiểu cũ: {e}")).ok().map(Arc::new)
}

/// Đủ cặp tệp đồ may sẵn cho mọi bộ trong app (thiếu thì thân GLB vẫn mặc đường cũ trên cả thân tệp).
fn co_do_may(goc: &Path) -> bool {
    let d = goc.join("xuong").join("do_mac");
    BO.iter().all(|(id, _)| ["gan", "glb"].iter().all(|e| d.join(format!("{id}.{e}")).exists()))
}

/// Thân Antonia với mọi thanh ở mặc định.
pub(super) fn dung_than_goc(goc: &Path) -> Option<NhanVat> {
    let nv = doc_ncm::nap(&doc_ncm::tep_mac_dinh(goc)).ok()?;
    MayHinh::moi(Arc::new(nv)).dung_nhan_vat(&TuyChonDung::default()).ok()
}

impl KhoVaiThat {
    /// `goc` = thư mục gốc dự án (chứa `xuong/do_mac/`, `quan_ao/`). Không đọc tệp.
    pub fn moi(goc: PathBuf) -> Self {
        KhoVaiThat { goc, than_goc: OnceCell::new(), may: HashMap::new(), mac_goc: HashMap::new(), da_mac: HashMap::new(), tu_choi: RefCell::default(), tep: false, nhan_tep: None, dong_dang: (1.0, Vec3::ZERO) }
    }

    /// Kho của thân mở từ GLB.
    pub fn tu_tep(goc: PathBuf) -> Self {
        KhoVaiThat { tep: true, ..Self::moi(goc) }
    }

    /// Đọc bộ `id` (chỉ mục của nó trong json) qua `KhoThuMuc::nap` (có `kiem_khop`).
    fn nap(&self, id: &str) -> Result<(BoDo, Option<f32>), String> {
        let thu_muc = self.goc.join("quan_ao");
        let duong = thu_muc.join("_ket_qua.json");
        let s = std::fs::read_to_string(&duong).map_err(|e| format!("{}: {e}", duong.display()))?;
        let muc = doc_ket_qua(&s)?.into_iter().filter(|m| m.ten == id).collect();
        let kho = KhoThuMuc { goc: thu_muc, muc, doc: Box::new(DocGlbApp), so_bo_loai: 0 };
        let bo = kho.nap(id)?;
        let g: Value = serde_json::from_str(&s).map_err(|e| format!("_ket_qua.json: {e}"))?;
        let cao = g["bo"]
            .as_array()
            .and_then(|a| a.iter().find(|o| o["bo"].as_str() == Some(id)))
            .and_then(|o| o["cao_nguoi_m"].as_f64())
            .map(|x| x as f32);
        Ok((bo, cao))
    }

    /// Mặc bộ `id` từ tệp thẳng lên thân `dinh`; `chan_rach` = mảnh rách cũng coi là loại.
    fn mac_tu_tep(&self, id: &str, nv: &NhanVat, dinh: &[Vec3], chan_rach: bool) -> Result<DaMac, String> {
        let da = nv.da.as_ref().ok_or("nhân vật chưa có da")?;
        let (bo, cao) = self.nap(id)?;
        let tam = than_tran(dinh, &nv.tam);
        let than = ThanMac { dinh, tam: &tam, khung: &nv.khung, da, moc: &[] };
        let (moi, mut hong) = mac_nghi_co_da(bo.clone(), &than, &KcNho::moi(dinh, &tam), cao);
        hong.extend(do_rach(&bo, &moi).into_iter().filter(|r| chan_rach && r.1 > RACH));
        chan_manh_loai(id, &hong).inspect_err(|e| drop(self.tu_choi.borrow_mut().insert(id.into(), (dinh.to_vec(), e.clone()))))?;
        DaMac::moi(moi, nv, dinh)
    }
}

/// Đường cũ có mảnh hỏng (không ôm được thân hoặc rách; thân khác lưới, không có đồ lót): BẤT KỲ mảnh nào thì không mặc cả bộ.
fn chan_manh_loai(id: &str, hong: &[(String, f32)]) -> Result<(), String> {
    if hong.is_empty() {
        return Ok(());
    }
    eprintln!("KHÔNG MẶC [{id}]: mảnh hỏng {hong:?}");
    let ten = BO.iter().find(|b| b.0 == id).map_or(id, |b| b.1);
    Err(format!("Bộ {ten} không vừa thân này nên không mặc."))
}

impl KhoVai for KhoVaiThat {
    fn danh_muc(&self) -> Vec<MonDoXem> {
        BO.iter().map(|(id, ten)| MonDoXem { id: (*id).into(), ten: (*ten).into(), lop: "ngoai".into(), dang_mac: false }).collect()
    }

    fn mac(&mut self, id: &str, nv: &NhanVat, dinh_than: &[Vec3], _mo_phong: bool) -> Result<LuoiVe, String> {
        if !BO.iter().any(|b| b.0 == id) {
            return Err(format!("không có món đồ \"{id}\": món này không còn trong app, đã bỏ qua"));
        }
        if dinh_than.len() != nv.dinh.len() {
            return Err(format!("thân {} đỉnh ≠ nhân vật {} đỉnh", dinh_than.len(), nv.dinh.len()));
        }
        if let Some(m) = self.da_mac.get(id).filter(|m| m.than == dinh_than || m.con_dung(dinh_than, nv)) {
            return Ok(m.luoi.clone());
        }
        if let Some((_, e)) = self.tu_choi.borrow().get(id).filter(|t| t.0 == dinh_than) {
            return Err(e.clone());
        }
        let than_goc = self.than_goc.get_or_init(|| dung_than_goc(&self.goc)).as_ref().filter(|g| g.tam == nv.tam);
        let (tep, (k, t)) = (self.tep, self.dong_dang);
        let may = than_goc.filter(|g| tep || g.da == nv.da).and_then(|g| {
            let da = nv.da.as_ref()?;
            Some((self.may.entry(id.into()).or_insert_with(|| mo_may(&self.goc, id, da)).clone()?, &g.dinh))
        });
        let m = match (may, than_goc) {
            (Some((may, goc)), _) => {
                let bo = bo_may(&may, dinh_than, goc, k, t);
                Arc::new(DaMac { may: Some(may), ..DaMac::moi(bo, nv, dinh_than)? })
            }
            (None, Some(g)) => {
                if !self.mac_goc.contains_key(id) {
                    let m = self.mac_tu_tep(id, g, &g.dinh, false)?;
                    self.mac_goc.insert(id.into(), Arc::new(m));
                }
                let m = &self.mac_goc[id];
                if m.than == dinh_than || m.con_dung(dinh_than, nv) {
                    m.clone()
                } else {
                    let mut bo = (*m.bo).clone();
                    theo_dang(&mut bo, &m.than, dinh_than, &KcNho::moi(dinh_than, &nv.tam));
                    Arc::new(DaMac::moi(bo, nv, dinh_than)?)
                }
            }
            (None, None) => Arc::new(self.mac_tu_tep(id, nv, dinh_than, true)?),
        };
        self.da_mac.insert(id.into(), m.clone());
        Ok(m.luoi.clone())
    }

    fn than_antonia(&mut self, nv: &NhanVat) -> Option<Arc<NhanVat>> {
        let khoa = (nv.dinh.len(), nv.tam.len());
        if !self.tep || self.nhan_tep.as_ref().is_some_and(|c| c.0 != khoa) {
            return None;
        }
        if self.nhan_tep.is_none() {
            let goc = self.than_goc.get_or_init(|| dung_than_goc(&self.goc)).as_ref();
            let t = goc.and_then(|g| may_san_glb::nhan(nv, g)).filter(|_| co_do_may(&self.goc));
            self.dong_dang = t.as_ref().map_or((1.0, Vec3::ZERO), |t| (t.k, t.t));
            self.nhan_tep = Some((khoa, t.map(|t| Arc::new(t.nv))));
        }
        self.nhan_tep.as_ref()?.1.clone()
    }

    fn da(&self, id: &str) -> Option<Da> {
        self.da_mac.get(id)?.da.clone()
    }

    fn bo_da_mac(&self, id: &str) -> Option<Arc<BoDo>> {
        Some(self.da_mac.get(id)?.bo.clone())
    }

    fn may(&self, id: &str) -> Option<&DoMay> {
        self.da_mac.get(id)?.may.as_deref()
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    #[ignore = "cần thân Antonia + quan_ao thật; chạy với --nocapture"]
    fn duong_lui_antonia_khong_do_mac() {
        let goc = PathBuf::from(std::env::var("SP4_GOC").unwrap_or(r"D:\single-person-v4".into()));
        let nv = dung_than_goc(&goc).expect("dựng thân Antonia");
        let k = KhoVaiThat::moi(goc);
        for (id, _) in BO {
            println!("{id}: {:?}", k.mac_tu_tep(id, &nv, &nv.dinh, false).map(|m| m.luoi.vi_tri.len()));
        }
    }

    #[test]
    fn bo_bi_loai_manh_thi_khong_mac() {
        assert!(chan_manh_loai("do_chien", &[]).is_ok());
        let e = chan_manh_loai("do_chien", &[("tat".into(), 0.1)]).unwrap_err();
        assert_eq!(e, "Bộ Đồ chiến không vừa thân này nên không mặc.");
        // đã từ chối trên thân này thì trả lại ngay lời cũ; thân khác thì mặc thử lại (ở đây kho rỗng nên lỗi khác)
        let (nv, mut k) = (NhanVat { dinh: vec![Vec3::ZERO], ..Default::default() }, KhoVaiThat::moi("khong_co".into()));
        k.tu_choi.get_mut().insert("do_chien".into(), (nv.dinh.clone(), e.clone()));
        assert_eq!(k.mac("do_chien", &nv, &[Vec3::ZERO], false).unwrap_err(), e);
        assert_ne!(k.mac("do_chien", &nv, &[Vec3::X], false).unwrap_err(), e);
    }

    #[test]
    fn bo_da_mac_con_dung_khi_chi_moi_nhich() {
        let than = vec![Vec3::ZERO, Vec3::new(0.0, 1.5, 0.1), Vec3::new(0.0, 1.7, 0.0)];
        let nv = NhanVat { da: Some(Da::default()), ..Default::default() };
        let luoi = LuoiVe { vi_tri: vec![Vec3::new(0.0, 1.4, 0.1)], ..Default::default() };
        let m = DaMac { than: than.clone(), khung: nv.khung.clone(), da_than: Da::default(), luoi, da: None, bo: Arc::default(), may: None };
        let doi = |i: usize, d: Vec3| {
            let mut t = than.clone();
            t[i] += d;
            m.con_dung(&t, &nv)
        };
        assert!(doi(1, Vec3::X * 5e-4), "môi nhích 0,5 mm, cách áo 10 cm: giữ");
        assert!(!doi(1, Vec3::X * 2e-3), "nhích 2 mm: mặc lại");
        assert!(!doi(2, Vec3::Y * 5e-4), "chiều cao đổi: mặc lại");
        assert!(!m.con_dung(&than, &NhanVat::default()), "da đổi: mặc lại");
        let gan = DaMac { luoi: LuoiVe { vi_tri: vec![Vec3::new(0.0, 1.48, 0.1)], ..Default::default() }, than: m.than.clone(), khung: m.khung.clone(), da_than: Da::default(), da: None, bo: Arc::default(), may: None };
        let mut t = than.clone();
        t[1].x += 5e-4;
        assert!(!gan.con_dung(&t, &nv), "áo cách 2 cm: mặc lại");
    }
}
