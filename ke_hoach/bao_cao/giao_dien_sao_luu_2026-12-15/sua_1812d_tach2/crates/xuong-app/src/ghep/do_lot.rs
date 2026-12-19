//! Đồ lót mặc sẵn (áo lót + quần lót của Antonia, CC-BY, tác giả Olaf Delgado-Friedrichs; xem `do_lot/NGUON.txt`).
//! Đọc `<gốc>/xuong/do_lot/{bra,panties}.glb`, gộp một lưới. Ôm sát nên KHÔNG mô phỏng vải: mỗi đỉnh buộc vào tam giác
//! thân gần nhất ở dáng gốc (toạ độ trọng tâm + độ lệch dọc pháp tuyến), mọi dáng sau chỉ tính lại `Σ w·đỉnh + d·pháp`.
//! Da (trọng số xương) lấy cùng trọng tâm từ da thân. Phần bị bộ áo ngoài che (tia theo pháp tuyến cắt áo) thì bỏ tam giác;
//! che hết thì không có lưới. Mảnh bị che quá nửa số đỉnh thì bỏ cả mảnh, trừ khi mặt trước còn hở nhiều (`manh`). Mặt nạ tính một lần cho mỗi tập món ngoài (khoá do người gọi cấp).
use crate::kieu::LuoiVe;
use crate::kieu_ghep::{DsGoi, KhoVai};
use std::cell::OnceCell;
use std::path::PathBuf;
use std::sync::Arc;
use xuong_bang::kieu::MonDoXem;
use xuong_vai::do_may::DoMay;
use xuong_vai::kieu::BoDo;
use xuong_kieu::kieu::{phap_tuyen, Da, MayHinhNguoi, NhanVat, TuyChonDung, Vec2, Vec3};
use xuong_nguon::{doc_ncm, kieu::MayHinh};
use super::do_lot_kc::{cat_vung, day_ra, dung_xom, kc_vung, lam_muot, nang_che, Vung, Xom};
use xuong_va_cham::kc_luoi::{diem_gan_tam_giac, KcLuoi};

#[path = "do_lot_manh.rs"]
pub mod manh;

/// Khoảng cách tối thiểu vải – da (m): đỉnh sát hơn hoặc lún thì đẩy ra đúng chừng này.
pub const KC_TOI_THIEU: f32 = 0.002;
/// Số lượt làm mượt độ dời của vải sau khi đổi dáng (`do_lot_kc::lam_muot`).
const LAN_MUOT: usize = 8;
/// Sau khi đổi dáng, đỉnh sát da hơn chừng này (m) thì bị đẩy ra (`do_lot_kc::day_ra`).
const KC_SAU_DANG: f32 = 0.0012;

#[derive(Clone, Copy)]
struct Bam {
    tam: u32,
    w: Vec3,
    d: f32,
}

/// Phần không đổi theo dáng: lưới gốc đã buộc vào thân.
struct Goc {
    vung: Vung,
    xom: Xom,
    /// Vị trí vải khi buộc ở dáng gốc (độ dời đo từ đây).
    nghi: Vec<Vec3>,
    bam: Vec<Bam>,
    tam: Vec<[u32; 3]>,
    uv: Vec<Vec2>,
    da: Da,
    /// Nhãn mảnh của từng đỉnh (`manh::chia_manh` trên vị trí nghỉ).
    manh: Vec<u32>,
    /// Đặc trưng từng tam giác ở dáng nghỉ (diện tích, hướng) cho luật mảnh.
    dac: Vec<manh::DacTam>,
}

/// Một mặt nạ: đỉnh giữ lại, tam giác (chỉ số mới), UV và da tương ứng.
struct Dang {
    khoa: String,
    giu: Vec<u32>,
    tam: Vec<[u32; 3]>,
    uv: Vec<Vec2>,
    da: Da,
    thong_ke: Vec<manh::ThongKe>,
}

pub struct DoLot {
    goc_du_an: PathBuf,
    goc: OnceCell<Result<Goc, String>>,
    dang: Option<Dang>,
}

