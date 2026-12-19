//! Bảng 52 núm: cặp đối xứng trái/phải và đặc tả vùng/hướng/kiểu (port `bo_xuong/_arkit_bang.py` +
//! `arkit._dung_bang`). Bảng gốc viết ở hệ Python (z lên, mặt −y, x+ = trái nhân vật) cho bên TRÁI; hướng trả ra
//! đã: đổi dấu x cho bên phải → chuẩn hoá → làm tròn 3 chữ số (như Python) → đổi trục sang glTF (x, z, −y).

use crate::kieu::{NutArkit, Vec3};

/// Cách da chuyển động: khối cứng (`cung`) / trượt trên sọ (`truot`) / cần hình sửa (`sua`: cuộn, phồng, ép).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KieuNut { Cung, Truot, Sua }

/// Đặc tả một núm: vùng (tên như Python), hướng chính (glTF, đơn vị, đã lấy đối xứng cho bên phải), kiểu,
/// mô tả (đã điền bên) và ghi chú.
#[derive(Clone, Debug, PartialEq)]
pub struct DacTa {
    pub nut: NutArkit,
    pub vung: &'static str,
    pub huong: Vec3,
    pub kieu: KieuNut,
    pub mo_ta: String,
    pub ghi_chu: &'static str,
}

/// Một dòng bảng Python: (gốc tên, mô tả có `{ben}`, vùng, hướng hệ Python bên trái, kiểu, ghi chú).
type Dong = (&'static str, &'static str, &'static str, [f64; 3], KieuNut, &'static str);

use KieuNut::{Cung, Sua, Truot};

/// `_arkit_bang.HAI_BEN` (20 gốc, thứ tự như Python).
#[rustfmt::skip]
const HAI_BEN: [Dong; 20] = [
    ("eyeBlink", "nhắm mắt {ben}", "mi tren", [0., 0., -1.], Truot, "mí trên trượt xuống theo mặt cong nhãn cầu, mí dưới nhích lên một chút"),
    ("eyeLookDown", "mắt {ben} nhìn xuống", "nhan cau", [0., 0., -1.], Cung, "nhãn cầu quay quanh tâm; mức phim: mí trên hạ theo"),
    ("eyeLookIn", "mắt {ben} liếc vào phía mũi", "nhan cau", [-1., 0., 0.], Cung, "nhãn cầu quay quanh trục dọc"),
    ("eyeLookOut", "mắt {ben} liếc ra phía tai", "nhan cau", [1., 0., 0.], Cung, "nhãn cầu quay quanh trục dọc"),
    ("eyeLookUp", "mắt {ben} nhìn lên", "nhan cau", [0., 0., 1.], Cung, "nhãn cầu quay quanh tâm; mức phim: mí trên nâng theo"),
    ("eyeSquint", "nheo mắt {ben} (mí dưới siết lên)", "mi duoi", [0., 0., 1.], Truot, "mí dưới và da dưới mắt"),
    ("eyeWide", "mở to mắt {ben}", "mi tren", [0., 0., 1.], Truot, "mí trên rút lên, lộ lòng trắng"),
    ("jaw", "đưa hàm dưới sang {ben}", "ham", [1., 0., 0.], Cung, "hàm dưới trượt ngang; răng dưới, lưỡi đi theo"),
    ("mouth", "đưa cả miệng sang {ben}", "moi", [1., 0., 0.], Truot, "hai môi và khoé miệng trượt ngang trên răng"),
    ("mouthSmile", "nhếch khoé miệng {ben} lên (cười)", "khoe mieng", [0.5, 0.5, 0.7], Truot, "khoé miệng đi lên–ra ngoài–lùi sau; mức phim: má dồn lên, hằn rãnh mũi–má"),
    ("mouthFrown", "kéo khoé miệng {ben} xuống (mếu)", "khoe mieng", [0., 0., -1.], Truot, "khoé miệng đi xuống"),
    ("mouthDimple", "kéo khoé miệng {ben} lùi vào (lúm đồng tiền)", "khoe mieng", [0.3, 1., 0.], Truot, "khoé miệng lùi sâu vào má, không đi lên"),
    ("mouthStretch", "kéo khoé miệng {ben} ngang ra và xuống (sợ, gắng sức)", "khoe mieng", [1., 0.3, -0.4], Truot, "khoé miệng ra ngoài–xuống, căng cả gân cổ"),
    ("mouthPress", "ép hai môi vào nhau phía {ben}", "moi", [0., 0., 1.], Sua, "môi trên xuống, môi dưới lên, hai môi CHẠM và dẹt lại"),
    ("mouthLowerDown", "kéo môi dưới phía {ben} xuống (lộ răng dưới)", "moi duoi", [0., 0., -1.], Truot, "nửa môi dưới đi xuống"),
    ("mouthUpperUp", "kéo môi trên phía {ben} lên (lộ răng trên)", "moi tren", [0., 0., 1.], Truot, "nửa môi trên đi lên"),
    ("browDown", "hạ lông mày {ben}", "may", [0., 0., -1.], Truot, "cả cung mày đi xuống, hơi vào trong"),
    ("browOuterUp", "nhướn đuôi lông mày {ben}", "may ngoai", [0., 0., 1.], Truot, "nửa ngoài cung mày đi lên"),
    ("cheekSquint", "đẩy gò má {ben} lên (cười tít mắt)", "ma tren", [0., -0.5, 0.8], Truot, "gò má và da dưới mắt dồn lên–ra trước"),
    ("noseSneer", "nhăn cánh mũi {ben} lên (khinh, ghê)", "canh mui", [0., 0., 1.], Truot, "cánh mũi và rãnh mũi–má kéo lên"),
];

