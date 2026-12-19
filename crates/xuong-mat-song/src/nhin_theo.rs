//! Nhìn theo điểm (MAT-8.1): tính trong HỆ ĐẦU đang quay, mỗi mắt một góc riêng (hội tụ), kẹp theo giới hạn
//! nhãn cầu, ghi 8 núm eyeLook*. Mí đi theo nhìn do vùng mí (MAT-5.2) lái từ chính 8 núm này.
//!
//! Cách giải (dạng đóng, không lặp): vùng nhãn cầu quay xương bằng véc-tơ trục–góc v NẰM TRONG MẶT XY của hệ
//! đầu (`nhan_cau::truc_nhin`: ngang quanh ±Y, dọc quanh ±X, cộng log-quat). Cần exp(v)·a = b (a = trục nghỉ,
//! b = hướng tới điểm). Phép quay quanh trục đơn vị n đưa a tới b ⇔ n·a = n·b ⇒ n ⊥ (a − b); thêm n ⊥ Z
//! ⇒ n = Z × (a − b) (duy nhất, sai dấu). Góc = góc có dấu giữa hình chiếu của a, b lên mặt ⊥ n. Đúng cả khi
//! trục nghỉ không trùng +z. Mỗi khung: ~40 phép nhân, không cấp phát.

use crate::kieu::{GioiHanMat, GocMat, KetQuaNhin, MatDau, NutArkit, TrongNut, Trs, Vec3};

/// Góc (độ) đưa trục nghỉ `truc` tới hướng `huong` (cả hai trong hệ đầu, không cần đơn vị), chưa kẹp.
/// Suy biến (cùng hướng, hoặc a − b song song Z — điểm ngay sau lưng) → góc 0.
pub fn goc_toi(huong: Vec3, truc: Vec3) -> GocMat {
    let (a, b) = (truc.normalize_or_zero(), huong.normalize_or_zero());
    let n = Vec3::Z.cross(a - b);
    let dai = n.length();
    if !(dai > 1e-9) {
        return GocMat::default();
    }
    let n = n / dai;
    let (pa, pb) = (a - n * n.dot(a), b - n * n.dot(b));
    let v = n * n.dot(pa.cross(pb)).atan2(pa.dot(pb));
    GocMat { ngang: v.y.to_degrees(), doc: (-v.x).to_degrees() }
}

/// Bốn núm [xuống, vào, ra, lên] của bên `ben` (0 = L, 1 = R).
pub const NUT_NHIN: [[NutArkit; 4]; 2] = {
    use NutArkit::*;
    [[EyeLookDownLeft, EyeLookInLeft, EyeLookOutLeft, EyeLookUpLeft], [EyeLookDownRight, EyeLookInRight, EyeLookOutRight, EyeLookUpRight]]
};

/// Kẹp góc theo giới hạn (ngang ±`ngang`, dọc ∈ [−`xuong`, `len`]); trả (góc sau kẹp, có kẹp không).
pub fn kep_goc(g: GocMat, gh: &GioiHanMat) -> (GocMat, bool) {
    // max/min thay clamp: giới hạn sai (âm/NaN) không làm panic.
    let k = GocMat { ngang: g.ngang.max(-gh.ngang).min(gh.ngang), doc: g.doc.max(-gh.xuong).min(gh.len) };
    (k, k != g)
}

/// Ghi góc (đã kẹp) của bên `ben` vào 4 núm eyeLook* (ghi đè; không đụng núm khác).
/// Mắt trái: về +x = Out; mắt phải: về +x = In.
pub fn ghi_goc(g: GocMat, ben: usize, gh: &GioiHanMat, w: &mut TrongNut) {
    let ra = if ben == 0 { g.ngang } else { -g.ngang };
    let [xuong, vao, ra_n, len] = NUT_NHIN[ben & 1];
    w[xuong.chi_so()] = (-g.doc).max(0.0) / gh.xuong;
    w[vao.chi_so()] = (-ra).max(0.0) / gh.ngang;
    w[ra_n.chi_so()] = ra.max(0.0) / gh.ngang;
    w[len.chi_so()] = g.doc.max(0.0) / gh.len;
}

/// Nhìn theo `diem` (thế giới). `dau` = biến đổi hệ đầu nghỉ → thế giới (đầu đang quay/dời); `mat` = [L, R]
/// trong hệ đầu nghỉ; `lech` = liếc nhỏ cộng chung cho hai mắt (độ) trước khi kẹp. Ghi 8 núm eyeLook* vào `w`.
pub fn nhin_theo_dau(diem: Vec3, dau: &Trs, mat: &[MatDau; 2], lech: GocMat, gh: &GioiHanMat, w: &mut TrongNut) -> KetQuaNhin {
    let p = (dau.r.conjugate() * (diem - dau.t)) / dau.s;
    let mut kq = KetQuaNhin::default();
    for (b, m) in mat.iter().enumerate() {
        let g = goc_toi(p - m.tam, m.truc);
        let (g, kep) = kep_goc(GocMat { ngang: g.ngang + lech.ngang, doc: g.doc + lech.doc }, gh);
        ghi_goc(g, b, gh, w);
        kq.goc[b] = g;
        kq.kep[b] = kep;
    }
    kq
}