/// Thân Antonia với mọi thanh mặc định.
fn than_goc(goc: &std::path::Path) -> Result<NhanVat, String> {
    let nv = doc_ncm::nap(&doc_ncm::tep_mac_dinh(goc)).map_err(|e| e.to_string())?;
    MayHinh::moi(Arc::new(nv)).dung_nhan_vat(&TuyChonDung::default()).map_err(|e| e.to_string())
}

fn doc_glb(p: &std::path::Path) -> Result<xuong_glb::kieu::BoDoc, String> {
    xuong_glb::kieu::doc_bo_tep(p).map_err(|e| e.to_string())
}

fn dang_goc(goc: &std::path::Path) -> Result<Goc, String> {
    let nv = than_goc(goc)?;
    let kc = KcLuoi::moi(&nv.dinh, &nv.tam);
    let (mut dinh, mut tam, mut uv) = (Vec::new(), Vec::new(), Vec::new());
    for ten in ["bra.glb", "panties.glb"] {
        for m in doc_glb(&goc.join("xuong").join("do_lot").join(ten))?.manh {
            let dau = dinh.len() as u32;
            tam.extend(m.tam.iter().map(|t| t.map(|i| i + dau)));
            uv.extend(if m.uv.len() == m.dinh.len() { m.uv } else { vec![Vec2::ZERO; m.dinh.len()] });
            dinh.extend(m.dinh);
        }
    }
    let mut phap = Vec::new();
    phap_tuyen(&nv.dinh, &nv.tam, &mut phap);
    let da_than = nv.da.as_ref().ok_or("thân chưa có da")?;
    let mut bam = Vec::with_capacity(dinh.len());
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for p in &dinh {
        let (_, ti) = kc.diem_gan(*p);
        let t = nv.tam[ti as usize].map(|i| i as usize);
        let (_, w) = diem_gan_tam_giac(*p, nv.dinh[t[0]], nv.dinh[t[1]], nv.dinh[t[2]]);
        let n = (phap[t[0]] * w.x + phap[t[1]] * w.y + phap[t[2]] * w.z).normalize_or_zero();
        let goc_p = nv.dinh[t[0]] * w.x + nv.dinh[t[1]] * w.y + nv.dinh[t[2]] * w.z;
        bam.push(Bam { tam: ti, w, d: (*p - goc_p).dot(n).max(KC_TOI_THIEU) });
        them_hang(&mut da, da_than, t, w);
    }
    let (nghi, ph_nghi): (Vec<Vec3>, Vec<Vec3>) = bam.iter().map(|b| dat_bam(b, &nv.dinh, &nv.tam, &phap)).unzip();
    let xom = dung_xom(&nghi, &tam);
    let manh = manh::chia_manh(&nghi, &tam).0;
    let dac = manh::dac_tam(&nghi, &ph_nghi, &tam);
    Ok(Goc { vung: cat_vung(&nv.dinh, &nv.tam, &nghi), xom, nghi, bam, tam, uv, da, manh, dac })
}

/// Thêm một hàng da = trộn theo trọng tâm `w` của ba đỉnh thân `t`; giữ 4 xương lớn nhất, chuẩn hoá tổng = 1.
fn them_hang(da: &mut Da, than: &Da, t: [usize; 3], w: Vec3) {
    let mut h: Vec<(u32, f32)> = Vec::new();
    for (k, wk) in [w.x, w.y, w.z].into_iter().enumerate() {
        let (xs, ws) = than.hang(t[k]);
        for (x, v) in xs.iter().zip(ws) {
            match h.iter_mut().find(|e| e.0 == *x) {
                Some(e) => e.1 += wk * v,
                None => h.push((*x, wk * v)),
            }
        }
    }
    h.sort_by(|a, b| b.1.total_cmp(&a.1));
    h.truncate(4);
    let s: f32 = h.iter().map(|e| e.1).sum::<f32>().max(1e-9);
    for (x, v) in h {
        da.xuong.push(x);
        da.trong_so.push(v / s);
    }
    da.con_tro.push(da.xuong.len() as u32);
}

