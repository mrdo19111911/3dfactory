//! ĐÍCH "GIẢI VA CHẠM" (thiết kế đợt 11, cài thật đợt 12). Nối thành nguồn ứng viên "vc" trong `thu::mot_tu_the`
//! qua cờ `CauHinhDich::va_cham` (mặc định `None` = TẮT ⇒ hành vi crate trùng từng bit với trước).
//!
//! Vấn đề: ở tư thế da chạm da (đùi ép bụng/bắp chân), mọi nguồn đích hiện có (LBS/CoR/DQS × mượt/thổi/giữ cạnh)
//! để hai mảng da xuyên nhau ⇒ ô trượt lật/xuyên/bẹp. Ứng viên mới: từ lưới đã gắn da ở tư thế mẫu, đẩy hai mảng
//! đang xuyên nhau về MẶT TIẾP XÚC CHUNG, theo luật chung (không tên ô/xương/model).
//!
//! Thuật toán (chiếu vị trí kiểu PBD, Jacobi để tất định; phần việc ở `va_cham/{tim,gan,chieu}.rs`):
//! 1. Pha rộng: tam giác có ≥ 1 đỉnh trong hộp bao (nới `LE`·cỡ) của đỉnh mặt nạ — để mảng kia (vd bụng, ngoài mặt
//!    nạ) vẫn được thấy; BVH của `xuong_do_da::bvh`; cặp phải có ≥ 1 đỉnh trong mặt nạ (`tim::cap_xuyen`).
//! 2. "Hai mảng khác nhau": đỉnh v và tam giác t chỉ được coi là va chạm nếu LÚC NGHỈ cách nhau > `xa_nghi`·cỡ
//!    (luật hình học chung, thay cho nhãn đùi/bụng) — loại tự-gần của nếp gấp bình thường.
//! 3. Đỉnh lọt: hạt giống = đầu mút sai phía của mỗi cạnh cắt (`tim::hat_giong`); phía đúng σ: hai mặt quay vào nhau
//!    (khối kín chạm nhau) → phía trước; cùng hướng (tấm mở) → phía lúc nghỉ. LOANG (BFS) từ hạt qua cạnh không cắt,
//!    chỉ nhận đỉnh còn sai phía của điểm gần nhất trên mảng kia (`chieu::loang`) — đẩy đúng phía cả khi xuyên sâu.
//! 4. Chiếu: mỗi (đỉnh lọt, điểm gần q) dời hai bên về mặt giữa + khe `day`, chia theo `chia` × mặt nạ (đỉnh ngoài mặt
//!    nạ đứng yên, bên kia nhận hết), Jacobi trung bình (`chieu::chieu`).
//! 5. Điều hoà: `lan_canh` lần giữ cạnh (`phong::giu_canh`) về độ dài cạnh của lưới VÀO (giữ dáng LBS), trên đỉnh đã
//!    dời + 2 vòng kề; rồi bù thể tích chỉ phồng ra ở vòng kề (`chieu::bu_the_tich`, `phong::thoi`).
//! 6. Lặp 2–5 tối đa `so_vong` vòng hoặc tới khi 0 cặp xuyên. Kết quả đi qua cổng "không làm xấu" (`cham::te_hon`)
//!    như mọi ứng viên khác; tư thế đối xứng thì đối xứng hoá (`guong::doi_xung_hoa`).
//!
//! Interface ở đây: `CauHinhVaCham`, `DauVaoVaCham`, `KetQuaVaCham`, `giai_va_cham`, `cap_xuyen_mat_na`; dữ liệu giả
//! `gia_hai_tam` (hai tấm phẳng: lúc nghỉ cách nhau, ở tư thế xuyên nhau).

mod chieu;
mod gan;
mod tim;

use crate::kieu::Vec3;
use crate::phong::{giu_canh, Ke};
use xuong_do_da::xuyen::cap_tu_xuyen;

/// Nới hộp bao chọn tam giác ứng viên (bội cỡ).
const LE: f32 = 0.05;
/// Bán kính tìm điểm gần trên mảng kia (bội cỡ) — chặn độ sâu xuyên được xử lý.
const R_MAX: f32 = 0.25;
/// Số vòng kề nới quanh đỉnh đã dời khi giữ cạnh / bù thể tích.
const VONG_NO: usize = 2;

