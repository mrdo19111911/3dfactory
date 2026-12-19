//! Kho tóc thật: tóc đọc từ tệp + tóc sinh bằng code (tham số từ gói `toc/`, danh sách dùng chung với kho gói của app:
//! `KhoToc::goi`, ghi ở `goi/toc.rs`).
//! 2 nguồn đã chốt `NGUON_TOC_DA_CHOT` (zHairezt, CC-BY-4.0; chỉ đọc dưới `goc/models`). Đọc LƯỜI: lần `dung` đầu
//! của mỗi id mới đọc GLB (nhớ lưới thô + ảnh), mỗi lần `dung` căn lại vào đầu nhân vật (`can_vao_than`, như test
//! TOC-3.6). Kiểu sinh mọc thẳng trên đầu nhân vật nên không cần căn.
//! Kiểu của danh mục tóc tệp (`toc_tep`, G-3''): đi đúng đường kiểu tệp cũ; danh mục do app ĐƯA qua `KhoToc::tep`
//! (kho không tự đọc tệp danh mục); chưa được đưa → kiểu danh mục là id lạ. Kiểu danh mục có `dau_mau` (G-5/G-5b): đặt
//! theo đầu mẫu của họ thay `can_vao_than` (đầu mẫu đọc một lần theo đường), từ G-9 = chồng theo mắt + chiếu xuyên tâm
//! (`toc_xuyen_tam.rs`); còn lại đường cũ. Ảnh của kiểu danh mục bật `lam_sac` (G-6). Mức nền chân tóc (P-4): bảng
//! `BangTocTep::chan_toc` đi cùng danh mục.
//! Giới hạn: tóc KHÔNG theo tư thế (chỉ tư thế nghỉ). Màu không nằm ở đây (chỉ là vật liệu, xem `anh`).
use crate::kieu::LuoiVe;
use crate::kieu_ghep::{doc_ds, DsGoi, KenhTocTep, KhoToc};
use std::collections::HashMap;
use super::toc_tep::BangTocTep;
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError};
use xuong_bang::kieu::KieuTocXem;
use xuong_kieu::kieu::{phap_tuyen, Mat4, NhanVat, TenVrm, Vec3};
use xuong_toc::can_dau::ThamSoCan;
use xuong_toc::do_can::day_va_do;
use xuong_toc::kieu::{LuoiToc, NguonToc, NGUON_TOC_DA_CHOT};
use xuong_toc::nguon_toc::{can_vao_than, the_tu_nhom};
use xuong_toc::sinh_anh::anh_soi;
use xuong_toc::goi::GoiToc;
use xuong_toc::sinh_kieu::sinh;
use xuong_toc::toc_the_kieu::{anh_tu_tep, phap_khoi, AnhToc, TocThe};
use xuong_va_cham::kc_hop::KcHop;

macro_rules! anh_nho {
    ($($id:literal,)*) => { &[$(($id, include_bytes!(concat!("../../anh_toc/", $id, ".png")))),*] };
}
/// Ảnh nhỏ của từng kiểu (cắt từ ảnh chụp ẩn của `tests/chup_toc.rs`); kiểu sinh tra theo mã gói.
const ANH_NHO: &[(&str, &[u8])] = anh_nho![
    "sinh_bui_cao",
    "sinh_dai_song",
    "sinh_dai_thang",
    "sinh_mai_ngang",
    "sinh_ngang_cam",
    "voluminous_long_ponytail_with_bones",
    "white_hair_arraged_to_one_side_with_bones",
];

/// Id = tên tệp bỏ đuôi.
pub(crate) fn id_cua(n: &NguonToc) -> &str {
    let t = n.tep.rsplit('/').next().unwrap_or(n.tep);
    t.strip_suffix(".glb").unwrap_or(t)
}

fn anh_nho(id: &str) -> Option<xuong_kieu::kieu::AnhRgba8> {
    xuong_anh::png::doc_png(ANH_NHO.iter().find(|a| a.0 == id)?.1).ok()
}

