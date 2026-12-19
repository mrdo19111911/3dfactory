//! Máy hình bọc thêm hình ARKit (mặt nguồn).
//! `boc(trong, du)`: mọi hàm chuyển thẳng xuống `trong`, trừ hai hàm:
//! - `dung_nhan_vat`: nếu đã có `MatGame` (52 hình, `xuong_mat_khop::dung_mat_game`) tính NỀN cho đúng lưới vừa dựng
//!   → thêm 40 hình đó (trừ jaw*/eyeLook*, cần xương mặt) và thay `nv.dinh` bằng lưới đã gỡ cặp môi cài (cùng số
//!   đỉnh/topology). Rồi (và khi chưa có) như cũ cho núm còn thiếu: mỗi núm ARKit lái ngay được (`xuong_mat::cong_thuc` ở giá trị 1) một `Hinh` = `ap(dinh) − dinh` (~37 hình),
//!   đồng thời gửi lưới này cho MỘT luồng nền (~10 s; lưới mới đè việc chờ cũ, kết quả cũ bị bỏ). Xong →
//!   `co_mat_moi()` bật một lần: app đánh dấu bẩn `Than` để dựng lại. Lỗi `dung_mat_game` → giữ ~37 hình.
//! - `luoi_nghi`: lưới trùng lưới đã có `MatGame` → trả lưới đã gỡ môi (để tầng GanDa cộng 52 hình đúng nền).
//! Bỏ qua núm đã có hình trùng tên. Dữ liệu mặt không khớp lưới → trả nhân vật nguyên vẹn.
//! Xương mặt (`MatGame.xuong`, `da`) CHƯA dùng.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use xuong_kieu::kieu::{Hinh, LoiKieu, MayHinhNguoi, NhanVat, ThanhTruot, TuyChonDung, Vec3};
use xuong_mat::kieu::{KhopRigify, NhomTrongSo, NutArkit};
use xuong_nguon::kieu::DuLieuMat;

/// Bật khi luồng nền vừa có `MatGame` mới (chung mọi máy bọc trong tiến trình).
static MAT_MOI: AtomicBool = AtomicBool::new(false);

/// true (một lần) nếu luồng nền vừa tính xong 52 hình cho thân hiện tại → app nên làm bẩn `TangId::Than`.
pub fn co_mat_moi() -> bool {
    MAT_MOI.swap(false, Ordering::AcqRel)
}

/// Trạng thái luồng nền.
#[derive(Default)]
struct Nen {
    chay: bool,
    /// Việc chờ (lưới mới nhất chưa tính).
    cho: Option<NhanVat>,
    /// Lưới của việc gửi gần nhất (đang/đã tính) — cùng lưới thì không gửi lại.
    da_gui: Vec<Vec3>,
    /// (lưới khoá, 52 hình, lưới đã gỡ môi).
    xong: Option<(Vec<Vec3>, Vec<Hinh>, Vec<Vec3>)>,
}

struct BocMat {
    trong: Box<dyn MayHinhNguoi + Send>,
    du: Arc<DuLieuMat>,
    nhom: NhomTrongSo,
    khop: KhopRigify,
    /// Số tam giác lưới nguồn (`thu_tu_tam.len()`; 0 = không kiểm).
    so_tam: usize,
    /// Số đỉnh tối thiểu = chỉ số đỉnh lớn nhất dữ liệu mặt dùng + 1.
    so_dinh_can: usize,
    nen: Arc<Mutex<Nen>>,
}

/// Bọc máy `trong` để nhân vật dựng ra có thêm hình ARKit từ dữ liệu mặt `du`.
pub fn boc(trong: Box<dyn MayHinhNguoi + Send>, du: DuLieuMat) -> Box<dyn MayHinhNguoi + Send> {
    let n = &du.nhom;
    let nhom = NhomTrongSo { ten: n.ten.clone(), con_tro: n.con_tro.clone(), dinh: n.dinh.clone(), trong_so: n.trong_so.clone() };
    // MAT-3.2: bỏ đỉnh lạc (vd `DEF-tongue` dính ở lợi/da kéo lợi hàm trên theo hàm). Chỉ nhóm của 37 núm; `du.nhom` (52 hình) giữ nguyên.
    let mut nghi = Vec::new();
    trong.luoi_nghi(&mut nghi);
    let nhom = xuong_mat_tach::loc::loc_nhom(&nghi, trong.tam(), &nhom, &Default::default()).map_or(nhom, |(n, _)| n);
    let khop = KhopRigify { ten: du.khop.ten.clone(), khop: du.khop.khop.clone() };
    let cs = du.l3.iter().flat_map(|h| h.chi_so.iter()).chain(&nhom.dinh).chain(khop.khop.iter().flat_map(|k| k.chi_so.iter()));
    let so_dinh_can = cs.map(|&i| i as usize + 1).max().unwrap_or(0);
    let so_tam = du.thu_tu_tam.len();
    Box::new(BocMat { trong, du: Arc::new(du), nhom, khop, so_tam, so_dinh_can, nen: Arc::default() })
}