/// Tham số giải va chạm. Độ dài tính theo bội cỡ người (`ti_le_co`), như `CauHinhDich::tran_phong`.
#[derive(Clone, Debug, PartialEq)]
pub struct CauHinhVaCham {
    /// Số vòng (phát hiện → chiếu → điều hoà) tối đa.
    pub so_vong: usize,
    /// Số lần giữ cạnh sau mỗi lần chiếu.
    pub lan_canh: usize,
    /// Bước thư giãn λ của giữ cạnh.
    pub lam: f32,
    /// Khe hở đích giữa hai mảng sau giải (bội cỡ; 0 = chạm đúng mặt). Khe nhỏ (0,5 mm) để lại nhiều cặp chéo do
    /// hai lưới khác cách chia tam giác nằm sát nhau.
    pub day: f32,
    /// Đỉnh–tam giác lúc nghỉ cách nhau hơn mức này (bội cỡ) mới tính là "hai mảng khác nhau".
    pub xa_nghi: f32,
    /// Phần dời của mảng chứa đỉnh lọt (0,5 = hai bên lùi đều về mặt giữa; 1 = chỉ đỉnh lọt dời, nếu nó động).
    pub chia: f32,
    /// Bù thể tích chỗ lõm sau mỗi vòng.
    pub giu_the_tich: bool,
}

impl Default for CauHinhVaCham {
    fn default() -> Self {
        CauHinhVaCham { so_vong: 8, lan_canh: 4, lam: 0.5, day: 0.003, xa_nghi: 0.03, chia: 1.0, giu_the_tich: false }
    }
}

/// Đầu vào: lưới nghỉ + tam giác (đủ cả lưới), lưới ở tư thế (đã gắn da, cùng số đỉnh), mặt nạ đỉnh được phép dời
/// (thường = hợp mặt nạ mềm của các ô trong tư thế, `phong::mat_na`), kề đỉnh, cỡ người (m).
pub struct DauVaoVaCham<'a> {
    pub nghi: &'a [Vec3],
    pub tam: &'a [[u32; 3]],
    pub x: &'a [Vec3],
    pub mat_na: &'a [(u32, f32)],
    pub ke: &'a Ke,
    pub co: f32,
}

/// Kết quả: lưới đã giải (cùng số đỉnh `x`) + chẩn đoán.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaVaCham {
    pub y: Vec<Vec3>,
    /// Số cặp tam giác xuyên "khác mảng" có ≥ 1 đỉnh trong mặt nạ, trước / sau.
    pub cap_truoc: usize,
    pub cap_sau: usize,
    /// Số vòng đã chạy, số đỉnh bị dời, độ dời lớn nhất (m).
    pub so_vong: usize,
    pub dinh_doi: usize,
    pub doi_max: f32,
}

/// Các cặp tam giác xuyên nhau (không chung đỉnh), chỉ xét tam giác có ≥ 1 đỉnh trong mặt nạ. Chỉ số theo `tam`.
pub fn cap_xuyen_mat_na(x: &[Vec3], tam: &[[u32; 3]], mat_na: &[(u32, f32)]) -> Vec<(u32, u32)> {
    let mut trong = vec![false; x.len()];
    mat_na.iter().for_each(|&(v, _)| trong[v as usize] = true);
    let chon: Vec<u32> = (0..tam.len() as u32).filter(|&k| tam[k as usize].iter().any(|&v| trong[v as usize])).collect();
    let con: Vec<[u32; 3]> = chon.iter().map(|&k| tam[k as usize]).collect();
    cap_tu_xuyen(x, &con).into_iter().map(|(i, j)| (chon[i as usize], chon[j as usize])).collect()
}