/// Dòng ghi công tác giả của kiểu tóc từ tệp (CC-BY); None = kiểu sinh bằng code.
pub fn ghi_cong(id: &str) -> Option<String> {
    NGUON_TOC_DA_CHOT.iter().find(|n| id_cua(n) == id).map(NguonToc::ghi_cong)
}

/// Hộp đầu (Head ≥ 0,5) qua `xuong_toc::hop_dau_than::hop_dau`; hàm đó panic khi thiếu da/Head nên kiểm trước.
pub fn hop_dau(nv: &NhanVat) -> Result<(Vec3, Vec3), String> {
    nv.da.as_ref().ok_or("nhân vật này không có xương.")?;
    nv.khung.vrm_xuong(TenVrm::Head).ok_or("nhân vật không có xương Head")?;
    let (lo, hi) = xuong_toc::hop_dau_than::hop_dau(nv);
    if lo == hi {
        return Err("không có đỉnh đầu (Head ≥ 0,5)".into());
    }
    Ok((lo, hi))
}

/// Ảnh nhỏ của kiểu danh mục (`goc` = gốc dự án); hỏng → một dòng nhật ký, không ảnh.
fn anh_tep(id: &str, p: &Path) -> Option<xuong_kieu::kieu::AnhRgba8> {
    let kq = std::fs::read(p).map_err(|e| e.to_string()).and_then(|b| xuong_anh::png::doc_png(&b).map_err(|e| format!("{e:?}")));
    kq.map_err(|e| xuong_nhat_ky::buoc!("toc", "ảnh nhỏ kiểu tóc \"{id}\" {}: {e}", p.display())).ok()
}

/// Danh mục kiểu tóc: 2 kiểu từ tệp, rồi kiểu của danh mục `tep`, rồi kiểu sinh theo thứ tự của `goi`; mã trong `tep.an`
/// không lên. Ảnh nhỏ: kiểu cũ / gói tra theo mã (kiểu chỉ có trên đĩa: không ảnh), kiểu danh mục đọc `goc/anh`.
pub fn danh_muc_tu(goi: &[(String, GoiToc)], tep: &BangTocTep, goc: &Path) -> Vec<KieuTocXem> {
    let cu = NGUON_TOC_DA_CHOT.iter().map(|n| (id_cua(n).to_string(), format!("{} — {}", n.ten, n.ghi_cong())));
    let code = goi.iter().filter(|(m, _)| !tep.an(m)).map(|(m, g)| (m.clone(), g.ten.clone()));
    let cu = cu.map(|(id, ten)| KieuTocXem { anh_nho: anh_nho(&id), id, ten });
    let ds = tep.toc.iter().filter(|t| !tep.an(&t.id));
    let ds = ds.map(|t| KieuTocXem { anh_nho: t.anh.as_ref().and_then(|a| anh_tep(&t.id, &goc.join(a))), id: t.id.clone(), ten: t.ten.clone() });
    cu.chain(ds).chain(code.map(|(id, ten)| KieuTocXem { anh_nho: anh_nho(&id), id, ten })).collect()
}

/// Số kiểu tóc DANH MỤC giữ trong bộ nhớ (mỗi kiểu kèm ảnh màu đã giải mã, tới 16 MB với ảnh 2048²; bấm thử lần lượt
/// ~67 kiểu sẽ giữ dần ~700 MB). Kiểu cũ và kiểu sinh theo gói không tính vào trần.
const NHO_TOI_DA: usize = 3;

/// Khoá nhớ kết quả đặt (R5): (id, dấu vân hình nhân vật, đường tệp, đường đầu mẫu, bit hộp đầu `hop_dau`).
type KhoaDat = (String, u64, String, Option<String>, [u32; 6]);

/// Tóc thô (chưa căn) + ảnh sợi của nó (None = tệp không kèm ảnh → thẻ đặc).
type Tho = (TocThe, Option<Arc<AnhToc>>);