/// `_arkit_bang.GIUA` (12 núm giữa).
#[rustfmt::skip]
const GIUA: [Dong; 12] = [
    ("jawForward", "đưa hàm dưới ra trước", "ham", [0., -1., 0.], Cung, "hàm dưới trượt thẳng ra trước"),
    ("jawOpen", "há miệng (hạ hàm dưới)", "ham", [0., 0.6, -0.8], Cung, "hàm dưới quay quanh khớp thái dương–hàm (ngay trước tai); cằm đi xuống và lùi"),
    ("mouthClose", "khép môi lại trong khi hàm vẫn mở", "moi", [0., 0., 1.], Sua, "chỉ có nghĩa khi đi cùng jawOpen: là hình SỬA kéo hai môi về chạm nhau"),
    ("mouthFunnel", "chu môi thành phễu, môi hở (âm 'ô')", "moi", [0., -1., 0.], Sua, "hai môi đẩy ra trước và loe ra, miệng tròn hở"),
    ("mouthPucker", "chúm môi (hôn, huýt sáo)", "moi", [0., -1., 0.], Sua, "hai khoé miệng thu vào giữa, môi dồn ra trước và dày lên"),
    ("mouthRollLower", "cuộn môi dưới vào trong, trùm lên răng", "moi duoi", [0., 1., 0.3], Sua, "môi dưới CUỘN quanh răng dưới"),
    ("mouthRollUpper", "cuộn môi trên vào trong, trùm lên răng", "moi tren", [0., 1., -0.3], Sua, "môi trên CUỘN quanh răng trên"),
    ("mouthShrugLower", "đẩy môi dưới lên (bĩu môi)", "moi duoi", [0., 0., 1.], Truot, "môi dưới và ụ cằm đẩy lên, đội cả môi trên"),
    ("mouthShrugUpper", "đẩy môi trên lên về phía mũi", "moi tren", [0., 0., 1.], Truot, "môi trên đi lên, môi vẫn khép"),
    ("browInnerUp", "nhướn đầu trong hai lông mày (lo, buồn)", "may trong", [0., 0., 1.], Truot, "hai đầu mày và da giữa trán đi lên"),
    ("cheekPuff", "phồng hai má", "ma", [1., -0.3, 0.], Sua, "má PHỒNG ra như quả bóng, môi mím"),
    ("tongueOut", "thè lưỡi", "luoi", [0., -1., 0.], Cung, "lưỡi dài ra trước; chỉ thấy khi miệng hở"),
];