fn khoa(m: &Mutex<Nen>) -> MutexGuard<'_, Nen> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Hai lưới trùng nhau (cùng số đỉnh, lệch ≤ 1 µm).
fn trung(a: &[Vec3], b: &[Vec3]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.distance_squared(*y) <= 1e-12)
}

/// Vòng luồng nền: lấy việc chờ mới nhất, tính, giữ kết quả nếu trong lúc tính không có việc mới.
fn chay_nen(nen: Arc<Mutex<Nen>>, du: Arc<DuLieuMat>) {
    loop {
        let nv = {
            let mut st = khoa(&nen);
            let Some(nv) = st.cho.take() else {
                st.chay = false;
                return;
            };
            nv
        };
        let kq = xuong_mat_khop::dung_mat_game::dung_mat_game(&nv, &du);
        let mut st = khoa(&nen);
        if let Ok((g, go)) = kq {
            let tot = go.len() == nv.dinh.len() && g.hinh.iter().all(|h| h.delta.iter().all(|d| d.is_finite()));
            if tot && st.cho.is_none() {
                st.xong = Some((nv.dinh, g.hinh, go));
                MAT_MOI.store(true, Ordering::Release);
            }
        }
        if st.cho.is_none() {
            st.chay = false;
            return;
        }
    }
}

impl BocMat {
    /// Thêm hình ARKit tính ngay vào `nv` (~37 núm).
    fn them_hinh(&self, nv: &mut NhanVat) {
        let n = nv.dinh.len();
        let mut out = Vec::new();
        for nut in NutArkit::tat_ca() {
            if nv.vi_tri_hinh(nut.ten()).is_some() {
                continue;
            }
            let Some(lenh) = xuong_mat::cong_thuc::cong_thuc(nut, 1.0, &self.du.l3, &self.khop) else { continue };
            if xuong_mat::ap::ap(&nv.dinh, &lenh, &self.du.l3, &self.nhom, &self.khop, &mut out).is_err() || out.len() != n {
                continue;
            }
            let mut h = Hinh { ten: nut.ten().to_string(), chi_so: Vec::new(), delta: Vec::new() };
            for (i, (a, b)) in out.iter().zip(&nv.dinh).enumerate() {
                let d = *a - *b;
                if d != Vec3::ZERO {
                    h.chi_so.push(i as u32);
                    h.delta.push(d);
                }
            }
            if h.delta.iter().all(|d| d.is_finite()) {
                nv.hinh.push(h);
            }
        }
    }

    /// Dùng hình nền nếu khớp lưới `nv` (trừ jaw*/eyeLook*: trong `MatGame` chỉ là phần dư sau xương mặt thật,
    /// chưa gắn → để `them_hinh` tính); không thì gửi `nv` cho luồng nền.
    fn dung_hinh_nen(&self, nv: &mut NhanVat) {
        let mut st = khoa(&self.nen);
        if let Some((k, hinh, go)) = &st.xong {
            if trung(k, &nv.dinh) {
                for h in hinh {
                    let can_xuong = h.ten.starts_with("jaw") || h.ten.starts_with("eyeLook");
                    if !can_xuong && nv.vi_tri_hinh(&h.ten).is_none() {
                        nv.hinh.push(h.clone());
                    }
                }
                nv.dinh.clone_from(go);
                return;
            }
        }
        if !trung(&st.da_gui, &nv.dinh) {
            st.da_gui.clone_from(&nv.dinh);
            st.cho = Some(nv.clone());
            if !st.chay {
                let (nen, du) = (self.nen.clone(), self.du.clone());
                st.chay = std::thread::Builder::new().name("mat_game".into()).spawn(move || chay_nen(nen, du)).is_ok();
            }
        }
    }
}

impl MayHinhNguoi for BocMat {
    fn thanh(&self) -> &[ThanhTruot] {
        self.trong.thanh()
    }
    fn gia_tri(&self, k: usize) -> f32 {
        self.trong.gia_tri(k)
    }
    fn dat_thanh(&mut self, k: usize, x: f32) {
        self.trong.dat_thanh(k, x)
    }
    fn thanh_doi_xuong(&self, k: usize) -> bool {
        self.trong.thanh_doi_xuong(k)
    }
    fn tam(&self) -> &[[u32; 3]] {
        self.trong.tam()
    }
    fn luoi_nghi(&self, ra: &mut Vec<Vec3>) {
        self.trong.luoi_nghi(ra);
        if let Some((k, _, go)) = &khoa(&self.nen).xong {
            if trung(k, ra) {
                ra.clone_from(go);
            }
        }
    }
    fn dung_nhan_vat(&self, tc: &TuyChonDung) -> Result<NhanVat, LoiKieu> {
        let mut nv = self.trong.dung_nhan_vat(tc)?;
        let n = nv.dinh.len();
        if n == 0 || n < self.so_dinh_can || (self.so_tam != 0 && self.so_tam != nv.tam.len()) {
            return Ok(nv);
        }
        self.dung_hinh_nen(&mut nv);
        self.them_hinh(&mut nv);
        Ok(nv)
    }
}