pub struct KhoTocThat {
    goc: PathBuf,
    /// Theo id. Kiểu từ tệp: nhớ mãi (riêng kiểu danh mục: tối đa `NHO_TOI_DA`, xem `gan_day`); kiểu sinh: của lần `dung` gần nhất (phụ thuộc đầu nhân vật).
    tho: HashMap<String, Tho>,
    /// (id, lưới) của lần `dung` gần nhất.
    da_dat: Option<(String, Arc<LuoiToc>)>,
    /// Kiểu sinh theo gói (mã, gói), đã xếp; mặc định 5 gói nhúng.
    goi: DsGoi<GoiToc>,
    /// Danh mục tóc tệp app đưa (`KhoToc::tep`); mặc định rỗng.
    tep: KenhTocTep,
    /// Lưới đầu mẫu theo đường (đọc một lần).
    dau_mau: HashMap<String, Arc<LuoiToc>>,
    /// Id kiểu danh mục đang nhớ trong `tho`, mới dùng nhất ở cuối.
    gan_day: Vec<String>,
    /// G-9: đỉnh mắt + bảng xuyên tâm đã nhớ.
    xt: super::toc_xuyen_tam::DatXuyenTam,
    /// R5: MỘT kết quả đặt gần nhất của kiểu từ tệp (khoá, lưới vẽ, lưới thô đã đặt); kiểu sinh không nhớ.
    nho: Option<(KhoaDat, Vec<LuoiVe>, Arc<LuoiToc>)>,
    /// Số lần đặt thật (không tính lần dùng lại), để kiểm.
    so_lan_dat: usize,
}

impl KhoTocThat {
    /// `goc` = gốc dự án. Không đọc tệp ở đây.
    pub fn moi(goc: PathBuf) -> Self {
        Self { goc, tho: HashMap::new(), da_dat: None, goi: crate::goi::toc::ds_nhung(), tep: KenhTocTep::default(), dau_mau: HashMap::new(), gan_day: Vec::new(), xt: Default::default(), nho: None, so_lan_dat: 0 }
    }

    /// Đọc một tệp tóc: lưới, uv, pháp tuyến và ảnh màu (ảnh hỏng → báo lỗi, không vẽ mảng đặc im lặng).
    fn doc(&self, tep: &str) -> Result<Tho, String> {
        let p = self.goc.join(tep);
        let kq = xuong_glb::kieu::doc_tep(&p).map_err(|e| format!("đọc {}: {e:?}", p.display()))?;
        let anh = match kq.vat_lieu.iter().find_map(|v| v.anh_mau).and_then(|i| kq.anh.get(i as usize)) {
            Some(a) => Some(Arc::new(anh_tu_tep(xuong_anh::png::ra_rgba8(a).map_err(|e| format!("ảnh tóc {}: {e:?}", p.display()))?))),
            None => None,
        };
        Ok((the_tu_nhom(&kq.nhan_vat, |_| true), anh))
    }

    /// Đưa kiểu danh mục `id` về "mới nhất"; vượt `NHO_TOI_DA` thì bỏ kiểu cũ nhất (không bao giờ là `id`) khỏi `tho`.
    fn nho_gan_day(&mut self, id: &str) {
        self.gan_day.retain(|m| m != id);
        self.gan_day.push(id.into());
        while self.gan_day.len() > NHO_TOI_DA {
            let bo = self.gan_day.remove(0);
            self.tho.remove(&bo);
            xuong_nhat_ky::buoc!("toc", "bỏ khỏi bộ nhớ kiểu tóc danh mục \"{bo}\", còn giữ {} kiểu danh mục", self.gan_day.len());
        }
    }

    /// Lưới đầu mẫu ở đường `p` (đọc lần đầu, nhớ theo đường).
    fn dau_mau_cua(&mut self, p: &str) -> Result<Arc<LuoiToc>, String> {
        if !self.dau_mau.contains_key(p) {
            let l = self.doc(p)?.0.luoi;
            self.dau_mau.insert(p.into(), l);
        }
        Ok(self.dau_mau[p].clone())
    }

    /// Số lần `dung` đã đặt tóc thật THÀNH CÔNG (lần dùng lại kết quả nhớ và lần lỗi không tính), để kiểm.
    pub fn so_lan_dat(&self) -> usize {
        self.so_lan_dat
    }