/// Vị trí và pháp tuyến của đỉnh vải đã buộc `b` trên thân `than` (pháp tuyến thân `phap`).
fn dat_bam(b: &Bam, than: &[Vec3], tam: &[[u32; 3]], phap: &[Vec3]) -> (Vec3, Vec3) {
    let t = tam[b.tam as usize].map(|i| i as usize);
    let n = (phap[t[0]] * b.w.x + phap[t[1]] * b.w.y + phap[t[2]] * b.w.z).normalize_or_zero();
    (than[t[0]] * b.w.x + than[t[1]] * b.w.y + than[t[2]] * b.w.z + n * b.d, n)
}

impl DoLot {
    /// `goc_du_an` = thư mục gốc dự án (chứa `xuong/do_lot`). Không đọc tệp.
    pub fn moi(goc_du_an: PathBuf) -> Self {
        DoLot { goc_du_an, goc: OnceCell::new(), dang: None }
    }

    /// Số đo từng mảnh của mặt nạ hiện hành (rỗng nếu chưa mặc).
    pub fn thong_ke_manh(&self) -> &[manh::ThongKe] {
        self.dang.as_ref().map_or(&[], |d| &d.thong_ke)
    }

    /// Lưới + da đồ lót trên thân `than` (cùng tam giác với `nv`); `ngoai` = lưới các món khác đang mặc, `khoa` = nhận dạng
    /// tập đó. `Ok(None)`: thân không phải Antonia gốc hoặc bị che hết.
    pub fn mac(&mut self, nv: &NhanVat, than: &[Vec3], ngoai: &[LuoiVe], khoa: &str) -> Result<Option<(LuoiVe, Da)>, String> {
        let g = self.goc.get_or_init(|| dang_goc(&self.goc_du_an)).as_ref().map_err(|e| e.clone())?;
        if than.len() != nv.dinh.len() || g.bam.iter().any(|b| b.tam as usize >= nv.tam.len()) {
            return Ok(None);
        }
        let mut phap = Vec::new();
        phap_tuyen(than, &nv.tam, &mut phap);
        let (mut vt, ph): (Vec<Vec3>, Vec<Vec3>) = g.bam.iter().map(|b| dat_bam(b, than, &nv.tam, &phap)).unzip();
        // vải không trượt như da: làm mượt độ dời theo nhóm đỉnh trùng vị trí, rồi ép lại đúng độ cao trên da thật
        let mut dl = vec![Vec3::ZERO; g.xom.xom.len()];
        for (i, p) in vt.iter().enumerate() {
            dl[g.xom.rep[i] as usize] = *p - g.nghi[i];
        }
        lam_muot(&g.xom, &mut dl, LAN_MUOT);
        for (i, p) in vt.iter_mut().enumerate() {
            *p = g.nghi[i] + dl[g.xom.rep[i] as usize];
        }
        let kv = kc_vung(than, &g.vung);
        day_ra(&kv, &mut vt, KC_SAU_DANG);
        nang_che(&kv, &g.tam, &mut vt, KC_SAU_DANG);
        if self.dang.as_ref().is_none_or(|d| d.khoa != khoa) {
            self.dang = Some(mat_na(g, &vt, &ph, ngoai, khoa));
        }
        let d = self.dang.as_ref().unwrap();
        if d.tam.is_empty() {
            return Ok(None);
        }
        let vi_tri: Vec<Vec3> = d.giu.iter().map(|&i| vt[i as usize]).collect();
        let mut l = LuoiVe { vi_tri, uv: Some(d.uv.clone()), tam: d.tam.clone(), ..Default::default() };
        phap_tuyen(&l.vi_tri, &l.tam, &mut l.phap);
        Ok(Some((l, d.da.clone())))
    }
}