/// Bên của núm theo tên ARKit: Some(true) = Left, Some(false) = Right, None = núm giữa.
pub fn ben(n: NutArkit) -> Option<bool> {
    let t = n.ten();
    if t.ends_with("Left") {
        Some(true)
    } else if t.ends_with("Right") {
        Some(false)
    } else {
        None
    }
}

/// Gốc tên (bỏ hậu tố Left/Right) — như `arkit._tach`: "mouthSmileLeft" → "mouthSmile".
pub fn goc_ten(n: NutArkit) -> &'static str {
    let t = n.ten();
    t.strip_suffix("Left").or_else(|| t.strip_suffix("Right")).unwrap_or(t)
}

/// Núm bên kia (Left ↔ Right); núm giữa trả chính nó.
pub fn doi_ben(n: NutArkit) -> NutArkit {
    let khac = match ben(n) {
        Some(true) => format!("{}Right", goc_ten(n)),
        Some(false) => format!("{}Left", goc_ten(n)),
        None => return n,
    };
    NutArkit::tu_ten(&khac).unwrap_or(n)
}

/// 20 cặp (Left, Right) theo thứ tự ARKit của núm Left.
pub fn cap_doi_xung() -> Vec<(NutArkit, NutArkit)> {
    NutArkit::tat_ca().filter(|n| ben(*n) == Some(true)).map(|n| (n, doi_ben(n))).collect()
}

/// Đổi trục Python → glTF cho điểm/hướng: (x, y, z) → (x, z, −y) (= `vang_py/chung.doi_truc_diem`).
pub fn doi_truc(p: [f64; 3]) -> [f64; 3] {
    [p[0], p[2], -p[1]]
}

/// Đặc tả núm (port `arkit._dung_bang`): hướng bên phải đổi dấu x, chuẩn hoá, làm tròn 3 chữ số, rồi đổi trục.
pub fn dac_ta(n: NutArkit) -> DacTa {
    let b = ben(n);
    let goc = goc_ten(n);
    let bang: &[Dong] = if b.is_some() { &HAI_BEN } else { &GIUA };
    // Bảng phủ đủ 52 núm (test `du_52_dac_ta`), nên luôn tìm thấy.
    let d = bang.iter().find(|d| d.0 == goc).unwrap_or(&GIUA[0]);
    let mut h = d.3;
    if b == Some(false) {
        h[0] = -h[0];
    }
    let do_dai = (h[0] * h[0] + h[1] * h[1] + h[2] * h[2]).sqrt();
    let tron = h.map(|x| (x / do_dai * 1000.0).round_ties_even() / 1000.0);
    let g = doi_truc(tron);
    let mo_ta = match b {
        Some(true) => d.1.replace("{ben}", "trái"),
        Some(false) => d.1.replace("{ben}", "phải"),
        None => d.1.to_string(),
    };
    DacTa { nut: n, vung: d.2, huong: Vec3::new(g[0] as f32, g[1] as f32, g[2] as f32), kieu: d.4, mo_ta, ghi_chu: d.5 }
}

#[cfg(test)]
mod thu {
    use super::*;