/// Giải va chạm da–da (xem đầu tệp). Lưới `x` không đổi ngoài mặt nạ; đầu vào sai cỡ → trả `x` nguyên.
pub fn giai_va_cham(v: &DauVaoVaCham, ch: &CauHinhVaCham) -> KetQuaVaCham {
    let n = v.x.len();
    if v.nghi.len() != n || v.ke.con_tro.len() != n + 1 || v.mat_na.is_empty() {
        return KetQuaVaCham { y: v.x.to_vec(), ..Default::default() };
    }
    let mut m = vec![0f32; n];
    v.mat_na.iter().filter(|e| (e.0 as usize) < n).for_each(|&(i, w)| m[i as usize] = w.clamp(0.0, 1.0));
    let xa2 = (ch.xa_nghi * v.co).powi(2);
    let (mut y, mut kq) = (v.x.to_vec(), KetQuaVaCham::default());
    let (mut dem, mut phap, mut kin) = (Vec::new(), Vec::new(), None);
    // Bản tốt nhất (ít cặp xuyên nhất) qua các vòng: chiếu PBD trên lưới thật có thể phân kỳ ở vòng sau.
    let mut tot: Option<(usize, Vec<Vec3>)> = None;
    for vong in 0..=ch.so_vong {
        let vl = tim::VungLam::dung(&y, v.tam, tim::chon_tam(&y, v.tam, &m, LE * v.co));
        let cap = tim::cap_xuyen(&vl, &y, v.nghi, v.tam, &m, xa2);
        if vong == 0 {
            kq.cap_truoc = cap.len();
            tot = Some((cap.len(), y.clone()));
        } else if let Some(t) = tot.as_mut().filter(|t| cap.len() < t.0) {
            *t = (cap.len(), y.clone());
        }
        // Dừng khi hết xuyên, hết vòng, hoặc đang phân kỳ (gấp đôi số cặp của bản tốt nhất).
        if cap.is_empty() || vong == ch.so_vong || tot.as_ref().is_some_and(|t| cap.len() > 2 * t.0.max(1)) {
            break;
        }
        let (hat, cat) = tim::hat_giong(&cap, &y, v.nghi, v.tam, *kin.get_or_insert_with(|| tim::la_khoi_kin(v.nghi, v.tam)));
        let trong = vl.dinh(v.tam, n);
        let tr = gan::Truy { vl: &vl, x: &y, nghi: v.nghi, tam: v.tam, xa2, r_max: R_MAX * v.co };
        let lot = chieu::loang(&tr, v.ke, &hat, &cat, &trong);
        let doi = chieu::chieu(&mut y, v.tam, &lot, &m, ch.chia, ch.day * v.co);
        if std::env::var_os("XUONG_VC_CHAN").is_some() {
            eprintln!("  vong {vong} cap {} hat {} cat {} lot {} doi {}", cap.len(), hat.len(), cat.len(), lot.len(), doi.len());
        }
        kq.so_vong = vong + 1;
        if doi.is_empty() {
            break;
        }
        let vung = chieu::no_vung(&doi, v.ke, &m, VONG_NO);
        giu_canh(&mut y, v.x, &vung, v.ke, ch.lan_canh, ch.lam, &mut dem);
        if ch.giu_the_tich {
            chieu::bu_the_tich(&mut y, v.x, v.tam, &vung, &doi, v.co, &mut phap);
        }
    }
    if let Some((c, t)) = tot {
        (kq.cap_sau, y) = (c, t);
    }
    let d: Vec<f32> = y.iter().zip(v.x).map(|(a, b)| a.distance(*b)).collect();
    kq.dinh_doi = d.iter().filter(|&&x| x > 0.0).count();
    kq.doi_max = d.into_iter().fold(0.0, f32::max);
    kq.y = y;
    kq
}

/// Dữ liệu giả: hai tấm phẳng 4×4 đỉnh (cạnh 1 m). Lúc nghỉ: A ở z = 0, B ở z = 0,2 (song song, xa nhau).
/// Ở tư thế: B nghiêng z = 0,3·y (cắt A dọc y = 0; không đỉnh nào nằm đúng trên A). Trả (nghỉ, tam giác, tư thế).
pub fn gia_hai_tam() -> (Vec<Vec3>, Vec<[u32; 3]>, Vec<Vec3>) {
    const N: u32 = 4;
    let toa = |i: u32| -0.5 + i as f32 / (N - 1) as f32;
    let (mut nghi, mut x, mut tam) = (Vec::new(), Vec::new(), Vec::new());
    for tang in 0..2u32 {
        let goc = tang * N * N;
        for j in 0..N {
            for i in 0..N {
                let (px, py) = (toa(i), toa(j));
                nghi.push(Vec3::new(px, py, 0.2 * tang as f32));
                x.push(if tang == 0 { Vec3::new(px, py, 0.0) } else { Vec3::new(px + 0.05, py, 0.3 * py) });
            }
        }
        for j in 0..N - 1 {
            for i in 0..N - 1 {
                let a = goc + j * N + i;
                tam.push([a, a + 1, a + N + 1]);
                tam.push([a, a + N + 1, a + N]);
            }
        }
    }
    (nghi, tam, x)
}

#[cfg(test)]
mod kiem;