/// Bỏ tam giác bị `ngoai` che (luật mảnh: `manh::loc`), gọn đỉnh còn lại.
fn mat_na(g: &Goc, vt: &[Vec3], ph: &[Vec3], ngoai: &[LuoiVe], khoa: &str) -> Dang {
    let che = super::do_lot_che::che_boi(vt, ph, ngoai);
    let mut moi = vec![u32::MAX; vt.len()];
    let mut giu = Vec::new();
    let mut tam = Vec::new();
    let (giu_tam, thong_ke) = manh::loc(&g.manh, &g.tam, &che, &g.dac);
    for t in g.tam.iter().zip(&giu_tam).filter(|(_, &k)| k).map(|(t, _)| t) {
        tam.push(t.map(|i| {
            if moi[i as usize] == u32::MAX {
                moi[i as usize] = giu.len() as u32;
                giu.push(i);
            }
            moi[i as usize]
        }));
    }
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for &i in &giu {
        let (xs, ws) = g.da.hang(i as usize);
        da.xuong.extend_from_slice(xs);
        da.trong_so.extend_from_slice(ws);
        da.con_tro.push(da.xuong.len() as u32);
    }
    Dang { khoa: khoa.into(), thong_ke, uv: giu.iter().map(|&i| g.uv[i as usize]).collect(), giu, tam, da }
}

/// Kho vải bọc thêm đồ lót: mọi thứ khác giao cho `trong`.
pub struct KhoCoLot {
    trong: Box<dyn KhoVai>,
    lot: DoLot,
    /// Thân tệp do app xuất (`trong.than_antonia` nhận ra): phóng đều lúc xuất; đồ lót tính trên thân chia `k`.
    k: f32,
}

/// Bọc `trong` bằng đồ lót đọc từ `<gốc>/xuong/do_lot`; `k` = phóng đều của thân tệp (thân app: 1).
pub fn boc(trong: Box<dyn KhoVai>, goc: PathBuf, k: f32) -> Box<dyn KhoVai> {
    Box::new(KhoCoLot { trong, lot: DoLot::moi(goc), k })
}

impl KhoVai for KhoCoLot {
    fn danh_muc(&self) -> Vec<MonDoXem> {
        self.trong.danh_muc()
    }
    fn goi(&self) -> Option<DsGoi<String>> {
        self.trong.goi()
    }
    fn mac(&mut self, id: &str, nv: &NhanVat, dinh_than: &[Vec3], mo_phong: bool) -> Result<LuoiVe, String> {
        self.trong.mac(id, nv, dinh_than, mo_phong)
    }
    fn da(&self, id: &str) -> Option<Da> {
        self.trong.da(id)
    }
    fn bo_da_mac(&self, id: &str) -> Option<Arc<BoDo>> {
        self.trong.bo_da_mac(id)
    }
    fn may(&self, id: &str) -> Option<&DoMay> {
        self.trong.may(id)
    }
    fn than_antonia(&mut self, nv: &NhanVat) -> Option<Arc<NhanVat>> {
        self.trong.than_antonia(nv)
    }
    fn do_lot(&mut self, nv: &NhanVat, than: &[Vec3], ngoai: &[LuoiVe], khoa: &str) -> Result<Option<(LuoiVe, Da)>, String> {
        let Some(m) = self.trong.than_antonia(nv) else { return self.lot.mac(nv, than, ngoai, khoa) };
        // thân tệp: n đỉnh đầu là Antonia phóng `k` lần → tính như trong app rồi phóng lại
        let k = self.k;
        let ve = |v: &[Vec3]| v.iter().map(|p| *p / k).collect::<Vec<_>>();
        let ngoai: Vec<LuoiVe> = ngoai.iter().map(|l| LuoiVe { vi_tri: ve(&l.vi_tri), ..l.clone() }).collect();
        let r = self.lot.mac(&m, &ve(&than[..m.dinh.len()]), &ngoai, khoa)?;
        Ok(r.map(|(mut l, d)| {
            l.vi_tri.iter_mut().for_each(|p| *p *= k);
            (l, d)
        }))
    }
}