    /// Hướng glTF của 52 núm theo thứ tự ARKit. Nguồn: chạy (từ D:\single-person-v4, 2026-12-10)
    /// `from bo_xuong import arkit as A; h = A.DAC_TA[t]["huong"]` (= `arkit._dung_bang`, dòng
    /// `dac_ta[ten] = dict(... huong=tuple((h / np.linalg.norm(h)).round(3)...))`) rồi `(h[0], h[2], -h[1])`
    /// đúng `vang_py/chung.doi_truc_diem`.
    #[rustfmt::skip]
    const HUONG_PY_GLTF: [[f64; 3]; 52] = [
        [0., -1., 0.], [0., -1., 0.], [-1., 0., 0.], [1., 0., 0.], [0., 1., 0.], [0., 1., 0.], [0., 1., 0.],
        [0., -1., 0.], [0., -1., 0.], [1., 0., 0.], [-1., 0., 0.], [0., 1., 0.], [0., 1., 0.], [0., 1., 0.],
        [0., 0., 1.], [1., 0., 0.], [-1., 0., 0.], [0., -0.8, -0.6],
        [0., 1., 0.], [0., 0., 1.], [0., 0., 1.], [1., 0., 0.], [-1., 0., 0.],
        [0.503, 0.704, -0.503], [-0.503, 0.704, -0.503], [0., -1., 0.], [0., -1., 0.],
        [0.287, 0., -0.958], [-0.287, 0., -0.958], [0.894, -0.358, -0.268], [-0.894, -0.358, -0.268],
        [0., 0.287, -0.958], [0., -0.287, -0.958], [0., 1., 0.], [0., 1., 0.],
        [0., 1., 0.], [0., 1., 0.], [0., -1., 0.], [0., -1., 0.],
        [0., 1., 0.], [0., 1., 0.],
        [0., -1., 0.], [0., -1., 0.], [0., 1., 0.], [0., 1., 0.], [0., 1., 0.],
        [0.958, 0., 0.287], [0., 0.848, 0.53], [0., 0.848, 0.53],
        [0., 1., 0.], [0., 1., 0.],
        [0., 0., 1.],
    ];

    #[test]
    fn hai_muoi_cap() {
        let c = cap_doi_xung();
        assert_eq!(c.len(), 20);
        for (l, r) in &c {
            assert!(l != r && l.ten().ends_with("Left") && r.ten().ends_with("Right"));
            assert_eq!(doi_ben(doi_ben(*l)), *l);
            assert_eq!(doi_ben(*r), *l);
        }
        let giua: Vec<_> = NutArkit::tat_ca().filter(|n| doi_ben(*n) == *n).collect();
        assert_eq!(giua.len(), 12);
        assert_eq!(doi_ben(NutArkit::JawOpen), NutArkit::JawOpen);
        assert_eq!(doi_ben(NutArkit::JawLeft), NutArkit::JawRight);
    }

    #[test]
    fn du_52_dac_ta_va_huong_khop_python() {
        let mut lech_max = 0f64;
        for (i, n) in NutArkit::tat_ca().enumerate() {
            let d = dac_ta(n);
            assert_eq!(d.nut, n);
            let goc = goc_ten(n);
            let co = HAI_BEN.iter().chain(&GIUA).filter(|r| r.0 == goc).count();
            assert_eq!(co, 1, "{} phải có đúng một dòng bảng", n.ten());
            let h = d.huong.as_dvec3();
            let p = HUONG_PY_GLTF[i];
            lech_max = lech_max.max((h.x - p[0]).abs()).max((h.y - p[1]).abs()).max((h.z - p[2]).abs());
        }
        assert!(lech_max < 1e-6, "lệch hướng max {lech_max:e}");
    }

    #[test]
    fn vung_kieu_mo_ta() {
        let s = dac_ta(NutArkit::MouthSmileRight);
        assert_eq!((s.vung, s.kieu), ("khoe mieng", KieuNut::Truot));
        assert_eq!(s.mo_ta, "nhếch khoé miệng phải lên (cười)");
        assert_eq!(dac_ta(NutArkit::JawOpen).kieu, KieuNut::Cung);
        let sua = NutArkit::tat_ca().filter(|n| dac_ta(*n).kieu == KieuNut::Sua).count();
        let cung = NutArkit::tat_ca().filter(|n| dac_ta(*n).kieu == KieuNut::Cung).count();
        // Python: sua = Press×2 + Close, Funnel, Pucker, RollLower, RollUpper, cheekPuff = 8;
        // cung = eyeLook×8 + jaw×2 + jawForward, jawOpen, tongueOut = 13.
        assert_eq!((sua, cung), (8, 13));
    }
}
