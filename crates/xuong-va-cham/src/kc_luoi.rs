//! Khoảng cách CÓ DẤU tới lưới KÍN (điểm gần nhất qua cây hộp bao `cay_bao` + dấu theo pseudo-normal
//! góc/cạnh/mặt, Bærentzen–Aanæs 2005) — mục TOC-1.4. Tam giác ngược chiều kim đồng hồ nhìn từ ngoài.
//! Hình học một tam giác ở `tam_giac`, vét cạn tham chiếu ở `vet_can` (đường dẫn cũ giữ qua `pub use`).

use crate::cay_bao::{CayBao, GanNhat};
use crate::han_dinh::han_dinh;
use crate::kiem_luoi::{kiem_kin, the_tich_co_dau, LoiLuoi};
use crate::kieu::{TruongKc, Vec3, KC_XA};
use crate::tam_giac::{dac_trung, dau_kc, goc_tai, khoa_canh, phap_tuyen_mat, DacTrung};

pub use crate::tam_giac::diem_gan_tam_giac;
pub use crate::vet_can::kc_vet_can;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KcLuoi {
    dinh: Vec<Vec3>,
    tam: Vec<[u32; 3]>,
    cay: CayBao,
    /// Pháp tuyến đơn vị mỗi mặt (suy biến → 0).
    pt_mat: Vec<Vec3>,
    /// Pseudo-normal cạnh k = (t[k], t[k+1]) của mỗi tam giác: tổng pháp tuyến các mặt chung cạnh.
    pt_canh: Vec<[Vec3; 3]>,
    /// Pseudo-normal đỉnh: tổng (góc × pháp tuyến mặt).
    pt_dinh: Vec<Vec3>,
}

impl KcLuoi {
    /// Dựng từ lưới kín (chép dữ liệu, dựng cây hộp bao). Không kiểm lưới — xem `moi_kiem`.
    pub fn moi(dinh: &[Vec3], tam: &[[u32; 3]]) -> KcLuoi {
        let pt_mat: Vec<Vec3> = tam.iter().map(|t| { let [a, b, c] = t.map(|i| dinh[i as usize]); phap_tuyen_mat(a, b, c) }).collect();
        let mut pt_dinh = vec![Vec3::ZERO; dinh.len()];
        let mut canh: Vec<(u64, u32)> = Vec::with_capacity(tam.len() * 3);
        for (ti, t) in tam.iter().enumerate() {
            for k in 0..3 {
                pt_dinh[t[k] as usize] += goc_tai(dinh, t, k) * pt_mat[ti];
                canh.push((khoa_canh(t[k], t[(k + 1) % 3]), (ti * 3 + k) as u32));
            }
        }
        // Gom cạnh theo khoá (sắp xếp, không HashMap); trong nhóm theo thứ tự (tam giác, k) tăng dần.
        canh.sort_unstable();
        let mut pt_canh = vec![[Vec3::ZERO; 3]; tam.len()];
        let mut i = 0;
        while i < canh.len() {
            let mut j = i;
            let mut s = Vec3::ZERO;
            while j < canh.len() && canh[j].0 == canh[i].0 {
                s += pt_mat[(canh[j].1 / 3) as usize];
                j += 1;
            }
            for &(_, m) in &canh[i..j] {
                pt_canh[(m / 3) as usize][(m % 3) as usize] = s;
            }
            i = j;
        }
        let cay = CayBao::dung(dinh, tam);
        KcLuoi { dinh: dinh.to_vec(), tam: tam.to_vec(), cay, pt_mat, pt_canh, pt_dinh }
    }

    /// Dựng từ lưới THẬT: hàn đỉnh theo vị trí (`han_dinh` với `dung_sai_han`), rồi kiểm lưới đã hàn phải
    /// kín, đa tạp, hướng nhất quán và thể tích có dấu > 0; sai → `LoiLuoi` kèm số liệu. Chỉ số tam giác
    /// trong `diem_gan` là chỉ số của lưới ĐÃ HÀN (tam giác suy biến bị bỏ) — gọi `han_dinh` để có ánh xạ.
    pub fn moi_kiem(dinh: &[Vec3], tam: &[[u32; 3]], dung_sai_han: f32) -> Result<KcLuoi, LoiLuoi> {
        let (d, t, _) = han_dinh(dinh, tam, dung_sai_han);
        let bc = kiem_kin(&t);
        if bc.so_canh_bien > 0 {
            return Err(LoiLuoi::Ho(bc));
        }
        if bc.so_canh_da_tap > 0 {
            return Err(LoiLuoi::DaTap(bc));
        }
        if !bc.huong_nhat_quan {
            return Err(LoiLuoi::HuongLech(bc));
        }
        let the_tich = the_tich_co_dau(&d, &t);
        if !t.is_empty() && !(the_tich > 0.0) {
            return Err(LoiLuoi::LatNguoc { the_tich });
        }
        Ok(KcLuoi::moi(&d, &t))
    }

    /// Số tam giác của lưới.
    pub fn so_tam(&self) -> usize {
        self.tam.len()
    }

    /// Điểm gần `p` nhất trên lưới và chỉ số tam giác chứa nó (lưới rỗng → (p, u32::MAX)).
    pub fn diem_gan(&self, p: Vec3) -> (Vec3, u32) {
        match self.gan_nhat(p) {
            Some((_, ti, q, _)) => (q, ti),
            None => (p, u32::MAX),
        }
    }

    /// Tìm gần nhất qua cây hộp bao; hoà khoảng cách → chỉ số tam giác nhỏ hơn (như vét cạn).
    fn gan_nhat(&self, p: Vec3) -> Option<GanNhat> {
        self.cay.gan_nhat(p)
    }

    /// Pseudo-normal (chưa chuẩn hoá) của đặc trưng chứa điểm gần nhất.
    fn pseudo(&self, ti: u32, w: Vec3) -> Vec3 {
        match dac_trung(w) {
            DacTrung::Dinh(k) => self.pt_dinh[self.tam[ti as usize][k] as usize],
            DacTrung::Canh(k) => self.pt_canh[ti as usize][k],
            DacTrung::Mat => self.pt_mat[ti as usize],
        }
    }
}

impl TruongKc for KcLuoi {
    /// (kc có dấu tới lưới — âm = bên trong; pháp tuyến đơn vị hướng ra). Lưới rỗng → `(KC_XA, +Y)`.
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        match self.gan_nhat(p) {
            Some((_, ti, q, w)) => dau_kc(p, q, self.pseudo(ti, w)),
            None => (KC_XA, Vec3::Y),
        }
    }
}