    /// Trạng thái G-9 (số lần dựng bảng, Δy gần nhất), để kiểm.
    pub fn xuyen_tam(&self) -> &super::toc_xuyen_tam::DatXuyenTam {
        &self.xt
    }
}

impl KhoToc for KhoTocThat {
    fn danh_muc(&self) -> Vec<KieuTocXem> {
        danh_muc_tu(&doc_ds(&self.goi), &self.tep.read().unwrap_or_else(PoisonError::into_inner), &self.goc)
    }

    fn dung(&mut self, id: &str, nv: &NhanVat) -> Result<Vec<LuoiVe>, String> {
        let t0 = std::time::Instant::now();
        let k = doc_ds(&self.goi).iter().find(|(m, _)| m == id).map(|(_, g)| g.kieu);
        // (tệp, của danh mục?, đầu mẫu): 2 kiểu cũ, rồi gói, rồi danh mục
        let n = NGUON_TOC_DA_CHOT.iter().find(|n| id_cua(n) == id).map(|n| (n.tep.to_string(), false, None));
        let tep = || self.tep.read().unwrap_or_else(PoisonError::into_inner).tim(id).map(|t| (t.tep.clone(), true, t.dau_mau.clone()));
        let n = if n.is_none() && k.is_none() { tep() } else { n };
        let (n, k) = (n.as_ref(), k.as_ref());
        if n.is_none() && k.is_none() {
            return Err(format!("không có kiểu tóc \"{id}\""));
        }
        // R5: kiểu từ tệp cùng khoá ⇒ trả bản nhớ; khoá trượt ⇒ bỏ bản nhớ TRƯỚC khi dựng (lỗi giữa chừng thì không còn gì nhớ)
        let hop = hop_dau(nv).inspect_err(|_| self.nho = None)?;
        let bit_hop: [u32; 6] = std::array::from_fn(|i| [hop.0, hop.1][i / 3][i % 3].to_bits());
        let khoa: Option<KhoaDat> = match (n, k) {
            (Some((p, _, dm)), None) => Some((id.into(), super::toc_xuyen_tam::van_hinh(nv), p.clone(), dm.clone(), bit_hop)),
            _ => None,
        };
        if let Some((_, ve, toc)) = self.nho.as_ref().filter(|m| Some(&m.0) == khoa.as_ref()) {
            let (ve, toc) = (ve.clone(), toc.clone());
            self.da_dat = Some((id.into(), toc));
            xuong_nhat_ky::buoc!("toc", "dùng lại tóc đã đặt \"{id}\" (cùng thân, cùng kiểu): bỏ qua đặt lại, {:.2} ms", t0.elapsed().as_secs_f64() * 1e3);
            return Ok(ve);
        }
        self.nho = None;
        let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
        match (n, k) {
            (_, Some(k)) => {
                // ảnh giữ nguyên Arc giữa các lần dựng để cảnh không tải lại lên GPU (trừ khi gói đổi màu gốc)
                let cu = self.tho.remove(id).and_then(|t| t.1).filter(|a| a.mau_goc == k.mau);
                let anh = cu.unwrap_or_else(|| Arc::new(AnhToc { mau_goc: k.mau, ..anh_soi().clone() }));
                self.tho.insert(id.into(), (sinh(k, hop, &kc), Some(anh)));
            }
            (Some((p, dm, _)), _) if !self.tho.contains_key(id) => {
                let mut t = self.doc(p).map_err(|e| if *dm { format!("kiểu tóc \"{id}\": {e}") } else { e })?;
                if *dm {
                    // G-6: chỉ ảnh kiểu danh mục được làm sắc mép alpha lúc vẽ (Arc vừa tạo, chưa chia sẻ)
                    if let Some(a) = t.1.as_mut().and_then(Arc::get_mut) {
                        a.lam_sac = true;
                    }
                }
                self.tho.insert(id.into(), t);
            }
            _ => {}
        }
        if matches!(n, Some((_, true, _))) {
            self.nho_gan_day(id);
        }
        let dau = match n.and_then(|n| n.2.as_deref()) {
            Some(p) => Some(self.dau_mau_cua(p).map_err(|e| format!("kiểu tóc \"{id}\": đầu mẫu: {e}"))?),
            None => None,
        };
        let tho = &self.tho.get(id).ok_or("lỗi nội bộ: thiếu lưới tóc đã nhớ")?.0;
        let xt = &mut self.xt;
        let (goc, p_dau) = (&self.goc, n.and_then(|n| n.2.as_deref()));
        let (toc, m, cha) = if k.is_some() {
            // kiểu sinh mọc ngay trên đầu này: không căn lại, chỉ đẩy phần chạm da ra như tóc từ tệp
            let mut t = LuoiToc::clone(&tho.luoi);
            day_va_do(&mut t.dinh, &kc, 1e-3);
            (t, Mat4::IDENTITY, Vec::new())
        } else {
            let t1 = std::time::Instant::now();
            let (t, m, do_can, duong, cha) = match &dau {
                Some(d) => xt.dat(goc, id, p_dau.unwrap_or_default(), d, &tho.luoi, hop, &kc, nv),
                None => {
                    let (t, m, _, so) = can_vao_than(&tho.luoi, hop, &kc, 1e-3, &ThamSoCan::default());
                    (t, m, so, "cũ".to_string(), Vec::new())
                }
            };
            let co = m.to_scale_rotation_translation().0.x;
            xuong_nhat_ky::buoc!("toc", "đặt tóc \"{id}\": đường = {duong}, co {co:.4}, đẩy {} đỉnh (xa nhất {:.1} mm), {:.0} ms", do_can.so_day, do_can.doi_max * 1e3, t1.elapsed().as_secs_f64() * 1e3);
            (t, m, cha)
        };
        if toc.dinh.is_empty() || toc.tam.is_empty() || toc.dinh.iter().any(|p| !p.is_finite()) {
            return Err(format!("tóc \"{id}\" rỗng hoặc có đỉnh không hữu hạn sau khi căn"));
        }
        // R7: lưới có thể đã chia ⇒ nối dài thuộc tính đỉnh theo `cha` (một chỗ, dùng chung cho vẽ / nhớ / xuất)
        let (mut phap, mut uv) = (tho.phap_sau(&m), Some(tho.uv.clone()));
        super::toc_noi_dai::noi_thuoc_tinh(tho.luoi.dinh.len(), &cha, &mut phap, &mut uv);
        if phap.len() != toc.dinh.len() {
            phap_tuyen(&toc.dinh, &toc.tam, &mut phap);
        }
        if k.is_none() {
            phap_khoi(&toc.dinh, &mut phap);
        }
        let uv = uv.filter(|u| u.len() == toc.dinh.len());
        let l = LuoiVe { vi_tri: toc.dinh.clone(), phap, uv, tam: toc.tam.clone(), dong: false };
        let toc = Arc::new(toc);
        self.da_dat = Some((id.into(), toc.clone()));
        self.nho = khoa.map(|kh| (kh, vec![l.clone()], toc));
        if let Some((p, true, _)) = n {
            xuong_nhat_ky::buoc!("toc", "dựng tóc danh mục \"{id}\" ({p}): {:.0} ms", t0.elapsed().as_secs_f64() * 1e3);
        }
        self.so_lan_dat += 1;
        Ok(vec![l])
    }

    fn da_dat(&self, id: &str) -> Option<Arc<LuoiToc>> {
        self.da_dat.as_ref().filter(|(i, _)| i == id).map(|(_, l)| l.clone())
    }

    fn anh(&self, id: &str) -> Option<Arc<AnhToc>> {
        self.tho.get(id)?.1.clone()
    }

    fn goi(&self) -> Option<DsGoi<GoiToc>> {
        Some(self.goi.clone())
    }

    fn tep(&self) -> Option<KenhTocTep> {
        Some(self.tep.clone())
    }

    fn dat_dinh_mat(&mut self, chi_so: Arc<[u32]>) {
        self.nho = None;
        self.xt.dat_dinh_mat(chi_so);
    }

    fn nang_mac_dinh_mm(&self, id: &str) -> f32 {
        self.tep.read().unwrap_or_else(PoisonError::into_inner).chan_toc.get(id).copied().unwrap_or(0.0)
    }
}