/// Góc (độ, ngang, dọc) từ mắt `mat` tới điểm; mắt nghỉ nhìn theo `mat.r · +z`, quay quanh trục của `mat.r`.
pub fn goc_mat(diem: Vec3, mat: &Trs) -> (f32, f32) {
    let g = goc_toi(mat.r.conjugate() * (diem - mat.t), Vec3::Z);
    (g.ngang, g.doc)
}

/// Bản gọn giữ tương thích: 8 trọng số theo thứ tự [DownL, InL, OutL, UpL, DownR, InR, OutR, UpR], giới hạn
/// mặc định. Mỗi mắt là một Trs thế giới (tâm, hướng nghỉ `r · +z`).
pub fn nhin_theo(diem: Vec3, mat_l: &Trs, mat_r: &Trs) -> [f32; 8] {
    let gh = GioiHanMat::MAC_DINH;
    let mut w = [0.0f32; 52];
    for (b, m) in [mat_l, mat_r].into_iter().enumerate() {
        let (ngang, doc) = goc_mat(diem, m);
        ghi_goc(kep_goc(GocMat { ngang, doc }, &gh).0, b, &gh, &mut w);
    }
    let mut ra = [0.0f32; 8];
    for (k, n) in NUT_NHIN.iter().flatten().enumerate() {
        ra[k] = w[n.chi_so()];
    }
    ra
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::{hai_mat, hai_mat_dau};
    use crate::nhin_theo_do::{goc_tu_nut, quay_tu_goc};

    #[test]
    fn nhin_sang_trai_va_len() {
        let (l, r) = hai_mat();
        let truoc = nhin_theo(l.t.lerp(r.t, 0.5) + Vec3::new(0.0, 0.0, 10.0), &l, &r);
        assert!(truoc.iter().all(|&x| x < 0.01), "{truoc:?}");
        let goc = 20f32.to_radians();
        let diem = l.t.lerp(r.t, 0.5) + Vec3::new(goc.sin(), 0.3, goc.cos());
        let w = nhin_theo(diem, &l, &r);
        assert!(w[2] > 0.4 && w[5] > 0.4 && w[1] == 0.0 && w[6] == 0.0, "{w:?}");
        assert!(w[3] > 0.0 && w[0] == 0.0);
        assert!(nhin_theo(l.t + Vec3::new(10.0, 0.0, 0.1), &l, &r)[2] == 1.0, "kẹp ở 1");
    }

    #[test]
    fn goc_toi_dua_truc_toi_huong_ca_khi_truc_nghieng() {
        for truc in [Vec3::Z, Vec3::new(0.08, -0.05, 1.0).normalize(), Vec3::new(-0.15, 0.1, 1.0).normalize()] {
            for (x, y) in [(0.3f32, 0.1f32), (-0.4, -0.3), (0.0, 0.35), (0.2, -0.45)] {
                let huong = Vec3::new(x, y, 1.0).normalize();
                let ra = quay_tu_goc(goc_toi(huong, truc)) * truc;
                assert!(ra.angle_between(huong) < 2e-5, "truc {truc} huong {huong}: lệch {}", ra.angle_between(huong));
            }
        }
    }

    #[test]
    fn kep_dung_gioi_han_va_dao_nguoc_trong_so() {
        let gh = GioiHanMat::MAC_DINH;
        let mat = hai_mat_dau();
        let mut w = [0.0f32; 52];
        let giua = (mat[0].tam + mat[1].tam) * 0.5;
        // Điểm 70° về +x, 60° lên, 70° xuống: kẹp đúng 35 / 25 / 30 độ, trọng số đúng 1.
        for (diem, ngang, doc) in [(Vec3::new(3.0, 0.0, 1.0), 35.0, 0.0), (Vec3::new(0.0, 2.0, 1.0), 0.0, 25.0), (Vec3::new(0.0, -3.0, 1.0), 0.0, -30.0)] {
            let kq = nhin_theo_dau(giua + diem, &Trs::DON_VI, &mat, GocMat::default(), &gh, &mut w);
            assert!(kq.kep[0] && kq.kep[1]);
            for b in 0..2 {
                let g = goc_tu_nut(&w, b, &gh);
                let dat = if ngang > 0.0 { (g.ngang.abs() - ngang).abs() < 1e-4 } else { (g.doc - doc).abs() < 1e-4 };
                assert!(dat, "{b}: {g:?}");
            }
        }
        // Trong tầm: không kẹp, trọng số → góc khôi phục đúng.
        let kq = nhin_theo_dau(giua + Vec3::new(0.2, -0.1, 1.0),&Trs::DON_VI, &mat, GocMat::default(), &gh, &mut w);
        assert!(!kq.kep[0] && !kq.kep[1]);
        for b in 0..2 {
            let g = goc_tu_nut(&w, b, &gh);
            assert!((g.ngang - kq.goc[b].ngang).abs() < 1e-4 && (g.doc - kq.goc[b].doc).abs() < 1e-4);
        }
    }
}
